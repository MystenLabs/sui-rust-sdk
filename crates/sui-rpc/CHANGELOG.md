# Unreleased

## Breaking

- converting a `MultisigMemberPublicKey` or `MultisigMemberSignature`
  message to sui-sdk-types now fails when `scheme` is unset or is not a
  value of `SignatureScheme`. Before, such a member converted as an Ed25519
  member, because the `scheme()` getter returns `ED25519` in both cases. A
  client that omits the scheme of an Ed25519 member must now set it. The
  messages that this crate builds set it
- converting a `UserSignature` message to sui-sdk-types now fails when
  `scheme` is set and is not the scheme of the signature, and when `bcs` is
  set and the `signature` oneof holds another kind of signature. Before,
  `scheme` was not checked, and the oneof was not read when `bcs` was set.
  The oneof is still not converted when `bcs` is set, because a server may
  fill only the fields that a read mask selects

## Added

- add `SignatureScheme.SECP384R1` (9) and convert secp384r1 signatures and
  multisig members to and from sui-sdk-types. The protos are re-vendored
  from sui-apis, which also reserves what [#355] removed: value 8
  (`ZKLOGIN_V2`) and the `zklogin_v2` fields (`UserSignature` 7,
  `MultisigMemberSignature` 5)

[#355]: https://github.com/MystenLabs/sui-rust-sdk/pull/355

# [0.5.0] - 2026-12-01

## Breaking

- [#318] `faucet::FaucetClient::request` now returns `FaucetResponse`
  instead of `Vec<CoinInfo>`. It solves the faucet's v3 proof-of-work
  challenge on Tokio's blocking thread pool and submits it to `/v3/gas`,
  falling back to the v2 API only when the faucet does not serve
  `/v3/challenge`. A v3 payout reports the transaction digest and amount
  rather than coin objects
- [#337] [#339] [#342] ledger streams (`list_*` and `stream_*`) and
  `execute_transaction_and_wait_for_checkpoint` now require a server that
  sets `Watermark.cursor_position` on every List and Subscribe frame (sui
  1.84 and later); against an older server they fail with `DataLoss`

## Added

- [#336] [#337] add `client::Position`, a sortable point in ledger order,
  and `position`, the frame's `Watermark.cursor_position` as a `Position`,
  to `TransactionStreamFrame` and `EventStreamFrame`
- [#337] add `TransactionStreamStart::ResumeAt` and
  `EventStreamStart::ResumeAt`, which resume from a previous frame's
  `cursor` and `position`
- [#334] add `max_consecutive_retries` to `LedgerStreamConfig` and
  `ListConfig`, which bounds how many times in a row a stream retries a
  transient failure before yielding it as the terminal error; the count
  restarts whenever the stream makes progress
- [#324] `Client` transparently retries requests that the server provably
  never processed, following gRPC's transparent retry (gRFC A6): streams
  above the last stream id of a `NO_ERROR` GOAWAY or reset with
  `REFUSED_STREAM` are retried once, and requests cancelled before they
  were written are retried up to three times. A request the server may
  have processed is never resent, and the per-call deadline covers every
  attempt
- [#316] [#338] every request sends an `x-sui-client-protocol-version`
  header (`headers::X_SUI_CLIENT_PROTOCOL_VERSION`) carrying
  `headers::MAX_PROTOCOL_VERSION`, currently 144, the highest protocol
  version whose types the SDK can decode; caller-configured headers
  override it
- [#318] add `FaucetClient::create_challenge`, `PowChallenge::solve`, and
  `FaucetClient::submit`, along with `PowChallenge`, `PowSolution`,
  `FaucetResponse`, and `V3FaucetResponse`, for scheduling the faucet's
  proof of work separately. Faucet HTTP failures can be downcast to
  `FaucetError` to inspect the server's error code and any payout digest
  before retrying
- [#308] add `SignatureScheme.MLDSA65` and convert ML-DSA-65 signatures and
  multisig members to and from sui-sdk-types
- [#353] add zkLogin v2 authenticators: the `ZkLoginAuthenticatorV2` and
  `ZkLoginInputsV2` messages, `SignatureScheme.ZKLOGIN_V2`, and the
  `zklogin_v2` fields of `UserSignature` and `MultisigMemberSignature`,
  with conversions to and from sui-sdk-types
- [#338] add `ExecutionError.TRANSACTION_EXPIRED`
- [#348] add the `FROZEN_ADDRESS` source and the `seized_from` and
  `seize_auth` fields to `FundsWithdrawal`, and
  `EndOfEpochTransactionKind.FREEZE_LIST_CREATE`
- [#305] [#315] add `version` and `at_checkpoint` to `GetPackageRequest`,
  so that `package_id` can name an upgrade lineage by its original id
- [#320] add the `INSUFFICIENT_GAS_BALANCE` and
  `TRANSACTION_EXECUTION_FAILED` error reasons, `ErrorReason::DOMAIN`, and
  a `prost::Name` implementation for `ExecutionError`
- [#325] add `check_address_aliases` to `VerifySignatureRequest` and
  `address_aliases_checked` to `VerifySignatureResponse`
- [#333] add `start_transaction_index` and `end_transaction_index` to
  `ListTransactionsRequest`, and those along with `start_event_index` and
  `end_event_index` to `ListEventsRequest`, to start and end a listing
  partway through a checkpoint
- [#346] [#350] vendor the protos for the GraphQL Postgres migration: the
  `NOT_SERVED_HERE`, `NOT_READY`, `VERSION_NOT_RETAINED`, and
  `OBJECT_REMOVED` error reasons; `at_checkpoint` and `max_version` on
  `GetObjectRequest`; `LedgerService.ListObjectVersions` and
  `LedgerService.GetProtocolConfig`; `MovePackageService.ListSystemPackages`;
  cursor paging with version and checkpoint bounds for
  `ListPackageVersions`, which lists every package's versions when
  `package_id` is unset, and the `checkpoint`, `cursor`, and `original_id`
  fields of `PackageVersion`; and the transaction bounds,
  `ended_in_safe_mode`, `system_epoch_info`, and `epoch_commitments` fields
  of `Epoch`
- [#351] add an `ObjectFilter` `filter` to `ListOwnedObjectsRequest` and a
  `DynamicFieldFilter` `filter` to `ListDynamicFieldsRequest`
- [#352] add checkpoint-pinned reads (`at_checkpoint`) to `GetBalance`,
  `ListBalances`, `ListDynamicFields`, and `ListOwnedObjects`,
  `QueryOptions` cursor paging to the three List RPCs, `owner_kind` to
  `ListOwnedObjectsRequest`, and the `StateService.ListObjects` and
  `StateService.BatchGetBalances` RPCs

## Changed

- [#337] [#342] ledger streams order, deduplicate, and resume frames by
  `Watermark.cursor_position` instead of comparing opaque cursors and
  checkpoint coverage, and require it on every List and Subscribe frame; a
  frame without it ends the stream with `DataLoss`. Internally built requests
  and `list_*` pagination send each resume point as start or end fields
  together with its cursor
- [#337] [#342] `TransactionStreamStart::Resume` and
  `EventStreamStart::Resume` first list one match after their cursor to
  learn a position, deliver that List frame, and continue from it; a
  server's rejection of the cursor, as sui 1.84 and later reject a cursor
  minted without a position, ends the stream with that error, and a List
  frame without `cursor_position` ends it with `DataLoss`
- [#337] `stream_*` read masks no longer need to include the item's
  position fields
- [#334] [#337] `list_*` retries `OUT_OF_RANGE` with
  `ABOVE_LATEST_AVAILABLE` for any bound of a descending continuation,
  which it derives from a server-reported position, as when a lagging
  replica receives it; a caller's own checkpoint bounds above the tip stay
  terminal
- [#334] `list_*` now gives up after
  `ListConfig::DEFAULT_MAX_CONSECUTIVE_RETRIES` (3) consecutive transient
  failures by default, instead of retrying indefinitely; `stream_*` still
  retries indefinitely by default
- [#339] `execute_transaction_and_wait_for_checkpoint` waits for the
  transaction with a sender-filtered `stream_transactions` that starts at
  the node's checkpoint height, as reported by `GetServiceInfo`, instead of
  scanning every checkpoint from `SubscribeCheckpoints`
- [#334] `AuthenticatedEventsClient` reads events through the ledger
  streams, and `AuthenticatedEventsConfig::max_connect_retries` is replaced
  by `max_consecutive_retries`, behind the `unstable` feature
- update sui-sdk-types to 0.5.0 and sui-crypto to 0.5.0

## Deprecated

- [#337] `TransactionStreamStart::Resume` and `EventStreamStart::Resume`;
  use `ResumeAt`, which saves a List request

## Fixed

- [#335] `Subscribe` delivery no longer replays items and cursors behind
  the stream's resume point
- [#308] converting a `MultisigAggregatedSignature` message with
  `legacy_bitmap` set now fails when the bitmap cannot be serialized or
  disagrees with `bitmap`, instead of producing a signature that panics on
  serialization or reports different signers from `bitmap()` and
  `to_bytes()`

[#305]: https://github.com/MystenLabs/sui-rust-sdk/pull/305
[#308]: https://github.com/MystenLabs/sui-rust-sdk/pull/308
[#315]: https://github.com/MystenLabs/sui-rust-sdk/pull/315
[#316]: https://github.com/MystenLabs/sui-rust-sdk/pull/316
[#318]: https://github.com/MystenLabs/sui-rust-sdk/pull/318
[#320]: https://github.com/MystenLabs/sui-rust-sdk/pull/320
[#324]: https://github.com/MystenLabs/sui-rust-sdk/pull/324
[#325]: https://github.com/MystenLabs/sui-rust-sdk/pull/325
[#333]: https://github.com/MystenLabs/sui-rust-sdk/pull/333
[#334]: https://github.com/MystenLabs/sui-rust-sdk/pull/334
[#335]: https://github.com/MystenLabs/sui-rust-sdk/pull/335
[#336]: https://github.com/MystenLabs/sui-rust-sdk/pull/336
[#337]: https://github.com/MystenLabs/sui-rust-sdk/pull/337
[#338]: https://github.com/MystenLabs/sui-rust-sdk/pull/338
[#339]: https://github.com/MystenLabs/sui-rust-sdk/pull/339
[#342]: https://github.com/MystenLabs/sui-rust-sdk/pull/342
[#346]: https://github.com/MystenLabs/sui-rust-sdk/pull/346
[#348]: https://github.com/MystenLabs/sui-rust-sdk/pull/348
[#350]: https://github.com/MystenLabs/sui-rust-sdk/pull/350
[#351]: https://github.com/MystenLabs/sui-rust-sdk/pull/351
[#352]: https://github.com/MystenLabs/sui-rust-sdk/pull/352
[#353]: https://github.com/MystenLabs/sui-rust-sdk/pull/353

# [0.4.0] - 2026-09-09

## Added

- [`71ee84e1`] [`5f602785`] [`95a30b33`] add resumable ledger streams to
  `Client`: finite `list_checkpoints`, `list_transactions`, and
  `list_events` streams that yield response pages unchanged and continue
  `ItemLimit` and `ScanLimit` pagination automatically, and infinite
  `stream_checkpoints`, `stream_transactions`, and `stream_events` streams
  that start from `Tip`, a `Checkpoint`, or an opaque `Resume` cursor,
  replay history through the List RPCs, and then follow the ledger with
  either `Subscribe` (a live subscription with gap repair) or `Poll`
  delivery while retrying transient failures; tuned with
  `LedgerStreamConfig` and `ListConfig`, and observable through
  `LedgerStreamEvent` and `ListEvent` callbacks
- [`6d52810a`] [`8ef3d800`] add `Client::with_num_connections` to spread
  RPCs over several HTTP/2 connections instead of multiplexing every call
  over one, for workloads whose throughput is bounded by a single
  connection's flow-control window and driver task
- [#288] add `EndOfEpochTransactionKind.FORWARDING_ADDRESS_REGISTRY_CREATE`
- [#295] [#310] add the `SENDER_ALLOWANCE` source and the `funder` and
  `allowance` fields to `FundsWithdrawal`
- [#297] add `CommandArgumentError.INVALID_TX_CONTEXT`
- [#293] add the `VALIDITY` expiration kind and the `AllowedProposers`
  message to `TransactionExpiration`

## Changed

- update sui-sdk-types to 0.4.0 and sui-crypto to 0.4.0

[#288]: https://github.com/MystenLabs/sui-rust-sdk/pull/288
[#293]: https://github.com/MystenLabs/sui-rust-sdk/pull/293
[#295]: https://github.com/MystenLabs/sui-rust-sdk/pull/295
[#297]: https://github.com/MystenLabs/sui-rust-sdk/pull/297
[#310]: https://github.com/MystenLabs/sui-rust-sdk/pull/310
[`71ee84e1`]: https://github.com/mystenlabs/sui-rust-sdk/commit/71ee84e1
[`5f602785`]: https://github.com/mystenlabs/sui-rust-sdk/commit/5f602785
[`95a30b33`]: https://github.com/mystenlabs/sui-rust-sdk/commit/95a30b33
[`6d52810a`]: https://github.com/mystenlabs/sui-rust-sdk/commit/6d52810a
[`8ef3d800`]: https://github.com/mystenlabs/sui-rust-sdk/commit/8ef3d800

# [0.3.2] - 2026-07-16

## Added

- [#256] [#264] [#265] [#278] add filtered `ListCheckpoints`,
  `ListTransactions`, and `ListEvents` RPCs to the v2 `LedgerService`,
  filtered `SubscribeTransactions` and `SubscribeEvents` RPCs to the v2
  `SubscriptionService`, and a `filter` field on
  `SubscribeCheckpointsRequest`
- [#270] [#275] [`f3673da1`] add transaction and event filter protos with
  ergonomic builders in the v2 `filter` module
- [#263] add support for a lossless `configs` field on `ProtocolConfig`
- [`3ef25b50`] add `Client::with_response_headers_timeout`, a client-wide
  timeout enforced until response headers arrive (effectively a total
  deadline for unary calls)
- [`57343980`] [`4a8d5e66`] [`d2a753b0`] [`4bd29a1e`] add a `light_client`
  module behind the `unstable` feature: a `LightClient` facade with an
  `EpochCache` and a BLS-verifying committee ratchet driver, whose
  `prove_object_at_checkpoint` authenticates object inclusion or
  non-inclusion at a checkpoint against a trusted committee
- [`99ed1329`] [`b60bc5cc`] [`b1de5e3e`] add the v2alpha `ProofService`
  (`GetCheckpointObjectProof`) and a `Client::proof_client` accessor
  behind the `unstable` feature
- [`1f90fea3`] [#266] add `AuthenticatedEventsClient`, a streaming
  verifier that authenticates event streams against the on-chain
  `EventStreamHead`, behind the `unstable` feature
- [`69bbfacd`] [`bd694c52`] [`e7d374f1`] [`0db0303d`] add `RatchetConfig`
  (parallel end-of-epoch fetches, transient-failure retry, and a
  `max_ratchet_gap` cap) and `LightClient::with_archive` for
  archive-first historical reads, behind the `unstable` feature

## Changed

- [`668c7a3c`] [`ab33fca8`] harden the shared HTTP/2 connection against
  flow-control starvation: `Client::new` now sets explicit stream and
  connection receive windows (overridable with
  `Client::with_initial_stream_window_size` and
  `Client::with_initial_connection_window_size`), and a default-on
  idle-body watchdog (configurable via `Client::with_body_idle_timeout`
  or a per-request `BodyIdleTimeout` extension) reaps response streams
  that stop making progress
- [`e3292e9f`] floor hyper at 1.10 to exclude h2 versions with
  flow-control accounting bugs that can wedge a multiplexed connection
- [#286] [`b675bf93`] [`acd4e828`] shrink `Client` by moving its shared
  configuration behind an `Arc`, and box the large intermediate futures
  in the staking and execute-and-wait helpers

## Fixed

- [`fb3d25a2`] enforce the deadline set with `tonic::Request::set_timeout`
  across the whole response body, so a per-call deadline now bounds the
  entire call instead of only the response-headers phase
- [`9ee937f9`] poll the checkpoint subscription while executing in
  `execute_transaction_and_wait_for_checkpoint`, so long executions no
  longer starve the subscription and fail with a spurious
  `CheckpointStreamError`
- [`0f16029e`] follow empty pagination pages in the `list_owned_objects`,
  `list_dynamic_fields`, `list_balances`, and `list_package_versions`
  streams instead of silently dropping the remaining pages
- [#283] resolve staking pools in pages in `Client::calculate_rewards` so
  a single call cannot build a transaction too large to run
- [#287] handle duplicate submissions in
  `execute_transaction_and_wait_for_checkpoint`: a ledger probe now races
  the execution RPC so an already committed transaction is returned
  without waiting for execution to finish, and an execution error is
  downgraded to success when the ledger shows the transaction in a
  checkpoint

[#256]: https://github.com/MystenLabs/sui-rust-sdk/pull/256
[#263]: https://github.com/MystenLabs/sui-rust-sdk/pull/263
[#264]: https://github.com/MystenLabs/sui-rust-sdk/pull/264
[#265]: https://github.com/MystenLabs/sui-rust-sdk/pull/265
[#266]: https://github.com/MystenLabs/sui-rust-sdk/pull/266
[#270]: https://github.com/MystenLabs/sui-rust-sdk/pull/270
[#275]: https://github.com/MystenLabs/sui-rust-sdk/pull/275
[#278]: https://github.com/MystenLabs/sui-rust-sdk/pull/278
[#283]: https://github.com/MystenLabs/sui-rust-sdk/pull/283
[#286]: https://github.com/MystenLabs/sui-rust-sdk/pull/286
[#287]: https://github.com/MystenLabs/sui-rust-sdk/pull/287
[`f3673da1`]: https://github.com/mystenlabs/sui-rust-sdk/commit/f3673da1
[`3ef25b50`]: https://github.com/mystenlabs/sui-rust-sdk/commit/3ef25b50
[`57343980`]: https://github.com/mystenlabs/sui-rust-sdk/commit/57343980
[`4a8d5e66`]: https://github.com/mystenlabs/sui-rust-sdk/commit/4a8d5e66
[`d2a753b0`]: https://github.com/mystenlabs/sui-rust-sdk/commit/d2a753b0
[`4bd29a1e`]: https://github.com/mystenlabs/sui-rust-sdk/commit/4bd29a1e
[`99ed1329`]: https://github.com/mystenlabs/sui-rust-sdk/commit/99ed1329
[`b60bc5cc`]: https://github.com/mystenlabs/sui-rust-sdk/commit/b60bc5cc
[`b1de5e3e`]: https://github.com/mystenlabs/sui-rust-sdk/commit/b1de5e3e
[`1f90fea3`]: https://github.com/mystenlabs/sui-rust-sdk/commit/1f90fea3
[`69bbfacd`]: https://github.com/mystenlabs/sui-rust-sdk/commit/69bbfacd
[`bd694c52`]: https://github.com/mystenlabs/sui-rust-sdk/commit/bd694c52
[`e7d374f1`]: https://github.com/mystenlabs/sui-rust-sdk/commit/e7d374f1
[`0db0303d`]: https://github.com/mystenlabs/sui-rust-sdk/commit/0db0303d
[`668c7a3c`]: https://github.com/mystenlabs/sui-rust-sdk/commit/668c7a3c
[`ab33fca8`]: https://github.com/mystenlabs/sui-rust-sdk/commit/ab33fca8
[`e3292e9f`]: https://github.com/mystenlabs/sui-rust-sdk/commit/e3292e9f
[`b675bf93`]: https://github.com/mystenlabs/sui-rust-sdk/commit/b675bf93
[`acd4e828`]: https://github.com/mystenlabs/sui-rust-sdk/commit/acd4e828
[`fb3d25a2`]: https://github.com/mystenlabs/sui-rust-sdk/commit/fb3d25a2
[`9ee937f9`]: https://github.com/mystenlabs/sui-rust-sdk/commit/9ee937f9
[`0f16029e`]: https://github.com/mystenlabs/sui-rust-sdk/commit/0f16029e

# [0.3.1] - 2026-04-13

## Added

- [#233] make `Client::calculate_rewards` and
  `Client::get_validator_address_by_pool_id` public
- [#235] allow constructing a `Client` from a configured tonic `Endpoint`
- [#237] add support for user-provided request middleware via
  `Client::request_layer`, which wraps all outbound RPC requests with an
  arbitrary `tower::Layer`

## Changed

- [#236] update the default endpoint configuration

[#233]: https://github.com/MystenLabs/sui-rust-sdk/pull/233
[#235]: https://github.com/MystenLabs/sui-rust-sdk/pull/235
[#236]: https://github.com/MystenLabs/sui-rust-sdk/pull/236
[#237]: https://github.com/MystenLabs/sui-rust-sdk/pull/237

# [0.3.0] - 2026-03-23

## Added

- [#216] add support for `Object.display` and `SimulateTransactionResponse.suggested_gas_price`
- [#231] add proto support for `AccumulatorValue::EventDigest` and `AccumulatorValue::IntegerTuple`
  for authenticated event streams
- add `Unimplemented*` default stubs for all generated gRPC service traits

## Fixed

- [#228] box `FieldViolation` in `TryFromProtoError` to reduce stack size
- [#212] handle the case where a transaction has already been executed
- support partial errors in `Object.display`

[#212]: https://github.com/MystenLabs/sui-rust-sdk/pull/212
[#216]: https://github.com/MystenLabs/sui-rust-sdk/pull/216
[#228]: https://github.com/MystenLabs/sui-rust-sdk/pull/228
[#231]: https://github.com/MystenLabs/sui-rust-sdk/pull/231

# [0.2.2] - 2026-01-20

## Added

- [#202] add support for TransactionKind::ProgrammableSystemTransaction
- [#204] add support for EndOfEpochTransactionKind::WriteAccumulatorStorageCost

[#202]: https://github.com/MystenLabs/sui-rust-sdk/pull/202
[#204]: https://github.com/MystenLabs/sui-rust-sdk/pull/204

# [0.2.1] - 2026-01-07

## Added

- [#185] add `address_balance` and `coin_balance` fields to Balance message

[#185]: https://github.com/MystenLabs/sui-rust-sdk/pull/185

# [0.2.0] - 2026-01-05

## Added

- Added support for address balances [#179]
- Added support for address aliases [#177]
- Added support for CheckpointContents V2 [#180]

[#177]: https://github.com/MystenLabs/sui-rust-sdk/pull/177
[#179]: https://github.com/MystenLabs/sui-rust-sdk/pull/179
[#180]: https://github.com/MystenLabs/sui-rust-sdk/pull/180

# [0.1.1] - 2025-12-11

## Added

- Added new move vm adapter error variants

# [0.1.0] - 2025-11-07

## Changed

- Updated to rust 2024 edition [#171]
- Updated to tonic/prost 0.14 [#168]
- Removed `Into` requirement for setters of primitive types [`ec1547f1`]
- Changed interceptor to allow for adding headers to all requests [`31ae830f`]
- Removed v2beta2 protos and client

[#171]: https://github.com/MystenLabs/sui-rust-sdk/pull/171
[#168]: https://github.com/MystenLabs/sui-rust-sdk/pull/168
[`ec1547f1`]: https://github.com/mystenlabs/sui-rust-sdk/commit/ec1547f1
[`31ae830f`]: https://github.com/mystenlabs/sui-rust-sdk/commit/31ae830f

# [0.0.8] - 2025-10-03

## Added

- Support for field path builders for proto messages
- Support for field accessors and builder methods for proto messages
- Add `Client::execute_transaction_and_wait_for_checkpoint` method
- Add support for `sui.rpc.v2` proto package which will be stabilized in sui v1.58
- Add `Stream` based methods on `Client` for the various `List*` service apis.
- Add coin selection methods on `Client`
- Move the `FaucetClient` here from `sui-graphql-client`

# [0.0.7] - 2025-08-29

## Added

- Added urls for the foundation provided, public-good rpc infrastructure ([`84f088d5`])
- Added NameService protos ([`0a155205`])
- Added helper for fetching staking information ([`8bc0ff52`])

## Changed

- Use BTreeMap for all map fields ([`9a79aa5b`])
- Marked all protos with non_exhaustive ([`5191506d`])
- Renamed shared -> consensus ([`cab42748`])
- Selected tls-ring backend ([`2b37ade0`])
- Updated vendored proto with CoinRegistry changes ([`72bef2c8`])
- Update to use version 0.0.7 of `sui-sdk-types`

[`84f088d5`]: https://github.com/mystenlabs/sui-rust-sdk/commit/84f088d5
[`9a79aa5b`]: https://github.com/mystenlabs/sui-rust-sdk/commit/9a79aa5b
[`5191506d`]: https://github.com/mystenlabs/sui-rust-sdk/commit/5191506d
[`0a155205`]: https://github.com/mystenlabs/sui-rust-sdk/commit/0a155205
[`8bc0ff52`]: https://github.com/mystenlabs/sui-rust-sdk/commit/8bc0ff52
[`cab42748`]: https://github.com/mystenlabs/sui-rust-sdk/commit/cab42748
[`2b37ade0`]: https://github.com/mystenlabs/sui-rust-sdk/commit/2b37ade0
[`72bef2c8`]: https://github.com/mystenlabs/sui-rust-sdk/commit/72bef2c8

# [0.0.6] - 2025-07-16

Initial release

[0.4.0]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.4.0
[0.3.2]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.3.2
[0.3.1]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.3.1
[0.3.0]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.3.0
[0.2.2]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.2.2
[0.2.1]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.2.1
[0.2.0]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.2.0
[0.1.1]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.1.1
[0.1.0]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.1.0
[0.0.8]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.0.8
[0.0.7]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.0.7
[0.0.6]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-rpc-0.0.6
