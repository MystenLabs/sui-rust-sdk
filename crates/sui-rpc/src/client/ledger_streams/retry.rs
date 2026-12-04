use std::collections::hash_map::RandomState;
use std::error::Error as _;
use std::hash::BuildHasher;
use std::time::Duration;

use prost::Message as _;
use tonic::Code;
use tonic::Status;

use crate::proto::google::rpc::ErrorInfo;
use crate::proto::sui::rpc::v2::ErrorReason;

use super::observability::LedgerStreamEvent;
use super::observability::LedgerStreamFamily;
use super::observability::LedgerStreamObservability;
use super::observability::LedgerStreamOperation;
use super::observability::LedgerStreamStage;
use super::types::LedgerStreamConfig;

/// Where an error was encountered during an RPC interaction.
///
/// Tonic surfaces errors differently depending on whether the RPC failed while initiating the call
/// or while reading frames from an already-open response stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FailurePhase {
    /// Failed while sending the initial RPC request.
    Dispatch,
    /// Failed while reading chunks from the response stream.
    Body,
}

/// Where a request's checkpoint and cursor bounds came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RequestBounds {
    /// The caller set the bounds, or the request has none.
    CallerSupplied,
    /// The request resumes from a position and cursor a server reported. Only descending scans
    /// receive `ABOVE_LATEST_AVAILABLE` for them.
    ServerReported,
}

/// Classifies failures eligible for automatic retry.
///
/// `Unavailable`, `DeadlineExceeded`, `ResourceExhausted`, and `Aborted` are retried, except a
/// `ResourceExhausted` with the [`ErrorReason::CheckpointTooLarge`] reason: a checkpoint's size does
/// not change, so the same request fails the same way on every attempt.
///
/// `Cancelled` and `Unknown` use two heuristics based on where the error was observed:
/// - During `Dispatch` (initiating the RPC), server-sent `Cancelled` and `Unknown` are
///   conservatively treated as terminal. We only retry if Tonic attached an underlying error source
///   (`status.source().is_some()`), treating that as evidence of a lower-layer transport or connection
///   failure.
/// - During `Body` (streaming responses), stream interruptions (such as Envoy, ALB, or NAT gateway
///   timeouts resetting an HTTP/2 stream) surface through Tonic as `Cancelled` or `Unknown`. Because
///   `stream.next()` surfaces transport drops and server trailers identically, we treat body-phase
///   `Cancelled` and `Unknown` as retryable based on the observation phase alone, allowing the stream
///   to reconnect and resume from the latest cursor.
///
/// `OutOfRange` with the [`ErrorReason::AboveLatestAvailable`] reason is retried when the bound it
/// names is servable once the server catches up (see [`above_latest_available_is_transient`]): the
/// request reached a server, such as a lagging replica, that has not yet indexed a point another
/// server reported. Every other `OutOfRange` is terminal, including data below the pruned floor
/// ([`ErrorReason::BelowEarliestAvailable`]), a caller's checkpoint bound above the tip, which can
/// name a checkpoint the chain has not reached, and an `OutOfRange` without a reason.
///
/// All other statuses are terminal.
fn transient(status: &Status, phase: FailurePhase, bounds: RequestBounds) -> bool {
    let dispatch_transient = matches!(
        status.code(),
        Code::Unavailable | Code::DeadlineExceeded | Code::ResourceExhausted | Code::Aborted
    ) && !checkpoint_too_large(status);
    let reset_code = matches!(status.code(), Code::Cancelled | Code::Unknown);
    let transport_reset = reset_code && (phase == FailurePhase::Body || status.source().is_some());
    dispatch_transient || transport_reset || above_latest_available_is_transient(status, bounds)
}

/// Whether `status` is a `ResourceExhausted` whose status details carry an `ErrorInfo` with reason
/// [`ErrorReason::CheckpointTooLarge`].
fn checkpoint_too_large(status: &Status) -> bool {
    status.code() == Code::ResourceExhausted
        && sui_error_infos(status)
            .any(|error_info| error_info.reason == ErrorReason::CheckpointTooLarge.as_str_name())
}

/// Whether `status` is an `OutOfRange` whose status details carry an `ErrorInfo` with reason
/// [`ErrorReason::AboveLatestAvailable`] for a bound some server reported: any bound of a request
/// whose bounds are [`RequestBounds::ServerReported`], or the `bound` metadata `"cursor"`, since
/// every cursor comes from a server. A server reported such a bound after indexing it, so the
/// wait is bounded by how far replicas lag each other.
fn above_latest_available_is_transient(status: &Status, bounds: RequestBounds) -> bool {
    if status.code() != Code::OutOfRange {
        return false;
    }
    sui_error_infos(status).any(|error_info| {
        error_info.reason == ErrorReason::AboveLatestAvailable.as_str_name()
            && (bounds == RequestBounds::ServerReported
                || error_info
                    .metadata
                    .get("bound")
                    .is_some_and(|bound| bound == "cursor"))
    })
}

/// The `ErrorInfo`s in `status`'s details whose domain is [`ErrorReason::DOMAIN`].
fn sui_error_infos(status: &Status) -> impl Iterator<Item = ErrorInfo> {
    crate::proto::google::rpc::Status::decode(status.details())
        .into_iter()
        .flat_map(|details| details.details)
        .filter_map(|detail| detail.to_msg::<ErrorInfo>().ok())
        .filter(|error_info| error_info.domain == ErrorReason::DOMAIN)
}

pub(super) struct RetryState {
    family: LedgerStreamFamily,
    operation: LedgerStreamOperation,
    consecutive_errors: u32,
    first_failure: Option<tokio::time::Instant>,
    started_in: Option<LedgerStreamStage>,
}

impl RetryState {
    pub(super) fn new(family: LedgerStreamFamily, operation: LedgerStreamOperation) -> Self {
        Self {
            family,
            operation,
            consecutive_errors: 0,
            first_failure: None,
            started_in: None,
        }
    }

    pub(super) fn reset(&mut self, observability: &LedgerStreamObservability) {
        if self.consecutive_errors == 0 {
            return;
        }
        let consecutive_failures = self.consecutive_errors;
        self.consecutive_errors = 0;
        let first_failure = self.first_failure.take();
        let started_in = self.started_in.take();
        if let (Some(first_failure), Some(started_in)) = (first_failure, started_in) {
            observability.emit(|| LedgerStreamEvent::RetryRecovered {
                family: self.family,
                operation: self.operation,
                started_in,
                consecutive_failures,
                elapsed: first_failure.elapsed(),
            });
        }
    }

    /// Returns the delay before retrying `status`, or `None` when `status` is terminal: it is not
    /// [`transient`] for a request with `bounds`, or this state has already retried
    /// `config.max_consecutive_retries` times since the last [`Self::reset`].
    pub(super) fn retry_delay(
        &mut self,
        status: &Status,
        phase: FailurePhase,
        bounds: RequestBounds,
        config: &LedgerStreamConfig,
        observability: &LedgerStreamObservability,
        stage: LedgerStreamStage,
    ) -> Option<Duration> {
        if !transient(status, phase, bounds) {
            return None;
        }
        if config
            .max_consecutive_retries
            .is_some_and(|max_retries| self.consecutive_errors >= max_retries)
        {
            return None;
        }

        let attempt = self.consecutive_errors;
        self.consecutive_errors = self.consecutive_errors.saturating_add(1);
        if attempt == 0 {
            let first_failure = observability.start_timer();
            self.started_in = first_failure.as_ref().map(|_| stage);
            self.first_failure = first_failure;
        }
        let delay = backoff_delay(config, attempt);
        let consecutive_failures = self.consecutive_errors;
        observability.emit(|| LedgerStreamEvent::RetryScheduled {
            family: self.family,
            operation: self.operation,
            stage,
            status: status.clone(),
            consecutive_failures,
            delay,
        });
        Some(delay)
    }
}

pub(super) fn backoff_delay(config: &LedgerStreamConfig, attempt: u32) -> Duration {
    let multiplier = 2_u32.saturating_pow(attempt);
    let exponential = config.base_retry_delay.saturating_mul(multiplier);
    let capped = exponential.min(config.max_retry_delay);
    capped.saturating_add(random_jitter(config.retry_jitter))
}

fn random_jitter(maximum: Duration) -> Duration {
    if maximum.is_zero() {
        return Duration::ZERO;
    }
    let maximum_nanos = u64::try_from(maximum.as_nanos()).unwrap_or(u64::MAX);
    // Hashing with a fresh `RandomState`, randomly seeded per instance, yields an unpredictable
    // sample without a `rand` dependency.
    let sample = RandomState::new().hash_one(());
    let jitter_nanos = if maximum_nanos == u64::MAX {
        sample
    } else {
        sample % (maximum_nanos + 1)
    };
    Duration::from_nanos(jitter_nanos)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALLER: RequestBounds = RequestBounds::CallerSupplied;
    const SERVER: RequestBounds = RequestBounds::ServerReported;

    #[test]
    fn internal_is_terminal_in_both_phases() {
        let status = Status::internal("client idle-body watchdog task panicked");
        assert!(!transient(&status, FailurePhase::Body, SERVER));
        assert!(!transient(&status, FailurePhase::Dispatch, SERVER));
    }

    #[test]
    fn server_reported_stream_reset_codes_are_transient_only_mid_body() {
        for status in [
            Status::cancelled("server cancelled request"),
            Status::unknown("server failed request"),
        ] {
            assert!(transient(&status, FailurePhase::Body, CALLER));
            assert!(!transient(&status, FailurePhase::Dispatch, CALLER));
        }
    }

    #[test]
    fn transport_sourced_unknown_is_transient_during_dispatch() {
        let status = Status::from_error(Box::new(std::io::Error::from(
            std::io::ErrorKind::ConnectionReset,
        )));
        assert_eq!(status.code(), Code::Unknown);
        assert!(status.source().is_some());
        assert!(transient(&status, FailurePhase::Dispatch, CALLER));
    }

    #[test]
    fn dispatch_set_is_transient_in_both_phases() {
        let status = Status::unavailable("connection refused");
        assert!(transient(&status, FailurePhase::Dispatch, CALLER));
        assert!(transient(&status, FailurePhase::Body, CALLER));
    }

    fn status_with_reason(code: Code, reason: ErrorReason, bound: Option<&str>) -> Status {
        let mut error_info = ErrorInfo::default()
            .with_domain(ErrorReason::DOMAIN)
            .with_reason(reason.as_str_name());
        if let Some(bound) = bound {
            error_info
                .metadata
                .insert("bound".to_owned(), bound.to_owned());
        }
        let details = crate::proto::google::rpc::Status {
            code: code.into(),
            message: "request failed".to_owned(),
            details: vec![prost_types::Any::from_msg(&error_info).unwrap()],
        };
        Status::with_details(
            code,
            details.message.clone(),
            details.encode_to_vec().into(),
        )
    }

    fn above_latest_available(bound: &str) -> Status {
        status_with_reason(
            Code::OutOfRange,
            ErrorReason::AboveLatestAvailable,
            Some(bound),
        )
    }

    #[test]
    fn checkpoint_too_large_is_terminal_in_both_phases() {
        let status = status_with_reason(
            Code::ResourceExhausted,
            ErrorReason::CheckpointTooLarge,
            None,
        );
        for bounds in [CALLER, SERVER] {
            assert!(!transient(&status, FailurePhase::Dispatch, bounds));
            assert!(!transient(&status, FailurePhase::Body, bounds));
        }
    }

    #[test]
    fn resource_exhausted_without_checkpoint_too_large_is_transient() {
        let status = Status::resource_exhausted("rate limited");
        assert!(transient(&status, FailurePhase::Dispatch, CALLER));
        assert!(transient(&status, FailurePhase::Body, CALLER));
    }

    #[test]
    fn cursor_above_latest_available_is_transient_in_both_phases() {
        let status = above_latest_available("cursor");
        for bounds in [CALLER, SERVER] {
            assert!(transient(&status, FailurePhase::Dispatch, bounds));
            assert!(transient(&status, FailurePhase::Body, bounds));
        }
    }

    #[test]
    fn caller_checkpoint_bound_above_latest_available_is_terminal() {
        for bound in ["start_checkpoint", "end_checkpoint"] {
            let status = above_latest_available(bound);
            assert!(
                !transient(&status, FailurePhase::Dispatch, CALLER),
                "{bound}"
            );
            assert!(!transient(&status, FailurePhase::Body, CALLER), "{bound}");
        }
    }

    #[test]
    fn server_reported_checkpoint_bound_above_latest_available_is_transient() {
        for bound in ["start_checkpoint", "end_checkpoint"] {
            let status = above_latest_available(bound);
            assert!(
                transient(&status, FailurePhase::Dispatch, SERVER),
                "{bound}"
            );
            assert!(transient(&status, FailurePhase::Body, SERVER), "{bound}");
        }
    }

    #[test]
    fn out_of_range_without_a_server_reported_bound_past_the_tip_is_terminal() {
        let below_earliest_available =
            status_with_reason(Code::OutOfRange, ErrorReason::BelowEarliestAvailable, None);
        let missing_bound =
            status_with_reason(Code::OutOfRange, ErrorReason::AboveLatestAvailable, None);
        let without_reason = Status::out_of_range("requested data above latest available");
        for status in [
            below_earliest_available.clone(),
            missing_bound,
            without_reason.clone(),
        ] {
            assert!(
                !transient(&status, FailurePhase::Dispatch, CALLER),
                "{status:?}"
            );
            assert!(
                !transient(&status, FailurePhase::Body, CALLER),
                "{status:?}"
            );
        }
        for status in [below_earliest_available, without_reason] {
            assert!(
                !transient(&status, FailurePhase::Dispatch, SERVER),
                "{status:?}"
            );
            assert!(
                !transient(&status, FailurePhase::Body, SERVER),
                "{status:?}"
            );
        }
    }
}
