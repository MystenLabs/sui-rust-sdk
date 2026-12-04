#![allow(clippy::uninlined_format_args)]

use super::v2::_field_impls::CheckpointSummaryFieldPathBuilder;
use super::v2::_field_impls::CheckpointedTransactionInfoFieldPathBuilder;
use super::v2::_field_impls::EventFieldPathBuilder;
use super::v2::_field_impls::ExecutedTransactionFieldPathBuilder;
use super::v2::_field_impls::ObjectSetFieldPathBuilder;
use super::v2::_field_impls::QueryEndFieldPathBuilder;
use super::v2::_field_impls::QueryOptionsFieldPathBuilder;
use super::v2::_field_impls::TransactionFilterFieldPathBuilder;
use super::v2::_field_impls::ValidatorAggregatedSignatureFieldPathBuilder;
use super::v2::_field_impls::WatermarkFieldPathBuilder;
use super::v2::CheckpointSummary;
use super::v2::CheckpointedTransactionInfo;
use super::v2::Event;
use super::v2::ExecutedTransaction;
use super::v2::ObjectSet;
use super::v2::QueryEnd;
use super::v2::QueryOptions;
use super::v2::TransactionFilter;
use super::v2::ValidatorAggregatedSignature;
use super::v2::Watermark;

// Include the generated proto definitions
include!("../../../generated/sui.rpc.v2beta.rs");

// Include generated field info impls
include!("../../../generated/sui.rpc.v2beta.field_info.rs");

// Include generated serde impls
include!("../../../generated/sui.rpc.v2beta.serde.rs");
include!("../../../generated/sui.rpc.v2beta.accessors.rs");

pub use descriptor::FILE_DESCRIPTOR_SET;
mod descriptor {
    /// Byte encoded FILE_DESCRIPTOR_SET.
    pub const FILE_DESCRIPTOR_SET: &[u8] =
        include_bytes!("../../../generated/sui.rpc.v2beta.fds.bin");

    #[cfg(test)]
    mod tests {
        use super::FILE_DESCRIPTOR_SET;
        use prost::Message as _;

        #[test]
        fn file_descriptor_set_is_valid() {
            prost_types::FileDescriptorSet::decode(FILE_DESCRIPTOR_SET).unwrap();
        }
    }
}
