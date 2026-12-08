mod _accessor_impls {
    #![allow(clippy::useless_conversion)]
    impl super::CheckpointContentsPart {
        pub const fn const_default() -> Self {
            Self {
                digest: None,
                version: None,
                transactions: Vec::new(),
            }
        }
        #[doc(hidden)]
        pub fn default_instance() -> &'static Self {
            static DEFAULT: super::CheckpointContentsPart = super::CheckpointContentsPart::const_default();
            &DEFAULT
        }
        ///If `digest` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn digest_opt_mut(&mut self) -> Option<&mut String> {
            self.digest.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `digest`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn digest_mut(&mut self) -> &mut String {
            self.digest.get_or_insert_default()
        }
        ///If `digest` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn digest_opt(&self) -> Option<&str> {
            self.digest.as_ref().map(|field| field as _)
        }
        ///Sets `digest` with the provided value.
        pub fn set_digest<T: Into<String>>(&mut self, field: T) {
            self.digest = Some(field.into().into());
        }
        ///Sets `digest` with the provided value.
        pub fn with_digest<T: Into<String>>(mut self, field: T) -> Self {
            self.set_digest(field.into());
            self
        }
        ///If `version` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn version_opt_mut(&mut self) -> Option<&mut i32> {
            self.version.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `version`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn version_mut(&mut self) -> &mut i32 {
            self.version.get_or_insert_default()
        }
        ///If `version` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn version_opt(&self) -> Option<i32> {
            self.version.as_ref().map(|field| *field)
        }
        ///Sets `version` with the provided value.
        pub fn set_version(&mut self, field: i32) {
            self.version = Some(field);
        }
        ///Sets `version` with the provided value.
        pub fn with_version(mut self, field: i32) -> Self {
            self.set_version(field);
            self
        }
        ///Returns the value of `transactions`, or the default value if `transactions` is unset.
        pub fn transactions(&self) -> &[super::super::v2::CheckpointedTransactionInfo] {
            &self.transactions
        }
        ///Returns a mutable reference to `transactions`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn transactions_mut(
            &mut self,
        ) -> &mut Vec<super::super::v2::CheckpointedTransactionInfo> {
            &mut self.transactions
        }
        ///Sets `transactions` with the provided value.
        pub fn set_transactions(
            &mut self,
            field: Vec<super::super::v2::CheckpointedTransactionInfo>,
        ) {
            self.transactions = field;
        }
        ///Sets `transactions` with the provided value.
        pub fn with_transactions(
            mut self,
            field: Vec<super::super::v2::CheckpointedTransactionInfo>,
        ) -> Self {
            self.set_transactions(field);
            self
        }
    }
    impl super::CheckpointPart {
        pub const fn const_default() -> Self {
            Self {
                sequence_number: None,
                digest: None,
                summary: None,
                signature: None,
                contents: None,
                transactions: Vec::new(),
                objects: None,
                part_index: None,
                is_last: None,
                first_tx_index: None,
                total_transactions: None,
                first_tx_sequence_number: None,
                objects_continue: None,
                continuation_events: Vec::new(),
                events_continue: None,
            }
        }
        #[doc(hidden)]
        pub fn default_instance() -> &'static Self {
            static DEFAULT: super::CheckpointPart = super::CheckpointPart::const_default();
            &DEFAULT
        }
        ///If `sequence_number` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn sequence_number_opt_mut(&mut self) -> Option<&mut u64> {
            self.sequence_number.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `sequence_number`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn sequence_number_mut(&mut self) -> &mut u64 {
            self.sequence_number.get_or_insert_default()
        }
        ///If `sequence_number` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn sequence_number_opt(&self) -> Option<u64> {
            self.sequence_number.as_ref().map(|field| *field)
        }
        ///Sets `sequence_number` with the provided value.
        pub fn set_sequence_number(&mut self, field: u64) {
            self.sequence_number = Some(field);
        }
        ///Sets `sequence_number` with the provided value.
        pub fn with_sequence_number(mut self, field: u64) -> Self {
            self.set_sequence_number(field);
            self
        }
        ///If `digest` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn digest_opt_mut(&mut self) -> Option<&mut String> {
            self.digest.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `digest`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn digest_mut(&mut self) -> &mut String {
            self.digest.get_or_insert_default()
        }
        ///If `digest` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn digest_opt(&self) -> Option<&str> {
            self.digest.as_ref().map(|field| field as _)
        }
        ///Sets `digest` with the provided value.
        pub fn set_digest<T: Into<String>>(&mut self, field: T) {
            self.digest = Some(field.into().into());
        }
        ///Sets `digest` with the provided value.
        pub fn with_digest<T: Into<String>>(mut self, field: T) -> Self {
            self.set_digest(field.into());
            self
        }
        ///Returns the value of `summary`, or the default value if `summary` is unset.
        pub fn summary(&self) -> &super::super::v2::CheckpointSummary {
            self.summary
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| {
                    super::super::v2::CheckpointSummary::default_instance() as _
                })
        }
        ///If `summary` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn summary_opt_mut(
            &mut self,
        ) -> Option<&mut super::super::v2::CheckpointSummary> {
            self.summary.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `summary`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn summary_mut(&mut self) -> &mut super::super::v2::CheckpointSummary {
            self.summary.get_or_insert_default()
        }
        ///If `summary` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn summary_opt(&self) -> Option<&super::super::v2::CheckpointSummary> {
            self.summary.as_ref().map(|field| field as _)
        }
        ///Sets `summary` with the provided value.
        pub fn set_summary<T: Into<super::super::v2::CheckpointSummary>>(
            &mut self,
            field: T,
        ) {
            self.summary = Some(field.into().into());
        }
        ///Sets `summary` with the provided value.
        pub fn with_summary<T: Into<super::super::v2::CheckpointSummary>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_summary(field.into());
            self
        }
        ///Returns the value of `signature`, or the default value if `signature` is unset.
        pub fn signature(&self) -> &super::super::v2::ValidatorAggregatedSignature {
            self.signature
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| {
                    super::super::v2::ValidatorAggregatedSignature::default_instance()
                        as _
                })
        }
        ///If `signature` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn signature_opt_mut(
            &mut self,
        ) -> Option<&mut super::super::v2::ValidatorAggregatedSignature> {
            self.signature.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `signature`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn signature_mut(
            &mut self,
        ) -> &mut super::super::v2::ValidatorAggregatedSignature {
            self.signature.get_or_insert_default()
        }
        ///If `signature` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn signature_opt(
            &self,
        ) -> Option<&super::super::v2::ValidatorAggregatedSignature> {
            self.signature.as_ref().map(|field| field as _)
        }
        ///Sets `signature` with the provided value.
        pub fn set_signature<T: Into<super::super::v2::ValidatorAggregatedSignature>>(
            &mut self,
            field: T,
        ) {
            self.signature = Some(field.into().into());
        }
        ///Sets `signature` with the provided value.
        pub fn with_signature<T: Into<super::super::v2::ValidatorAggregatedSignature>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_signature(field.into());
            self
        }
        ///Returns the value of `contents`, or the default value if `contents` is unset.
        pub fn contents(&self) -> &super::CheckpointContentsPart {
            self.contents
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| {
                    super::CheckpointContentsPart::default_instance() as _
                })
        }
        ///If `contents` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn contents_opt_mut(
            &mut self,
        ) -> Option<&mut super::CheckpointContentsPart> {
            self.contents.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `contents`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn contents_mut(&mut self) -> &mut super::CheckpointContentsPart {
            self.contents.get_or_insert_default()
        }
        ///If `contents` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn contents_opt(&self) -> Option<&super::CheckpointContentsPart> {
            self.contents.as_ref().map(|field| field as _)
        }
        ///Sets `contents` with the provided value.
        pub fn set_contents<T: Into<super::CheckpointContentsPart>>(
            &mut self,
            field: T,
        ) {
            self.contents = Some(field.into().into());
        }
        ///Sets `contents` with the provided value.
        pub fn with_contents<T: Into<super::CheckpointContentsPart>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_contents(field.into());
            self
        }
        ///Returns the value of `transactions`, or the default value if `transactions` is unset.
        pub fn transactions(&self) -> &[super::super::v2::ExecutedTransaction] {
            &self.transactions
        }
        ///Returns a mutable reference to `transactions`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn transactions_mut(
            &mut self,
        ) -> &mut Vec<super::super::v2::ExecutedTransaction> {
            &mut self.transactions
        }
        ///Sets `transactions` with the provided value.
        pub fn set_transactions(
            &mut self,
            field: Vec<super::super::v2::ExecutedTransaction>,
        ) {
            self.transactions = field;
        }
        ///Sets `transactions` with the provided value.
        pub fn with_transactions(
            mut self,
            field: Vec<super::super::v2::ExecutedTransaction>,
        ) -> Self {
            self.set_transactions(field);
            self
        }
        ///Returns the value of `objects`, or the default value if `objects` is unset.
        pub fn objects(&self) -> &super::super::v2::ObjectSet {
            self.objects
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| super::super::v2::ObjectSet::default_instance() as _)
        }
        ///If `objects` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn objects_opt_mut(&mut self) -> Option<&mut super::super::v2::ObjectSet> {
            self.objects.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `objects`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn objects_mut(&mut self) -> &mut super::super::v2::ObjectSet {
            self.objects.get_or_insert_default()
        }
        ///If `objects` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn objects_opt(&self) -> Option<&super::super::v2::ObjectSet> {
            self.objects.as_ref().map(|field| field as _)
        }
        ///Sets `objects` with the provided value.
        pub fn set_objects<T: Into<super::super::v2::ObjectSet>>(&mut self, field: T) {
            self.objects = Some(field.into().into());
        }
        ///Sets `objects` with the provided value.
        pub fn with_objects<T: Into<super::super::v2::ObjectSet>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_objects(field.into());
            self
        }
        ///If `part_index` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn part_index_opt_mut(&mut self) -> Option<&mut u32> {
            self.part_index.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `part_index`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn part_index_mut(&mut self) -> &mut u32 {
            self.part_index.get_or_insert_default()
        }
        ///If `part_index` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn part_index_opt(&self) -> Option<u32> {
            self.part_index.as_ref().map(|field| *field)
        }
        ///Sets `part_index` with the provided value.
        pub fn set_part_index(&mut self, field: u32) {
            self.part_index = Some(field);
        }
        ///Sets `part_index` with the provided value.
        pub fn with_part_index(mut self, field: u32) -> Self {
            self.set_part_index(field);
            self
        }
        ///If `is_last` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn is_last_opt_mut(&mut self) -> Option<&mut bool> {
            self.is_last.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `is_last`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn is_last_mut(&mut self) -> &mut bool {
            self.is_last.get_or_insert_default()
        }
        ///If `is_last` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn is_last_opt(&self) -> Option<bool> {
            self.is_last.as_ref().map(|field| *field)
        }
        ///Sets `is_last` with the provided value.
        pub fn set_is_last(&mut self, field: bool) {
            self.is_last = Some(field);
        }
        ///Sets `is_last` with the provided value.
        pub fn with_is_last(mut self, field: bool) -> Self {
            self.set_is_last(field);
            self
        }
        ///If `first_tx_index` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn first_tx_index_opt_mut(&mut self) -> Option<&mut u64> {
            self.first_tx_index.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `first_tx_index`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn first_tx_index_mut(&mut self) -> &mut u64 {
            self.first_tx_index.get_or_insert_default()
        }
        ///If `first_tx_index` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn first_tx_index_opt(&self) -> Option<u64> {
            self.first_tx_index.as_ref().map(|field| *field)
        }
        ///Sets `first_tx_index` with the provided value.
        pub fn set_first_tx_index(&mut self, field: u64) {
            self.first_tx_index = Some(field);
        }
        ///Sets `first_tx_index` with the provided value.
        pub fn with_first_tx_index(mut self, field: u64) -> Self {
            self.set_first_tx_index(field);
            self
        }
        ///If `total_transactions` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn total_transactions_opt_mut(&mut self) -> Option<&mut u64> {
            self.total_transactions.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `total_transactions`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn total_transactions_mut(&mut self) -> &mut u64 {
            self.total_transactions.get_or_insert_default()
        }
        ///If `total_transactions` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn total_transactions_opt(&self) -> Option<u64> {
            self.total_transactions.as_ref().map(|field| *field)
        }
        ///Sets `total_transactions` with the provided value.
        pub fn set_total_transactions(&mut self, field: u64) {
            self.total_transactions = Some(field);
        }
        ///Sets `total_transactions` with the provided value.
        pub fn with_total_transactions(mut self, field: u64) -> Self {
            self.set_total_transactions(field);
            self
        }
        ///If `first_tx_sequence_number` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn first_tx_sequence_number_opt_mut(&mut self) -> Option<&mut u64> {
            self.first_tx_sequence_number.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `first_tx_sequence_number`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn first_tx_sequence_number_mut(&mut self) -> &mut u64 {
            self.first_tx_sequence_number.get_or_insert_default()
        }
        ///If `first_tx_sequence_number` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn first_tx_sequence_number_opt(&self) -> Option<u64> {
            self.first_tx_sequence_number.as_ref().map(|field| *field)
        }
        ///Sets `first_tx_sequence_number` with the provided value.
        pub fn set_first_tx_sequence_number(&mut self, field: u64) {
            self.first_tx_sequence_number = Some(field);
        }
        ///Sets `first_tx_sequence_number` with the provided value.
        pub fn with_first_tx_sequence_number(mut self, field: u64) -> Self {
            self.set_first_tx_sequence_number(field);
            self
        }
        ///If `objects_continue` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn objects_continue_opt_mut(&mut self) -> Option<&mut bool> {
            self.objects_continue.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `objects_continue`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn objects_continue_mut(&mut self) -> &mut bool {
            self.objects_continue.get_or_insert_default()
        }
        ///If `objects_continue` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn objects_continue_opt(&self) -> Option<bool> {
            self.objects_continue.as_ref().map(|field| *field)
        }
        ///Sets `objects_continue` with the provided value.
        pub fn set_objects_continue(&mut self, field: bool) {
            self.objects_continue = Some(field);
        }
        ///Sets `objects_continue` with the provided value.
        pub fn with_objects_continue(mut self, field: bool) -> Self {
            self.set_objects_continue(field);
            self
        }
        ///Returns the value of `continuation_events`, or the default value if `continuation_events` is unset.
        pub fn continuation_events(&self) -> &[super::super::v2::Event] {
            &self.continuation_events
        }
        ///Returns a mutable reference to `continuation_events`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn continuation_events_mut(&mut self) -> &mut Vec<super::super::v2::Event> {
            &mut self.continuation_events
        }
        ///Sets `continuation_events` with the provided value.
        pub fn set_continuation_events(&mut self, field: Vec<super::super::v2::Event>) {
            self.continuation_events = field;
        }
        ///Sets `continuation_events` with the provided value.
        pub fn with_continuation_events(
            mut self,
            field: Vec<super::super::v2::Event>,
        ) -> Self {
            self.set_continuation_events(field);
            self
        }
        ///If `events_continue` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn events_continue_opt_mut(&mut self) -> Option<&mut bool> {
            self.events_continue.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `events_continue`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn events_continue_mut(&mut self) -> &mut bool {
            self.events_continue.get_or_insert_default()
        }
        ///If `events_continue` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn events_continue_opt(&self) -> Option<bool> {
            self.events_continue.as_ref().map(|field| *field)
        }
        ///Sets `events_continue` with the provided value.
        pub fn set_events_continue(&mut self, field: bool) {
            self.events_continue = Some(field);
        }
        ///Sets `events_continue` with the provided value.
        pub fn with_events_continue(mut self, field: bool) -> Self {
            self.set_events_continue(field);
            self
        }
    }
    impl super::GetCheckpointPartsRequest {
        pub const fn const_default() -> Self {
            Self {
                read_mask: None,
                resume_token: None,
                checkpoint_id: None,
            }
        }
        #[doc(hidden)]
        pub fn default_instance() -> &'static Self {
            static DEFAULT: super::GetCheckpointPartsRequest = super::GetCheckpointPartsRequest::const_default();
            &DEFAULT
        }
        ///If `read_mask` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn read_mask_opt_mut(&mut self) -> Option<&mut ::prost_types::FieldMask> {
            self.read_mask.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `read_mask`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn read_mask_mut(&mut self) -> &mut ::prost_types::FieldMask {
            self.read_mask.get_or_insert_default()
        }
        ///If `read_mask` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn read_mask_opt(&self) -> Option<&::prost_types::FieldMask> {
            self.read_mask.as_ref().map(|field| field as _)
        }
        ///Sets `read_mask` with the provided value.
        pub fn set_read_mask<T: Into<::prost_types::FieldMask>>(&mut self, field: T) {
            self.read_mask = Some(field.into().into());
        }
        ///Sets `read_mask` with the provided value.
        pub fn with_read_mask<T: Into<::prost_types::FieldMask>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_read_mask(field.into());
            self
        }
        ///If `resume_token` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn resume_token_opt(&self) -> Option<&[u8]> {
            self.resume_token.as_ref().map(|field| field as _)
        }
        ///Sets `resume_token` with the provided value.
        pub fn set_resume_token<T: Into<::prost::bytes::Bytes>>(&mut self, field: T) {
            self.resume_token = Some(field.into().into());
        }
        ///Sets `resume_token` with the provided value.
        pub fn with_resume_token<T: Into<::prost::bytes::Bytes>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_resume_token(field.into());
            self
        }
        ///Returns the value of `sequence_number`, or the default value if `sequence_number` is unset.
        pub fn sequence_number(&self) -> u64 {
            if let Some(
                super::get_checkpoint_parts_request::CheckpointId::SequenceNumber(field),
            ) = &self.checkpoint_id
            {
                *field
            } else {
                0u64
            }
        }
        ///If `sequence_number` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn sequence_number_opt(&self) -> Option<u64> {
            if let Some(
                super::get_checkpoint_parts_request::CheckpointId::SequenceNumber(field),
            ) = &self.checkpoint_id
            {
                Some(*field)
            } else {
                None
            }
        }
        ///If `sequence_number` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn sequence_number_opt_mut(&mut self) -> Option<&mut u64> {
            if let Some(
                super::get_checkpoint_parts_request::CheckpointId::SequenceNumber(field),
            ) = &mut self.checkpoint_id
            {
                Some(field as _)
            } else {
                None
            }
        }
        ///Returns a mutable reference to `sequence_number`.
        ///If the field is unset, it is first initialized with the default value.
        ///If any other oneof field in the same oneof is set, it will be cleared.
        pub fn sequence_number_mut(&mut self) -> &mut u64 {
            if self.sequence_number_opt_mut().is_none() {
                self.checkpoint_id = Some(
                    super::get_checkpoint_parts_request::CheckpointId::SequenceNumber(
                        u64::default(),
                    ),
                );
            }
            self.sequence_number_opt_mut().unwrap()
        }
        ///Sets `sequence_number` with the provided value.
        ///If any other oneof field in the same oneof is set, it will be cleared.
        pub fn set_sequence_number(&mut self, field: u64) {
            self.checkpoint_id = Some(
                super::get_checkpoint_parts_request::CheckpointId::SequenceNumber(field),
            );
        }
        ///Sets `sequence_number` with the provided value.
        ///If any other oneof field in the same oneof is set, it will be cleared.
        pub fn with_sequence_number(mut self, field: u64) -> Self {
            self.set_sequence_number(field);
            self
        }
        ///Returns the value of `digest`, or the default value if `digest` is unset.
        pub fn digest(&self) -> &str {
            if let Some(
                super::get_checkpoint_parts_request::CheckpointId::Digest(field),
            ) = &self.checkpoint_id
            {
                field as _
            } else {
                ""
            }
        }
        ///If `digest` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn digest_opt(&self) -> Option<&str> {
            if let Some(
                super::get_checkpoint_parts_request::CheckpointId::Digest(field),
            ) = &self.checkpoint_id
            {
                Some(field as _)
            } else {
                None
            }
        }
        ///If `digest` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn digest_opt_mut(&mut self) -> Option<&mut String> {
            if let Some(
                super::get_checkpoint_parts_request::CheckpointId::Digest(field),
            ) = &mut self.checkpoint_id
            {
                Some(field as _)
            } else {
                None
            }
        }
        ///Returns a mutable reference to `digest`.
        ///If the field is unset, it is first initialized with the default value.
        ///If any other oneof field in the same oneof is set, it will be cleared.
        pub fn digest_mut(&mut self) -> &mut String {
            if self.digest_opt_mut().is_none() {
                self.checkpoint_id = Some(
                    super::get_checkpoint_parts_request::CheckpointId::Digest(
                        String::default(),
                    ),
                );
            }
            self.digest_opt_mut().unwrap()
        }
        ///Sets `digest` with the provided value.
        ///If any other oneof field in the same oneof is set, it will be cleared.
        pub fn set_digest<T: Into<String>>(&mut self, field: T) {
            self.checkpoint_id = Some(
                super::get_checkpoint_parts_request::CheckpointId::Digest(
                    field.into().into(),
                ),
            );
        }
        ///Sets `digest` with the provided value.
        ///If any other oneof field in the same oneof is set, it will be cleared.
        pub fn with_digest<T: Into<String>>(mut self, field: T) -> Self {
            self.set_digest(field.into());
            self
        }
    }
    impl super::GetCheckpointPartsResponse {
        pub const fn const_default() -> Self {
            Self {
                part: None,
                resume_token: None,
            }
        }
        #[doc(hidden)]
        pub fn default_instance() -> &'static Self {
            static DEFAULT: super::GetCheckpointPartsResponse = super::GetCheckpointPartsResponse::const_default();
            &DEFAULT
        }
        ///Returns the value of `part`, or the default value if `part` is unset.
        pub fn part(&self) -> &super::CheckpointPart {
            self.part
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| super::CheckpointPart::default_instance() as _)
        }
        ///If `part` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn part_opt_mut(&mut self) -> Option<&mut super::CheckpointPart> {
            self.part.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `part`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn part_mut(&mut self) -> &mut super::CheckpointPart {
            self.part.get_or_insert_default()
        }
        ///If `part` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn part_opt(&self) -> Option<&super::CheckpointPart> {
            self.part.as_ref().map(|field| field as _)
        }
        ///Sets `part` with the provided value.
        pub fn set_part<T: Into<super::CheckpointPart>>(&mut self, field: T) {
            self.part = Some(field.into().into());
        }
        ///Sets `part` with the provided value.
        pub fn with_part<T: Into<super::CheckpointPart>>(mut self, field: T) -> Self {
            self.set_part(field.into());
            self
        }
        ///If `resume_token` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn resume_token_opt(&self) -> Option<&[u8]> {
            self.resume_token.as_ref().map(|field| field as _)
        }
        ///Sets `resume_token` with the provided value.
        pub fn set_resume_token<T: Into<::prost::bytes::Bytes>>(&mut self, field: T) {
            self.resume_token = Some(field.into().into());
        }
        ///Sets `resume_token` with the provided value.
        pub fn with_resume_token<T: Into<::prost::bytes::Bytes>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_resume_token(field.into());
            self
        }
    }
    impl super::ListCheckpointPartsRequest {
        pub const fn const_default() -> Self {
            Self {
                read_mask: None,
                start_checkpoint: None,
                end_checkpoint: None,
                filter: None,
                options: None,
                resume_token: None,
            }
        }
        #[doc(hidden)]
        pub fn default_instance() -> &'static Self {
            static DEFAULT: super::ListCheckpointPartsRequest = super::ListCheckpointPartsRequest::const_default();
            &DEFAULT
        }
        ///If `read_mask` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn read_mask_opt_mut(&mut self) -> Option<&mut ::prost_types::FieldMask> {
            self.read_mask.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `read_mask`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn read_mask_mut(&mut self) -> &mut ::prost_types::FieldMask {
            self.read_mask.get_or_insert_default()
        }
        ///If `read_mask` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn read_mask_opt(&self) -> Option<&::prost_types::FieldMask> {
            self.read_mask.as_ref().map(|field| field as _)
        }
        ///Sets `read_mask` with the provided value.
        pub fn set_read_mask<T: Into<::prost_types::FieldMask>>(&mut self, field: T) {
            self.read_mask = Some(field.into().into());
        }
        ///Sets `read_mask` with the provided value.
        pub fn with_read_mask<T: Into<::prost_types::FieldMask>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_read_mask(field.into());
            self
        }
        ///If `start_checkpoint` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn start_checkpoint_opt_mut(&mut self) -> Option<&mut u64> {
            self.start_checkpoint.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `start_checkpoint`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn start_checkpoint_mut(&mut self) -> &mut u64 {
            self.start_checkpoint.get_or_insert_default()
        }
        ///If `start_checkpoint` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn start_checkpoint_opt(&self) -> Option<u64> {
            self.start_checkpoint.as_ref().map(|field| *field)
        }
        ///Sets `start_checkpoint` with the provided value.
        pub fn set_start_checkpoint(&mut self, field: u64) {
            self.start_checkpoint = Some(field);
        }
        ///Sets `start_checkpoint` with the provided value.
        pub fn with_start_checkpoint(mut self, field: u64) -> Self {
            self.set_start_checkpoint(field);
            self
        }
        ///If `end_checkpoint` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn end_checkpoint_opt_mut(&mut self) -> Option<&mut u64> {
            self.end_checkpoint.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `end_checkpoint`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn end_checkpoint_mut(&mut self) -> &mut u64 {
            self.end_checkpoint.get_or_insert_default()
        }
        ///If `end_checkpoint` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn end_checkpoint_opt(&self) -> Option<u64> {
            self.end_checkpoint.as_ref().map(|field| *field)
        }
        ///Sets `end_checkpoint` with the provided value.
        pub fn set_end_checkpoint(&mut self, field: u64) {
            self.end_checkpoint = Some(field);
        }
        ///Sets `end_checkpoint` with the provided value.
        pub fn with_end_checkpoint(mut self, field: u64) -> Self {
            self.set_end_checkpoint(field);
            self
        }
        ///Returns the value of `filter`, or the default value if `filter` is unset.
        pub fn filter(&self) -> &super::super::v2::TransactionFilter {
            self.filter
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| {
                    super::super::v2::TransactionFilter::default_instance() as _
                })
        }
        ///If `filter` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn filter_opt_mut(
            &mut self,
        ) -> Option<&mut super::super::v2::TransactionFilter> {
            self.filter.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `filter`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn filter_mut(&mut self) -> &mut super::super::v2::TransactionFilter {
            self.filter.get_or_insert_default()
        }
        ///If `filter` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn filter_opt(&self) -> Option<&super::super::v2::TransactionFilter> {
            self.filter.as_ref().map(|field| field as _)
        }
        ///Sets `filter` with the provided value.
        pub fn set_filter<T: Into<super::super::v2::TransactionFilter>>(
            &mut self,
            field: T,
        ) {
            self.filter = Some(field.into().into());
        }
        ///Sets `filter` with the provided value.
        pub fn with_filter<T: Into<super::super::v2::TransactionFilter>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_filter(field.into());
            self
        }
        ///Returns the value of `options`, or the default value if `options` is unset.
        pub fn options(&self) -> &super::super::v2::QueryOptions {
            self.options
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| {
                    super::super::v2::QueryOptions::default_instance() as _
                })
        }
        ///If `options` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn options_opt_mut(
            &mut self,
        ) -> Option<&mut super::super::v2::QueryOptions> {
            self.options.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `options`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn options_mut(&mut self) -> &mut super::super::v2::QueryOptions {
            self.options.get_or_insert_default()
        }
        ///If `options` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn options_opt(&self) -> Option<&super::super::v2::QueryOptions> {
            self.options.as_ref().map(|field| field as _)
        }
        ///Sets `options` with the provided value.
        pub fn set_options<T: Into<super::super::v2::QueryOptions>>(
            &mut self,
            field: T,
        ) {
            self.options = Some(field.into().into());
        }
        ///Sets `options` with the provided value.
        pub fn with_options<T: Into<super::super::v2::QueryOptions>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_options(field.into());
            self
        }
        ///If `resume_token` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn resume_token_opt(&self) -> Option<&[u8]> {
            self.resume_token.as_ref().map(|field| field as _)
        }
        ///Sets `resume_token` with the provided value.
        pub fn set_resume_token<T: Into<::prost::bytes::Bytes>>(&mut self, field: T) {
            self.resume_token = Some(field.into().into());
        }
        ///Sets `resume_token` with the provided value.
        pub fn with_resume_token<T: Into<::prost::bytes::Bytes>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_resume_token(field.into());
            self
        }
    }
    impl super::ListCheckpointPartsResponse {
        pub const fn const_default() -> Self {
            Self {
                part: None,
                watermark: None,
                resume_token: None,
                end: None,
            }
        }
        #[doc(hidden)]
        pub fn default_instance() -> &'static Self {
            static DEFAULT: super::ListCheckpointPartsResponse = super::ListCheckpointPartsResponse::const_default();
            &DEFAULT
        }
        ///Returns the value of `part`, or the default value if `part` is unset.
        pub fn part(&self) -> &super::CheckpointPart {
            self.part
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| super::CheckpointPart::default_instance() as _)
        }
        ///If `part` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn part_opt_mut(&mut self) -> Option<&mut super::CheckpointPart> {
            self.part.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `part`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn part_mut(&mut self) -> &mut super::CheckpointPart {
            self.part.get_or_insert_default()
        }
        ///If `part` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn part_opt(&self) -> Option<&super::CheckpointPart> {
            self.part.as_ref().map(|field| field as _)
        }
        ///Sets `part` with the provided value.
        pub fn set_part<T: Into<super::CheckpointPart>>(&mut self, field: T) {
            self.part = Some(field.into().into());
        }
        ///Sets `part` with the provided value.
        pub fn with_part<T: Into<super::CheckpointPart>>(mut self, field: T) -> Self {
            self.set_part(field.into());
            self
        }
        ///Returns the value of `watermark`, or the default value if `watermark` is unset.
        pub fn watermark(&self) -> &super::super::v2::Watermark {
            self.watermark
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| super::super::v2::Watermark::default_instance() as _)
        }
        ///If `watermark` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn watermark_opt_mut(&mut self) -> Option<&mut super::super::v2::Watermark> {
            self.watermark.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `watermark`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn watermark_mut(&mut self) -> &mut super::super::v2::Watermark {
            self.watermark.get_or_insert_default()
        }
        ///If `watermark` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn watermark_opt(&self) -> Option<&super::super::v2::Watermark> {
            self.watermark.as_ref().map(|field| field as _)
        }
        ///Sets `watermark` with the provided value.
        pub fn set_watermark<T: Into<super::super::v2::Watermark>>(&mut self, field: T) {
            self.watermark = Some(field.into().into());
        }
        ///Sets `watermark` with the provided value.
        pub fn with_watermark<T: Into<super::super::v2::Watermark>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_watermark(field.into());
            self
        }
        ///If `resume_token` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn resume_token_opt(&self) -> Option<&[u8]> {
            self.resume_token.as_ref().map(|field| field as _)
        }
        ///Sets `resume_token` with the provided value.
        pub fn set_resume_token<T: Into<::prost::bytes::Bytes>>(&mut self, field: T) {
            self.resume_token = Some(field.into().into());
        }
        ///Sets `resume_token` with the provided value.
        pub fn with_resume_token<T: Into<::prost::bytes::Bytes>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_resume_token(field.into());
            self
        }
        ///Returns the value of `end`, or the default value if `end` is unset.
        pub fn end(&self) -> &super::super::v2::QueryEnd {
            self.end
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| super::super::v2::QueryEnd::default_instance() as _)
        }
        ///If `end` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn end_opt_mut(&mut self) -> Option<&mut super::super::v2::QueryEnd> {
            self.end.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `end`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn end_mut(&mut self) -> &mut super::super::v2::QueryEnd {
            self.end.get_or_insert_default()
        }
        ///If `end` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn end_opt(&self) -> Option<&super::super::v2::QueryEnd> {
            self.end.as_ref().map(|field| field as _)
        }
        ///Sets `end` with the provided value.
        pub fn set_end<T: Into<super::super::v2::QueryEnd>>(&mut self, field: T) {
            self.end = Some(field.into().into());
        }
        ///Sets `end` with the provided value.
        pub fn with_end<T: Into<super::super::v2::QueryEnd>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_end(field.into());
            self
        }
    }
    impl super::SubscribeCheckpointPartsRequest {
        pub const fn const_default() -> Self {
            Self {
                read_mask: None,
                filter: None,
            }
        }
        #[doc(hidden)]
        pub fn default_instance() -> &'static Self {
            static DEFAULT: super::SubscribeCheckpointPartsRequest = super::SubscribeCheckpointPartsRequest::const_default();
            &DEFAULT
        }
        ///If `read_mask` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn read_mask_opt_mut(&mut self) -> Option<&mut ::prost_types::FieldMask> {
            self.read_mask.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `read_mask`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn read_mask_mut(&mut self) -> &mut ::prost_types::FieldMask {
            self.read_mask.get_or_insert_default()
        }
        ///If `read_mask` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn read_mask_opt(&self) -> Option<&::prost_types::FieldMask> {
            self.read_mask.as_ref().map(|field| field as _)
        }
        ///Sets `read_mask` with the provided value.
        pub fn set_read_mask<T: Into<::prost_types::FieldMask>>(&mut self, field: T) {
            self.read_mask = Some(field.into().into());
        }
        ///Sets `read_mask` with the provided value.
        pub fn with_read_mask<T: Into<::prost_types::FieldMask>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_read_mask(field.into());
            self
        }
        ///Returns the value of `filter`, or the default value if `filter` is unset.
        pub fn filter(&self) -> &super::super::v2::TransactionFilter {
            self.filter
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| {
                    super::super::v2::TransactionFilter::default_instance() as _
                })
        }
        ///If `filter` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn filter_opt_mut(
            &mut self,
        ) -> Option<&mut super::super::v2::TransactionFilter> {
            self.filter.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `filter`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn filter_mut(&mut self) -> &mut super::super::v2::TransactionFilter {
            self.filter.get_or_insert_default()
        }
        ///If `filter` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn filter_opt(&self) -> Option<&super::super::v2::TransactionFilter> {
            self.filter.as_ref().map(|field| field as _)
        }
        ///Sets `filter` with the provided value.
        pub fn set_filter<T: Into<super::super::v2::TransactionFilter>>(
            &mut self,
            field: T,
        ) {
            self.filter = Some(field.into().into());
        }
        ///Sets `filter` with the provided value.
        pub fn with_filter<T: Into<super::super::v2::TransactionFilter>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_filter(field.into());
            self
        }
    }
    impl super::SubscribeCheckpointPartsResponse {
        pub const fn const_default() -> Self {
            Self {
                part: None,
                watermark: None,
                resume_token: None,
            }
        }
        #[doc(hidden)]
        pub fn default_instance() -> &'static Self {
            static DEFAULT: super::SubscribeCheckpointPartsResponse = super::SubscribeCheckpointPartsResponse::const_default();
            &DEFAULT
        }
        ///Returns the value of `part`, or the default value if `part` is unset.
        pub fn part(&self) -> &super::CheckpointPart {
            self.part
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| super::CheckpointPart::default_instance() as _)
        }
        ///If `part` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn part_opt_mut(&mut self) -> Option<&mut super::CheckpointPart> {
            self.part.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `part`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn part_mut(&mut self) -> &mut super::CheckpointPart {
            self.part.get_or_insert_default()
        }
        ///If `part` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn part_opt(&self) -> Option<&super::CheckpointPart> {
            self.part.as_ref().map(|field| field as _)
        }
        ///Sets `part` with the provided value.
        pub fn set_part<T: Into<super::CheckpointPart>>(&mut self, field: T) {
            self.part = Some(field.into().into());
        }
        ///Sets `part` with the provided value.
        pub fn with_part<T: Into<super::CheckpointPart>>(mut self, field: T) -> Self {
            self.set_part(field.into());
            self
        }
        ///Returns the value of `watermark`, or the default value if `watermark` is unset.
        pub fn watermark(&self) -> &super::super::v2::Watermark {
            self.watermark
                .as_ref()
                .map(|field| field as _)
                .unwrap_or_else(|| super::super::v2::Watermark::default_instance() as _)
        }
        ///If `watermark` is set, returns [`Some`] with a mutable reference to the value; otherwise returns [`None`].
        pub fn watermark_opt_mut(&mut self) -> Option<&mut super::super::v2::Watermark> {
            self.watermark.as_mut().map(|field| field as _)
        }
        ///Returns a mutable reference to `watermark`.
        ///If the field is unset, it is first initialized with the default value.
        pub fn watermark_mut(&mut self) -> &mut super::super::v2::Watermark {
            self.watermark.get_or_insert_default()
        }
        ///If `watermark` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn watermark_opt(&self) -> Option<&super::super::v2::Watermark> {
            self.watermark.as_ref().map(|field| field as _)
        }
        ///Sets `watermark` with the provided value.
        pub fn set_watermark<T: Into<super::super::v2::Watermark>>(&mut self, field: T) {
            self.watermark = Some(field.into().into());
        }
        ///Sets `watermark` with the provided value.
        pub fn with_watermark<T: Into<super::super::v2::Watermark>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_watermark(field.into());
            self
        }
        ///If `resume_token` is set, returns [`Some`] with the value; otherwise returns [`None`].
        pub fn resume_token_opt(&self) -> Option<&[u8]> {
            self.resume_token.as_ref().map(|field| field as _)
        }
        ///Sets `resume_token` with the provided value.
        pub fn set_resume_token<T: Into<::prost::bytes::Bytes>>(&mut self, field: T) {
            self.resume_token = Some(field.into().into());
        }
        ///Sets `resume_token` with the provided value.
        pub fn with_resume_token<T: Into<::prost::bytes::Bytes>>(
            mut self,
            field: T,
        ) -> Self {
            self.set_resume_token(field.into());
            self
        }
    }
}
