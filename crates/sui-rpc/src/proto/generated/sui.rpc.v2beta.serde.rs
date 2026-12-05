impl serde::Serialize for CheckpointContentsPart {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0usize;
        if self.digest.is_some() {
            len += 1;
        }
        if self.version.is_some() {
            len += 1;
        }
        if !self.transactions.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer
            .serialize_struct("sui.rpc.v2beta.CheckpointContentsPart", len)?;
        if let Some(v) = self.digest.as_ref() {
            struct_ser.serialize_field("digest", v)?;
        }
        if let Some(v) = self.version.as_ref() {
            struct_ser.serialize_field("version", v)?;
        }
        if !self.transactions.is_empty() {
            struct_ser.serialize_field("transactions", &self.transactions)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CheckpointContentsPart {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &["digest", "version", "transactions"];
        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Digest,
            Version,
            Transactions,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(
                deserializer: D,
            ) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;
                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", FIELDS)
                    }
                    #[allow(unused_variables)]
                    fn visit_str<E>(
                        self,
                        value: &str,
                    ) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "digest" => Ok(GeneratedField::Digest),
                            "version" => Ok(GeneratedField::Version),
                            "transactions" => Ok(GeneratedField::Transactions),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        #[allow(clippy::useless_conversion)]
        #[allow(clippy::unit_arg)]
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CheckpointContentsPart;
            fn expecting(
                &self,
                formatter: &mut std::fmt::Formatter<'_>,
            ) -> std::fmt::Result {
                formatter.write_str("struct sui.rpc.v2beta.CheckpointContentsPart")
            }
            fn visit_map<V>(
                self,
                mut map_: V,
            ) -> std::result::Result<CheckpointContentsPart, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut digest__ = None;
                let mut version__ = None;
                let mut transactions__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = map_.next_value()?;
                        }
                        GeneratedField::Version => {
                            if version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("version"));
                            }
                            version__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::Transactions => {
                            if transactions__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("transactions"),
                                );
                            }
                            transactions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CheckpointContentsPart {
                    digest: digest__,
                    version: version__,
                    transactions: transactions__.unwrap_or_default(),
                })
            }
        }
        deserializer
            .deserialize_struct(
                "sui.rpc.v2beta.CheckpointContentsPart",
                FIELDS,
                GeneratedVisitor,
            )
    }
}
impl serde::Serialize for CheckpointPart {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0usize;
        if self.sequence_number.is_some() {
            len += 1;
        }
        if self.digest.is_some() {
            len += 1;
        }
        if self.summary.is_some() {
            len += 1;
        }
        if self.signature.is_some() {
            len += 1;
        }
        if self.contents.is_some() {
            len += 1;
        }
        if !self.transactions.is_empty() {
            len += 1;
        }
        if self.objects.is_some() {
            len += 1;
        }
        if self.part_index.is_some() {
            len += 1;
        }
        if self.is_last.is_some() {
            len += 1;
        }
        if self.first_tx_index.is_some() {
            len += 1;
        }
        if self.total_transactions.is_some() {
            len += 1;
        }
        if self.first_tx_sequence_number.is_some() {
            len += 1;
        }
        if self.objects_continue.is_some() {
            len += 1;
        }
        if !self.continuation_events.is_empty() {
            len += 1;
        }
        if self.events_continue.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer
            .serialize_struct("sui.rpc.v2beta.CheckpointPart", len)?;
        if let Some(v) = self.sequence_number.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field("sequenceNumber", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.digest.as_ref() {
            struct_ser.serialize_field("digest", v)?;
        }
        if let Some(v) = self.summary.as_ref() {
            struct_ser.serialize_field("summary", v)?;
        }
        if let Some(v) = self.signature.as_ref() {
            struct_ser.serialize_field("signature", v)?;
        }
        if let Some(v) = self.contents.as_ref() {
            struct_ser.serialize_field("contents", v)?;
        }
        if !self.transactions.is_empty() {
            struct_ser.serialize_field("transactions", &self.transactions)?;
        }
        if let Some(v) = self.objects.as_ref() {
            struct_ser.serialize_field("objects", v)?;
        }
        if let Some(v) = self.part_index.as_ref() {
            struct_ser.serialize_field("partIndex", v)?;
        }
        if let Some(v) = self.is_last.as_ref() {
            struct_ser.serialize_field("isLast", v)?;
        }
        if let Some(v) = self.first_tx_index.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field("firstTxIndex", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.total_transactions.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field("totalTransactions", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.first_tx_sequence_number.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field(
                    "firstTxSequenceNumber",
                    ToString::to_string(&v).as_str(),
                )?;
        }
        if let Some(v) = self.objects_continue.as_ref() {
            struct_ser.serialize_field("objectsContinue", v)?;
        }
        if !self.continuation_events.is_empty() {
            struct_ser.serialize_field("continuationEvents", &self.continuation_events)?;
        }
        if let Some(v) = self.events_continue.as_ref() {
            struct_ser.serialize_field("eventsContinue", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CheckpointPart {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "sequence_number",
            "sequenceNumber",
            "digest",
            "summary",
            "signature",
            "contents",
            "transactions",
            "objects",
            "part_index",
            "partIndex",
            "is_last",
            "isLast",
            "first_tx_index",
            "firstTxIndex",
            "total_transactions",
            "totalTransactions",
            "first_tx_sequence_number",
            "firstTxSequenceNumber",
            "objects_continue",
            "objectsContinue",
            "continuation_events",
            "continuationEvents",
            "events_continue",
            "eventsContinue",
        ];
        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SequenceNumber,
            Digest,
            Summary,
            Signature,
            Contents,
            Transactions,
            Objects,
            PartIndex,
            IsLast,
            FirstTxIndex,
            TotalTransactions,
            FirstTxSequenceNumber,
            ObjectsContinue,
            ContinuationEvents,
            EventsContinue,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(
                deserializer: D,
            ) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;
                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", FIELDS)
                    }
                    #[allow(unused_variables)]
                    fn visit_str<E>(
                        self,
                        value: &str,
                    ) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "sequenceNumber" | "sequence_number" => {
                                Ok(GeneratedField::SequenceNumber)
                            }
                            "digest" => Ok(GeneratedField::Digest),
                            "summary" => Ok(GeneratedField::Summary),
                            "signature" => Ok(GeneratedField::Signature),
                            "contents" => Ok(GeneratedField::Contents),
                            "transactions" => Ok(GeneratedField::Transactions),
                            "objects" => Ok(GeneratedField::Objects),
                            "partIndex" | "part_index" => Ok(GeneratedField::PartIndex),
                            "isLast" | "is_last" => Ok(GeneratedField::IsLast),
                            "firstTxIndex" | "first_tx_index" => {
                                Ok(GeneratedField::FirstTxIndex)
                            }
                            "totalTransactions" | "total_transactions" => {
                                Ok(GeneratedField::TotalTransactions)
                            }
                            "firstTxSequenceNumber" | "first_tx_sequence_number" => {
                                Ok(GeneratedField::FirstTxSequenceNumber)
                            }
                            "objectsContinue" | "objects_continue" => {
                                Ok(GeneratedField::ObjectsContinue)
                            }
                            "continuationEvents" | "continuation_events" => {
                                Ok(GeneratedField::ContinuationEvents)
                            }
                            "eventsContinue" | "events_continue" => {
                                Ok(GeneratedField::EventsContinue)
                            }
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        #[allow(clippy::useless_conversion)]
        #[allow(clippy::unit_arg)]
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CheckpointPart;
            fn expecting(
                &self,
                formatter: &mut std::fmt::Formatter<'_>,
            ) -> std::fmt::Result {
                formatter.write_str("struct sui.rpc.v2beta.CheckpointPart")
            }
            fn visit_map<V>(
                self,
                mut map_: V,
            ) -> std::result::Result<CheckpointPart, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut sequence_number__ = None;
                let mut digest__ = None;
                let mut summary__ = None;
                let mut signature__ = None;
                let mut contents__ = None;
                let mut transactions__ = None;
                let mut objects__ = None;
                let mut part_index__ = None;
                let mut is_last__ = None;
                let mut first_tx_index__ = None;
                let mut total_transactions__ = None;
                let mut first_tx_sequence_number__ = None;
                let mut objects_continue__ = None;
                let mut continuation_events__ = None;
                let mut events_continue__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SequenceNumber => {
                            if sequence_number__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("sequenceNumber"),
                                );
                            }
                            sequence_number__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = map_.next_value()?;
                        }
                        GeneratedField::Summary => {
                            if summary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("summary"));
                            }
                            summary__ = map_.next_value()?;
                        }
                        GeneratedField::Signature => {
                            if signature__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signature"));
                            }
                            signature__ = map_.next_value()?;
                        }
                        GeneratedField::Contents => {
                            if contents__.is_some() {
                                return Err(serde::de::Error::duplicate_field("contents"));
                            }
                            contents__ = map_.next_value()?;
                        }
                        GeneratedField::Transactions => {
                            if transactions__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("transactions"),
                                );
                            }
                            transactions__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Objects => {
                            if objects__.is_some() {
                                return Err(serde::de::Error::duplicate_field("objects"));
                            }
                            objects__ = map_.next_value()?;
                        }
                        GeneratedField::PartIndex => {
                            if part_index__.is_some() {
                                return Err(serde::de::Error::duplicate_field("partIndex"));
                            }
                            part_index__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::IsLast => {
                            if is_last__.is_some() {
                                return Err(serde::de::Error::duplicate_field("isLast"));
                            }
                            is_last__ = map_.next_value()?;
                        }
                        GeneratedField::FirstTxIndex => {
                            if first_tx_index__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("firstTxIndex"),
                                );
                            }
                            first_tx_index__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::TotalTransactions => {
                            if total_transactions__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("totalTransactions"),
                                );
                            }
                            total_transactions__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::FirstTxSequenceNumber => {
                            if first_tx_sequence_number__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("firstTxSequenceNumber"),
                                );
                            }
                            first_tx_sequence_number__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::ObjectsContinue => {
                            if objects_continue__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("objectsContinue"),
                                );
                            }
                            objects_continue__ = map_.next_value()?;
                        }
                        GeneratedField::ContinuationEvents => {
                            if continuation_events__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("continuationEvents"),
                                );
                            }
                            continuation_events__ = Some(map_.next_value()?);
                        }
                        GeneratedField::EventsContinue => {
                            if events_continue__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("eventsContinue"),
                                );
                            }
                            events_continue__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(CheckpointPart {
                    sequence_number: sequence_number__,
                    digest: digest__,
                    summary: summary__,
                    signature: signature__,
                    contents: contents__,
                    transactions: transactions__.unwrap_or_default(),
                    objects: objects__,
                    part_index: part_index__,
                    is_last: is_last__,
                    first_tx_index: first_tx_index__,
                    total_transactions: total_transactions__,
                    first_tx_sequence_number: first_tx_sequence_number__,
                    objects_continue: objects_continue__,
                    continuation_events: continuation_events__.unwrap_or_default(),
                    events_continue: events_continue__,
                })
            }
        }
        deserializer
            .deserialize_struct(
                "sui.rpc.v2beta.CheckpointPart",
                FIELDS,
                GeneratedVisitor,
            )
    }
}
impl serde::Serialize for GetCheckpointPartsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0usize;
        if self.read_mask.is_some() {
            len += 1;
        }
        if self.resume_token.is_some() {
            len += 1;
        }
        if self.checkpoint_id.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer
            .serialize_struct("sui.rpc.v2beta.GetCheckpointPartsRequest", len)?;
        if let Some(v) = self.read_mask.as_ref() {
            struct_ser
                .serialize_field("readMask", &crate::_serde::FieldMaskSerializer(v))?;
        }
        if let Some(v) = self.resume_token.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field(
                    "resumeToken",
                    crate::_serde::base64::encode(&v).as_str(),
                )?;
        }
        if let Some(v) = self.checkpoint_id.as_ref() {
            match v {
                get_checkpoint_parts_request::CheckpointId::SequenceNumber(v) => {
                    #[allow(clippy::needless_borrow)]
                    #[allow(clippy::needless_borrows_for_generic_args)]
                    struct_ser
                        .serialize_field(
                            "sequenceNumber",
                            ToString::to_string(&v).as_str(),
                        )?;
                }
                get_checkpoint_parts_request::CheckpointId::Digest(v) => {
                    struct_ser.serialize_field("digest", v)?;
                }
            }
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetCheckpointPartsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "read_mask",
            "readMask",
            "resume_token",
            "resumeToken",
            "sequence_number",
            "sequenceNumber",
            "digest",
        ];
        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ReadMask,
            ResumeToken,
            SequenceNumber,
            Digest,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(
                deserializer: D,
            ) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;
                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", FIELDS)
                    }
                    #[allow(unused_variables)]
                    fn visit_str<E>(
                        self,
                        value: &str,
                    ) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "readMask" | "read_mask" => Ok(GeneratedField::ReadMask),
                            "resumeToken" | "resume_token" => {
                                Ok(GeneratedField::ResumeToken)
                            }
                            "sequenceNumber" | "sequence_number" => {
                                Ok(GeneratedField::SequenceNumber)
                            }
                            "digest" => Ok(GeneratedField::Digest),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        #[allow(clippy::useless_conversion)]
        #[allow(clippy::unit_arg)]
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetCheckpointPartsRequest;
            fn expecting(
                &self,
                formatter: &mut std::fmt::Formatter<'_>,
            ) -> std::fmt::Result {
                formatter.write_str("struct sui.rpc.v2beta.GetCheckpointPartsRequest")
            }
            fn visit_map<V>(
                self,
                mut map_: V,
            ) -> std::result::Result<GetCheckpointPartsRequest, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut read_mask__ = None;
                let mut resume_token__ = None;
                let mut checkpoint_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ReadMask => {
                            if read_mask__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readMask"));
                            }
                            read_mask__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::FieldMaskDeserializer>,
                                >()?
                                .map(|x| x.0.into());
                        }
                        GeneratedField::ResumeToken => {
                            if resume_token__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("resumeToken"),
                                );
                            }
                            resume_token__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::BytesDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::SequenceNumber => {
                            if checkpoint_id__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("sequenceNumber"),
                                );
                            }
                            checkpoint_id__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| get_checkpoint_parts_request::CheckpointId::SequenceNumber(
                                    x.0,
                                ));
                        }
                        GeneratedField::Digest => {
                            if checkpoint_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            checkpoint_id__ = map_
                                .next_value::<::std::option::Option<_>>()?
                                .map(get_checkpoint_parts_request::CheckpointId::Digest);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(GetCheckpointPartsRequest {
                    read_mask: read_mask__,
                    resume_token: resume_token__,
                    checkpoint_id: checkpoint_id__,
                })
            }
        }
        deserializer
            .deserialize_struct(
                "sui.rpc.v2beta.GetCheckpointPartsRequest",
                FIELDS,
                GeneratedVisitor,
            )
    }
}
impl serde::Serialize for GetCheckpointPartsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0usize;
        if self.part.is_some() {
            len += 1;
        }
        if self.resume_token.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer
            .serialize_struct("sui.rpc.v2beta.GetCheckpointPartsResponse", len)?;
        if let Some(v) = self.part.as_ref() {
            struct_ser.serialize_field("part", v)?;
        }
        if let Some(v) = self.resume_token.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field(
                    "resumeToken",
                    crate::_serde::base64::encode(&v).as_str(),
                )?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetCheckpointPartsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &["part", "resume_token", "resumeToken"];
        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Part,
            ResumeToken,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(
                deserializer: D,
            ) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;
                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", FIELDS)
                    }
                    #[allow(unused_variables)]
                    fn visit_str<E>(
                        self,
                        value: &str,
                    ) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "part" => Ok(GeneratedField::Part),
                            "resumeToken" | "resume_token" => {
                                Ok(GeneratedField::ResumeToken)
                            }
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        #[allow(clippy::useless_conversion)]
        #[allow(clippy::unit_arg)]
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetCheckpointPartsResponse;
            fn expecting(
                &self,
                formatter: &mut std::fmt::Formatter<'_>,
            ) -> std::fmt::Result {
                formatter.write_str("struct sui.rpc.v2beta.GetCheckpointPartsResponse")
            }
            fn visit_map<V>(
                self,
                mut map_: V,
            ) -> std::result::Result<GetCheckpointPartsResponse, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut part__ = None;
                let mut resume_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Part => {
                            if part__.is_some() {
                                return Err(serde::de::Error::duplicate_field("part"));
                            }
                            part__ = map_.next_value()?;
                        }
                        GeneratedField::ResumeToken => {
                            if resume_token__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("resumeToken"),
                                );
                            }
                            resume_token__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::BytesDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(GetCheckpointPartsResponse {
                    part: part__,
                    resume_token: resume_token__,
                })
            }
        }
        deserializer
            .deserialize_struct(
                "sui.rpc.v2beta.GetCheckpointPartsResponse",
                FIELDS,
                GeneratedVisitor,
            )
    }
}
impl serde::Serialize for ListCheckpointPartsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0usize;
        if self.read_mask.is_some() {
            len += 1;
        }
        if self.start_checkpoint.is_some() {
            len += 1;
        }
        if self.end_checkpoint.is_some() {
            len += 1;
        }
        if self.filter.is_some() {
            len += 1;
        }
        if self.options.is_some() {
            len += 1;
        }
        if self.resume_token.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer
            .serialize_struct("sui.rpc.v2beta.ListCheckpointPartsRequest", len)?;
        if let Some(v) = self.read_mask.as_ref() {
            struct_ser
                .serialize_field("readMask", &crate::_serde::FieldMaskSerializer(v))?;
        }
        if let Some(v) = self.start_checkpoint.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field("startCheckpoint", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.end_checkpoint.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field("endCheckpoint", ToString::to_string(&v).as_str())?;
        }
        if let Some(v) = self.filter.as_ref() {
            struct_ser.serialize_field("filter", v)?;
        }
        if let Some(v) = self.options.as_ref() {
            struct_ser.serialize_field("options", v)?;
        }
        if let Some(v) = self.resume_token.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field(
                    "resumeToken",
                    crate::_serde::base64::encode(&v).as_str(),
                )?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListCheckpointPartsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "read_mask",
            "readMask",
            "start_checkpoint",
            "startCheckpoint",
            "end_checkpoint",
            "endCheckpoint",
            "filter",
            "options",
            "resume_token",
            "resumeToken",
        ];
        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ReadMask,
            StartCheckpoint,
            EndCheckpoint,
            Filter,
            Options,
            ResumeToken,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(
                deserializer: D,
            ) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;
                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", FIELDS)
                    }
                    #[allow(unused_variables)]
                    fn visit_str<E>(
                        self,
                        value: &str,
                    ) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "readMask" | "read_mask" => Ok(GeneratedField::ReadMask),
                            "startCheckpoint" | "start_checkpoint" => {
                                Ok(GeneratedField::StartCheckpoint)
                            }
                            "endCheckpoint" | "end_checkpoint" => {
                                Ok(GeneratedField::EndCheckpoint)
                            }
                            "filter" => Ok(GeneratedField::Filter),
                            "options" => Ok(GeneratedField::Options),
                            "resumeToken" | "resume_token" => {
                                Ok(GeneratedField::ResumeToken)
                            }
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        #[allow(clippy::useless_conversion)]
        #[allow(clippy::unit_arg)]
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListCheckpointPartsRequest;
            fn expecting(
                &self,
                formatter: &mut std::fmt::Formatter<'_>,
            ) -> std::fmt::Result {
                formatter.write_str("struct sui.rpc.v2beta.ListCheckpointPartsRequest")
            }
            fn visit_map<V>(
                self,
                mut map_: V,
            ) -> std::result::Result<ListCheckpointPartsRequest, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut read_mask__ = None;
                let mut start_checkpoint__ = None;
                let mut end_checkpoint__ = None;
                let mut filter__ = None;
                let mut options__ = None;
                let mut resume_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ReadMask => {
                            if read_mask__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readMask"));
                            }
                            read_mask__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::FieldMaskDeserializer>,
                                >()?
                                .map(|x| x.0.into());
                        }
                        GeneratedField::StartCheckpoint => {
                            if start_checkpoint__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("startCheckpoint"),
                                );
                            }
                            start_checkpoint__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::EndCheckpoint => {
                            if end_checkpoint__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("endCheckpoint"),
                                );
                            }
                            end_checkpoint__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::NumberDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::Filter => {
                            if filter__.is_some() {
                                return Err(serde::de::Error::duplicate_field("filter"));
                            }
                            filter__ = map_.next_value()?;
                        }
                        GeneratedField::Options => {
                            if options__.is_some() {
                                return Err(serde::de::Error::duplicate_field("options"));
                            }
                            options__ = map_.next_value()?;
                        }
                        GeneratedField::ResumeToken => {
                            if resume_token__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("resumeToken"),
                                );
                            }
                            resume_token__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::BytesDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListCheckpointPartsRequest {
                    read_mask: read_mask__,
                    start_checkpoint: start_checkpoint__,
                    end_checkpoint: end_checkpoint__,
                    filter: filter__,
                    options: options__,
                    resume_token: resume_token__,
                })
            }
        }
        deserializer
            .deserialize_struct(
                "sui.rpc.v2beta.ListCheckpointPartsRequest",
                FIELDS,
                GeneratedVisitor,
            )
    }
}
impl serde::Serialize for ListCheckpointPartsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0usize;
        if self.part.is_some() {
            len += 1;
        }
        if self.watermark.is_some() {
            len += 1;
        }
        if self.resume_token.is_some() {
            len += 1;
        }
        if self.end.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer
            .serialize_struct("sui.rpc.v2beta.ListCheckpointPartsResponse", len)?;
        if let Some(v) = self.part.as_ref() {
            struct_ser.serialize_field("part", v)?;
        }
        if let Some(v) = self.watermark.as_ref() {
            struct_ser.serialize_field("watermark", v)?;
        }
        if let Some(v) = self.resume_token.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field(
                    "resumeToken",
                    crate::_serde::base64::encode(&v).as_str(),
                )?;
        }
        if let Some(v) = self.end.as_ref() {
            struct_ser.serialize_field("end", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ListCheckpointPartsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "part",
            "watermark",
            "resume_token",
            "resumeToken",
            "end",
        ];
        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Part,
            Watermark,
            ResumeToken,
            End,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(
                deserializer: D,
            ) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;
                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", FIELDS)
                    }
                    #[allow(unused_variables)]
                    fn visit_str<E>(
                        self,
                        value: &str,
                    ) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "part" => Ok(GeneratedField::Part),
                            "watermark" => Ok(GeneratedField::Watermark),
                            "resumeToken" | "resume_token" => {
                                Ok(GeneratedField::ResumeToken)
                            }
                            "end" => Ok(GeneratedField::End),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        #[allow(clippy::useless_conversion)]
        #[allow(clippy::unit_arg)]
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ListCheckpointPartsResponse;
            fn expecting(
                &self,
                formatter: &mut std::fmt::Formatter<'_>,
            ) -> std::fmt::Result {
                formatter.write_str("struct sui.rpc.v2beta.ListCheckpointPartsResponse")
            }
            fn visit_map<V>(
                self,
                mut map_: V,
            ) -> std::result::Result<ListCheckpointPartsResponse, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut part__ = None;
                let mut watermark__ = None;
                let mut resume_token__ = None;
                let mut end__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Part => {
                            if part__.is_some() {
                                return Err(serde::de::Error::duplicate_field("part"));
                            }
                            part__ = map_.next_value()?;
                        }
                        GeneratedField::Watermark => {
                            if watermark__.is_some() {
                                return Err(serde::de::Error::duplicate_field("watermark"));
                            }
                            watermark__ = map_.next_value()?;
                        }
                        GeneratedField::ResumeToken => {
                            if resume_token__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("resumeToken"),
                                );
                            }
                            resume_token__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::BytesDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::End => {
                            if end__.is_some() {
                                return Err(serde::de::Error::duplicate_field("end"));
                            }
                            end__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(ListCheckpointPartsResponse {
                    part: part__,
                    watermark: watermark__,
                    resume_token: resume_token__,
                    end: end__,
                })
            }
        }
        deserializer
            .deserialize_struct(
                "sui.rpc.v2beta.ListCheckpointPartsResponse",
                FIELDS,
                GeneratedVisitor,
            )
    }
}
impl serde::Serialize for SubscribeCheckpointPartsRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0usize;
        if self.read_mask.is_some() {
            len += 1;
        }
        if self.filter.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer
            .serialize_struct("sui.rpc.v2beta.SubscribeCheckpointPartsRequest", len)?;
        if let Some(v) = self.read_mask.as_ref() {
            struct_ser
                .serialize_field("readMask", &crate::_serde::FieldMaskSerializer(v))?;
        }
        if let Some(v) = self.filter.as_ref() {
            struct_ser.serialize_field("filter", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SubscribeCheckpointPartsRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &["read_mask", "readMask", "filter"];
        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            ReadMask,
            Filter,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(
                deserializer: D,
            ) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;
                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", FIELDS)
                    }
                    #[allow(unused_variables)]
                    fn visit_str<E>(
                        self,
                        value: &str,
                    ) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "readMask" | "read_mask" => Ok(GeneratedField::ReadMask),
                            "filter" => Ok(GeneratedField::Filter),
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        #[allow(clippy::useless_conversion)]
        #[allow(clippy::unit_arg)]
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SubscribeCheckpointPartsRequest;
            fn expecting(
                &self,
                formatter: &mut std::fmt::Formatter<'_>,
            ) -> std::fmt::Result {
                formatter
                    .write_str("struct sui.rpc.v2beta.SubscribeCheckpointPartsRequest")
            }
            fn visit_map<V>(
                self,
                mut map_: V,
            ) -> std::result::Result<SubscribeCheckpointPartsRequest, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut read_mask__ = None;
                let mut filter__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::ReadMask => {
                            if read_mask__.is_some() {
                                return Err(serde::de::Error::duplicate_field("readMask"));
                            }
                            read_mask__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::FieldMaskDeserializer>,
                                >()?
                                .map(|x| x.0.into());
                        }
                        GeneratedField::Filter => {
                            if filter__.is_some() {
                                return Err(serde::de::Error::duplicate_field("filter"));
                            }
                            filter__ = map_.next_value()?;
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SubscribeCheckpointPartsRequest {
                    read_mask: read_mask__,
                    filter: filter__,
                })
            }
        }
        deserializer
            .deserialize_struct(
                "sui.rpc.v2beta.SubscribeCheckpointPartsRequest",
                FIELDS,
                GeneratedVisitor,
            )
    }
}
impl serde::Serialize for SubscribeCheckpointPartsResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0usize;
        if self.part.is_some() {
            len += 1;
        }
        if self.watermark.is_some() {
            len += 1;
        }
        if self.resume_token.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer
            .serialize_struct("sui.rpc.v2beta.SubscribeCheckpointPartsResponse", len)?;
        if let Some(v) = self.part.as_ref() {
            struct_ser.serialize_field("part", v)?;
        }
        if let Some(v) = self.watermark.as_ref() {
            struct_ser.serialize_field("watermark", v)?;
        }
        if let Some(v) = self.resume_token.as_ref() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser
                .serialize_field(
                    "resumeToken",
                    crate::_serde::base64::encode(&v).as_str(),
                )?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SubscribeCheckpointPartsResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &["part", "watermark", "resume_token", "resumeToken"];
        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Part,
            Watermark,
            ResumeToken,
            __SkipField__,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(
                deserializer: D,
            ) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;
                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", FIELDS)
                    }
                    #[allow(unused_variables)]
                    fn visit_str<E>(
                        self,
                        value: &str,
                    ) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "part" => Ok(GeneratedField::Part),
                            "watermark" => Ok(GeneratedField::Watermark),
                            "resumeToken" | "resume_token" => {
                                Ok(GeneratedField::ResumeToken)
                            }
                            _ => Ok(GeneratedField::__SkipField__),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        #[allow(clippy::useless_conversion)]
        #[allow(clippy::unit_arg)]
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SubscribeCheckpointPartsResponse;
            fn expecting(
                &self,
                formatter: &mut std::fmt::Formatter<'_>,
            ) -> std::fmt::Result {
                formatter
                    .write_str("struct sui.rpc.v2beta.SubscribeCheckpointPartsResponse")
            }
            fn visit_map<V>(
                self,
                mut map_: V,
            ) -> std::result::Result<SubscribeCheckpointPartsResponse, V::Error>
            where
                V: serde::de::MapAccess<'de>,
            {
                let mut part__ = None;
                let mut watermark__ = None;
                let mut resume_token__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Part => {
                            if part__.is_some() {
                                return Err(serde::de::Error::duplicate_field("part"));
                            }
                            part__ = map_.next_value()?;
                        }
                        GeneratedField::Watermark => {
                            if watermark__.is_some() {
                                return Err(serde::de::Error::duplicate_field("watermark"));
                            }
                            watermark__ = map_.next_value()?;
                        }
                        GeneratedField::ResumeToken => {
                            if resume_token__.is_some() {
                                return Err(
                                    serde::de::Error::duplicate_field("resumeToken"),
                                );
                            }
                            resume_token__ = map_
                                .next_value::<
                                    ::std::option::Option<crate::_serde::BytesDeserialize<_>>,
                                >()?
                                .map(|x| x.0);
                        }
                        GeneratedField::__SkipField__ => {
                            let _ = map_.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                }
                Ok(SubscribeCheckpointPartsResponse {
                    part: part__,
                    watermark: watermark__,
                    resume_token: resume_token__,
                })
            }
        }
        deserializer
            .deserialize_struct(
                "sui.rpc.v2beta.SubscribeCheckpointPartsResponse",
                FIELDS,
                GeneratedVisitor,
            )
    }
}
