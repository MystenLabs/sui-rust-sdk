pub(crate) mod _field_impls {
    #![allow(clippy::wrong_self_convention)]
    use super::*;
    use crate::field::MessageFields;
    use crate::field::MessageField;
    impl CheckpointPart {
        pub const SEQUENCE_NUMBER_FIELD: &'static MessageField = &MessageField {
            name: "sequence_number",
            json_name: "sequenceNumber",
            number: 1i32,
            message_fields: None,
        };
        pub const DIGEST_FIELD: &'static MessageField = &MessageField {
            name: "digest",
            json_name: "digest",
            number: 2i32,
            message_fields: None,
        };
        pub const SUMMARY_FIELD: &'static MessageField = &MessageField {
            name: "summary",
            json_name: "summary",
            number: 3i32,
            message_fields: Some(CheckpointSummary::FIELDS),
        };
        pub const SIGNATURE_FIELD: &'static MessageField = &MessageField {
            name: "signature",
            json_name: "signature",
            number: 4i32,
            message_fields: Some(ValidatorAggregatedSignature::FIELDS),
        };
        pub const CONTENTS_FIELD: &'static MessageField = &MessageField {
            name: "contents",
            json_name: "contents",
            number: 5i32,
            message_fields: Some(CheckpointContentsPart::FIELDS),
        };
        pub const TRANSACTIONS_FIELD: &'static MessageField = &MessageField {
            name: "transactions",
            json_name: "transactions",
            number: 6i32,
            message_fields: Some(ExecutedTransaction::FIELDS),
        };
        pub const OBJECTS_FIELD: &'static MessageField = &MessageField {
            name: "objects",
            json_name: "objects",
            number: 7i32,
            message_fields: Some(ObjectSet::FIELDS),
        };
        pub const PART_INDEX_FIELD: &'static MessageField = &MessageField {
            name: "part_index",
            json_name: "partIndex",
            number: 8i32,
            message_fields: None,
        };
        pub const IS_LAST_FIELD: &'static MessageField = &MessageField {
            name: "is_last",
            json_name: "isLast",
            number: 9i32,
            message_fields: None,
        };
        pub const FIRST_TX_INDEX_FIELD: &'static MessageField = &MessageField {
            name: "first_tx_index",
            json_name: "firstTxIndex",
            number: 10i32,
            message_fields: None,
        };
        pub const TOTAL_TRANSACTIONS_FIELD: &'static MessageField = &MessageField {
            name: "total_transactions",
            json_name: "totalTransactions",
            number: 11i32,
            message_fields: None,
        };
        pub const FIRST_TX_SEQUENCE_NUMBER_FIELD: &'static MessageField = &MessageField {
            name: "first_tx_sequence_number",
            json_name: "firstTxSequenceNumber",
            number: 12i32,
            message_fields: None,
        };
        pub const OBJECTS_CONTINUE_FIELD: &'static MessageField = &MessageField {
            name: "objects_continue",
            json_name: "objectsContinue",
            number: 13i32,
            message_fields: None,
        };
        pub const CONTINUATION_EVENTS_FIELD: &'static MessageField = &MessageField {
            name: "continuation_events",
            json_name: "continuationEvents",
            number: 14i32,
            message_fields: Some(Event::FIELDS),
        };
        pub const EVENTS_CONTINUE_FIELD: &'static MessageField = &MessageField {
            name: "events_continue",
            json_name: "eventsContinue",
            number: 15i32,
            message_fields: None,
        };
    }
    impl MessageFields for CheckpointPart {
        const FIELDS: &'static [&'static MessageField] = &[
            Self::SEQUENCE_NUMBER_FIELD,
            Self::DIGEST_FIELD,
            Self::SUMMARY_FIELD,
            Self::SIGNATURE_FIELD,
            Self::CONTENTS_FIELD,
            Self::TRANSACTIONS_FIELD,
            Self::OBJECTS_FIELD,
            Self::PART_INDEX_FIELD,
            Self::IS_LAST_FIELD,
            Self::FIRST_TX_INDEX_FIELD,
            Self::TOTAL_TRANSACTIONS_FIELD,
            Self::FIRST_TX_SEQUENCE_NUMBER_FIELD,
            Self::OBJECTS_CONTINUE_FIELD,
            Self::CONTINUATION_EVENTS_FIELD,
            Self::EVENTS_CONTINUE_FIELD,
        ];
    }
    impl CheckpointPart {
        pub fn path_builder() -> CheckpointPartFieldPathBuilder {
            CheckpointPartFieldPathBuilder::new()
        }
    }
    pub struct CheckpointPartFieldPathBuilder {
        path: Vec<&'static str>,
    }
    impl CheckpointPartFieldPathBuilder {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self { path: Default::default() }
        }
        #[doc(hidden)]
        pub fn new_with_base(base: Vec<&'static str>) -> Self {
            Self { path: base }
        }
        pub fn finish(self) -> String {
            self.path.join(".")
        }
        pub fn sequence_number(mut self) -> String {
            self.path.push(CheckpointPart::SEQUENCE_NUMBER_FIELD.name);
            self.finish()
        }
        pub fn digest(mut self) -> String {
            self.path.push(CheckpointPart::DIGEST_FIELD.name);
            self.finish()
        }
        pub fn summary(mut self) -> CheckpointSummaryFieldPathBuilder {
            self.path.push(CheckpointPart::SUMMARY_FIELD.name);
            CheckpointSummaryFieldPathBuilder::new_with_base(self.path)
        }
        pub fn signature(mut self) -> ValidatorAggregatedSignatureFieldPathBuilder {
            self.path.push(CheckpointPart::SIGNATURE_FIELD.name);
            ValidatorAggregatedSignatureFieldPathBuilder::new_with_base(self.path)
        }
        pub fn contents(mut self) -> CheckpointContentsPartFieldPathBuilder {
            self.path.push(CheckpointPart::CONTENTS_FIELD.name);
            CheckpointContentsPartFieldPathBuilder::new_with_base(self.path)
        }
        pub fn transactions(mut self) -> ExecutedTransactionFieldPathBuilder {
            self.path.push(CheckpointPart::TRANSACTIONS_FIELD.name);
            ExecutedTransactionFieldPathBuilder::new_with_base(self.path)
        }
        pub fn objects(mut self) -> ObjectSetFieldPathBuilder {
            self.path.push(CheckpointPart::OBJECTS_FIELD.name);
            ObjectSetFieldPathBuilder::new_with_base(self.path)
        }
        pub fn part_index(mut self) -> String {
            self.path.push(CheckpointPart::PART_INDEX_FIELD.name);
            self.finish()
        }
        pub fn is_last(mut self) -> String {
            self.path.push(CheckpointPart::IS_LAST_FIELD.name);
            self.finish()
        }
        pub fn first_tx_index(mut self) -> String {
            self.path.push(CheckpointPart::FIRST_TX_INDEX_FIELD.name);
            self.finish()
        }
        pub fn total_transactions(mut self) -> String {
            self.path.push(CheckpointPart::TOTAL_TRANSACTIONS_FIELD.name);
            self.finish()
        }
        pub fn first_tx_sequence_number(mut self) -> String {
            self.path.push(CheckpointPart::FIRST_TX_SEQUENCE_NUMBER_FIELD.name);
            self.finish()
        }
        pub fn objects_continue(mut self) -> String {
            self.path.push(CheckpointPart::OBJECTS_CONTINUE_FIELD.name);
            self.finish()
        }
        pub fn continuation_events(mut self) -> EventFieldPathBuilder {
            self.path.push(CheckpointPart::CONTINUATION_EVENTS_FIELD.name);
            EventFieldPathBuilder::new_with_base(self.path)
        }
        pub fn events_continue(mut self) -> String {
            self.path.push(CheckpointPart::EVENTS_CONTINUE_FIELD.name);
            self.finish()
        }
    }
    impl CheckpointContentsPart {
        pub const DIGEST_FIELD: &'static MessageField = &MessageField {
            name: "digest",
            json_name: "digest",
            number: 2i32,
            message_fields: None,
        };
        pub const VERSION_FIELD: &'static MessageField = &MessageField {
            name: "version",
            json_name: "version",
            number: 3i32,
            message_fields: None,
        };
        pub const TRANSACTIONS_FIELD: &'static MessageField = &MessageField {
            name: "transactions",
            json_name: "transactions",
            number: 4i32,
            message_fields: Some(CheckpointedTransactionInfo::FIELDS),
        };
    }
    impl MessageFields for CheckpointContentsPart {
        const FIELDS: &'static [&'static MessageField] = &[
            Self::DIGEST_FIELD,
            Self::VERSION_FIELD,
            Self::TRANSACTIONS_FIELD,
        ];
    }
    impl CheckpointContentsPart {
        pub fn path_builder() -> CheckpointContentsPartFieldPathBuilder {
            CheckpointContentsPartFieldPathBuilder::new()
        }
    }
    pub struct CheckpointContentsPartFieldPathBuilder {
        path: Vec<&'static str>,
    }
    impl CheckpointContentsPartFieldPathBuilder {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self { path: Default::default() }
        }
        #[doc(hidden)]
        pub fn new_with_base(base: Vec<&'static str>) -> Self {
            Self { path: base }
        }
        pub fn finish(self) -> String {
            self.path.join(".")
        }
        pub fn digest(mut self) -> String {
            self.path.push(CheckpointContentsPart::DIGEST_FIELD.name);
            self.finish()
        }
        pub fn version(mut self) -> String {
            self.path.push(CheckpointContentsPart::VERSION_FIELD.name);
            self.finish()
        }
        pub fn transactions(mut self) -> CheckpointedTransactionInfoFieldPathBuilder {
            self.path.push(CheckpointContentsPart::TRANSACTIONS_FIELD.name);
            CheckpointedTransactionInfoFieldPathBuilder::new_with_base(self.path)
        }
    }
    impl GetCheckpointPartsRequest {
        pub const SEQUENCE_NUMBER_FIELD: &'static MessageField = &MessageField {
            name: "sequence_number",
            json_name: "sequenceNumber",
            number: 1i32,
            message_fields: None,
        };
        pub const DIGEST_FIELD: &'static MessageField = &MessageField {
            name: "digest",
            json_name: "digest",
            number: 2i32,
            message_fields: None,
        };
        pub const READ_MASK_FIELD: &'static MessageField = &MessageField {
            name: "read_mask",
            json_name: "readMask",
            number: 3i32,
            message_fields: None,
        };
        pub const RESUME_TOKEN_FIELD: &'static MessageField = &MessageField {
            name: "resume_token",
            json_name: "resumeToken",
            number: 4i32,
            message_fields: None,
        };
    }
    impl MessageFields for GetCheckpointPartsRequest {
        const FIELDS: &'static [&'static MessageField] = &[
            Self::SEQUENCE_NUMBER_FIELD,
            Self::DIGEST_FIELD,
            Self::READ_MASK_FIELD,
            Self::RESUME_TOKEN_FIELD,
        ];
    }
    impl GetCheckpointPartsRequest {
        pub fn path_builder() -> GetCheckpointPartsRequestFieldPathBuilder {
            GetCheckpointPartsRequestFieldPathBuilder::new()
        }
    }
    pub struct GetCheckpointPartsRequestFieldPathBuilder {
        path: Vec<&'static str>,
    }
    impl GetCheckpointPartsRequestFieldPathBuilder {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self { path: Default::default() }
        }
        #[doc(hidden)]
        pub fn new_with_base(base: Vec<&'static str>) -> Self {
            Self { path: base }
        }
        pub fn finish(self) -> String {
            self.path.join(".")
        }
        pub fn sequence_number(mut self) -> String {
            self.path.push(GetCheckpointPartsRequest::SEQUENCE_NUMBER_FIELD.name);
            self.finish()
        }
        pub fn digest(mut self) -> String {
            self.path.push(GetCheckpointPartsRequest::DIGEST_FIELD.name);
            self.finish()
        }
        pub fn read_mask(mut self) -> String {
            self.path.push(GetCheckpointPartsRequest::READ_MASK_FIELD.name);
            self.finish()
        }
        pub fn resume_token(mut self) -> String {
            self.path.push(GetCheckpointPartsRequest::RESUME_TOKEN_FIELD.name);
            self.finish()
        }
    }
    impl GetCheckpointPartsResponse {
        pub const PART_FIELD: &'static MessageField = &MessageField {
            name: "part",
            json_name: "part",
            number: 1i32,
            message_fields: Some(CheckpointPart::FIELDS),
        };
        pub const RESUME_TOKEN_FIELD: &'static MessageField = &MessageField {
            name: "resume_token",
            json_name: "resumeToken",
            number: 2i32,
            message_fields: None,
        };
    }
    impl MessageFields for GetCheckpointPartsResponse {
        const FIELDS: &'static [&'static MessageField] = &[
            Self::PART_FIELD,
            Self::RESUME_TOKEN_FIELD,
        ];
    }
    impl GetCheckpointPartsResponse {
        pub fn path_builder() -> GetCheckpointPartsResponseFieldPathBuilder {
            GetCheckpointPartsResponseFieldPathBuilder::new()
        }
    }
    pub struct GetCheckpointPartsResponseFieldPathBuilder {
        path: Vec<&'static str>,
    }
    impl GetCheckpointPartsResponseFieldPathBuilder {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self { path: Default::default() }
        }
        #[doc(hidden)]
        pub fn new_with_base(base: Vec<&'static str>) -> Self {
            Self { path: base }
        }
        pub fn finish(self) -> String {
            self.path.join(".")
        }
        pub fn part(mut self) -> CheckpointPartFieldPathBuilder {
            self.path.push(GetCheckpointPartsResponse::PART_FIELD.name);
            CheckpointPartFieldPathBuilder::new_with_base(self.path)
        }
        pub fn resume_token(mut self) -> String {
            self.path.push(GetCheckpointPartsResponse::RESUME_TOKEN_FIELD.name);
            self.finish()
        }
    }
    impl ListCheckpointPartsRequest {
        pub const READ_MASK_FIELD: &'static MessageField = &MessageField {
            name: "read_mask",
            json_name: "readMask",
            number: 1i32,
            message_fields: None,
        };
        pub const START_CHECKPOINT_FIELD: &'static MessageField = &MessageField {
            name: "start_checkpoint",
            json_name: "startCheckpoint",
            number: 2i32,
            message_fields: None,
        };
        pub const END_CHECKPOINT_FIELD: &'static MessageField = &MessageField {
            name: "end_checkpoint",
            json_name: "endCheckpoint",
            number: 3i32,
            message_fields: None,
        };
        pub const FILTER_FIELD: &'static MessageField = &MessageField {
            name: "filter",
            json_name: "filter",
            number: 4i32,
            message_fields: Some(TransactionFilter::FIELDS),
        };
        pub const OPTIONS_FIELD: &'static MessageField = &MessageField {
            name: "options",
            json_name: "options",
            number: 5i32,
            message_fields: Some(QueryOptions::FIELDS),
        };
        pub const RESUME_TOKEN_FIELD: &'static MessageField = &MessageField {
            name: "resume_token",
            json_name: "resumeToken",
            number: 6i32,
            message_fields: None,
        };
    }
    impl MessageFields for ListCheckpointPartsRequest {
        const FIELDS: &'static [&'static MessageField] = &[
            Self::READ_MASK_FIELD,
            Self::START_CHECKPOINT_FIELD,
            Self::END_CHECKPOINT_FIELD,
            Self::FILTER_FIELD,
            Self::OPTIONS_FIELD,
            Self::RESUME_TOKEN_FIELD,
        ];
    }
    impl ListCheckpointPartsRequest {
        pub fn path_builder() -> ListCheckpointPartsRequestFieldPathBuilder {
            ListCheckpointPartsRequestFieldPathBuilder::new()
        }
    }
    pub struct ListCheckpointPartsRequestFieldPathBuilder {
        path: Vec<&'static str>,
    }
    impl ListCheckpointPartsRequestFieldPathBuilder {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self { path: Default::default() }
        }
        #[doc(hidden)]
        pub fn new_with_base(base: Vec<&'static str>) -> Self {
            Self { path: base }
        }
        pub fn finish(self) -> String {
            self.path.join(".")
        }
        pub fn read_mask(mut self) -> String {
            self.path.push(ListCheckpointPartsRequest::READ_MASK_FIELD.name);
            self.finish()
        }
        pub fn start_checkpoint(mut self) -> String {
            self.path.push(ListCheckpointPartsRequest::START_CHECKPOINT_FIELD.name);
            self.finish()
        }
        pub fn end_checkpoint(mut self) -> String {
            self.path.push(ListCheckpointPartsRequest::END_CHECKPOINT_FIELD.name);
            self.finish()
        }
        pub fn filter(mut self) -> TransactionFilterFieldPathBuilder {
            self.path.push(ListCheckpointPartsRequest::FILTER_FIELD.name);
            TransactionFilterFieldPathBuilder::new_with_base(self.path)
        }
        pub fn options(mut self) -> QueryOptionsFieldPathBuilder {
            self.path.push(ListCheckpointPartsRequest::OPTIONS_FIELD.name);
            QueryOptionsFieldPathBuilder::new_with_base(self.path)
        }
        pub fn resume_token(mut self) -> String {
            self.path.push(ListCheckpointPartsRequest::RESUME_TOKEN_FIELD.name);
            self.finish()
        }
    }
    impl ListCheckpointPartsResponse {
        pub const PART_FIELD: &'static MessageField = &MessageField {
            name: "part",
            json_name: "part",
            number: 1i32,
            message_fields: Some(CheckpointPart::FIELDS),
        };
        pub const WATERMARK_FIELD: &'static MessageField = &MessageField {
            name: "watermark",
            json_name: "watermark",
            number: 2i32,
            message_fields: Some(Watermark::FIELDS),
        };
        pub const RESUME_TOKEN_FIELD: &'static MessageField = &MessageField {
            name: "resume_token",
            json_name: "resumeToken",
            number: 3i32,
            message_fields: None,
        };
        pub const END_FIELD: &'static MessageField = &MessageField {
            name: "end",
            json_name: "end",
            number: 4i32,
            message_fields: Some(QueryEnd::FIELDS),
        };
    }
    impl MessageFields for ListCheckpointPartsResponse {
        const FIELDS: &'static [&'static MessageField] = &[
            Self::PART_FIELD,
            Self::WATERMARK_FIELD,
            Self::RESUME_TOKEN_FIELD,
            Self::END_FIELD,
        ];
    }
    impl ListCheckpointPartsResponse {
        pub fn path_builder() -> ListCheckpointPartsResponseFieldPathBuilder {
            ListCheckpointPartsResponseFieldPathBuilder::new()
        }
    }
    pub struct ListCheckpointPartsResponseFieldPathBuilder {
        path: Vec<&'static str>,
    }
    impl ListCheckpointPartsResponseFieldPathBuilder {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self { path: Default::default() }
        }
        #[doc(hidden)]
        pub fn new_with_base(base: Vec<&'static str>) -> Self {
            Self { path: base }
        }
        pub fn finish(self) -> String {
            self.path.join(".")
        }
        pub fn part(mut self) -> CheckpointPartFieldPathBuilder {
            self.path.push(ListCheckpointPartsResponse::PART_FIELD.name);
            CheckpointPartFieldPathBuilder::new_with_base(self.path)
        }
        pub fn watermark(mut self) -> WatermarkFieldPathBuilder {
            self.path.push(ListCheckpointPartsResponse::WATERMARK_FIELD.name);
            WatermarkFieldPathBuilder::new_with_base(self.path)
        }
        pub fn resume_token(mut self) -> String {
            self.path.push(ListCheckpointPartsResponse::RESUME_TOKEN_FIELD.name);
            self.finish()
        }
        pub fn end(mut self) -> QueryEndFieldPathBuilder {
            self.path.push(ListCheckpointPartsResponse::END_FIELD.name);
            QueryEndFieldPathBuilder::new_with_base(self.path)
        }
    }
    impl SubscribeCheckpointPartsRequest {
        pub const READ_MASK_FIELD: &'static MessageField = &MessageField {
            name: "read_mask",
            json_name: "readMask",
            number: 1i32,
            message_fields: None,
        };
        pub const FILTER_FIELD: &'static MessageField = &MessageField {
            name: "filter",
            json_name: "filter",
            number: 2i32,
            message_fields: Some(TransactionFilter::FIELDS),
        };
    }
    impl MessageFields for SubscribeCheckpointPartsRequest {
        const FIELDS: &'static [&'static MessageField] = &[
            Self::READ_MASK_FIELD,
            Self::FILTER_FIELD,
        ];
    }
    impl SubscribeCheckpointPartsRequest {
        pub fn path_builder() -> SubscribeCheckpointPartsRequestFieldPathBuilder {
            SubscribeCheckpointPartsRequestFieldPathBuilder::new()
        }
    }
    pub struct SubscribeCheckpointPartsRequestFieldPathBuilder {
        path: Vec<&'static str>,
    }
    impl SubscribeCheckpointPartsRequestFieldPathBuilder {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self { path: Default::default() }
        }
        #[doc(hidden)]
        pub fn new_with_base(base: Vec<&'static str>) -> Self {
            Self { path: base }
        }
        pub fn finish(self) -> String {
            self.path.join(".")
        }
        pub fn read_mask(mut self) -> String {
            self.path.push(SubscribeCheckpointPartsRequest::READ_MASK_FIELD.name);
            self.finish()
        }
        pub fn filter(mut self) -> TransactionFilterFieldPathBuilder {
            self.path.push(SubscribeCheckpointPartsRequest::FILTER_FIELD.name);
            TransactionFilterFieldPathBuilder::new_with_base(self.path)
        }
    }
    impl SubscribeCheckpointPartsResponse {
        pub const PART_FIELD: &'static MessageField = &MessageField {
            name: "part",
            json_name: "part",
            number: 1i32,
            message_fields: Some(CheckpointPart::FIELDS),
        };
        pub const WATERMARK_FIELD: &'static MessageField = &MessageField {
            name: "watermark",
            json_name: "watermark",
            number: 2i32,
            message_fields: Some(Watermark::FIELDS),
        };
        pub const RESUME_TOKEN_FIELD: &'static MessageField = &MessageField {
            name: "resume_token",
            json_name: "resumeToken",
            number: 3i32,
            message_fields: None,
        };
    }
    impl MessageFields for SubscribeCheckpointPartsResponse {
        const FIELDS: &'static [&'static MessageField] = &[
            Self::PART_FIELD,
            Self::WATERMARK_FIELD,
            Self::RESUME_TOKEN_FIELD,
        ];
    }
    impl SubscribeCheckpointPartsResponse {
        pub fn path_builder() -> SubscribeCheckpointPartsResponseFieldPathBuilder {
            SubscribeCheckpointPartsResponseFieldPathBuilder::new()
        }
    }
    pub struct SubscribeCheckpointPartsResponseFieldPathBuilder {
        path: Vec<&'static str>,
    }
    impl SubscribeCheckpointPartsResponseFieldPathBuilder {
        #[allow(clippy::new_without_default)]
        pub fn new() -> Self {
            Self { path: Default::default() }
        }
        #[doc(hidden)]
        pub fn new_with_base(base: Vec<&'static str>) -> Self {
            Self { path: base }
        }
        pub fn finish(self) -> String {
            self.path.join(".")
        }
        pub fn part(mut self) -> CheckpointPartFieldPathBuilder {
            self.path.push(SubscribeCheckpointPartsResponse::PART_FIELD.name);
            CheckpointPartFieldPathBuilder::new_with_base(self.path)
        }
        pub fn watermark(mut self) -> WatermarkFieldPathBuilder {
            self.path.push(SubscribeCheckpointPartsResponse::WATERMARK_FIELD.name);
            WatermarkFieldPathBuilder::new_with_base(self.path)
        }
        pub fn resume_token(mut self) -> String {
            self.path.push(SubscribeCheckpointPartsResponse::RESUME_TOKEN_FIELD.name);
            self.finish()
        }
    }
}
