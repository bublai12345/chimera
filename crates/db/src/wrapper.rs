use std::ops::Deref;

use alloy::primitives::{FixedBytes, U256};
use charybdis::{scylla::SerializeValue, types::Blob};
use scylla::deserialize::value::DeserializeValue;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct FixedBytesWrapper<const LEN: usize>(FixedBytes<LEN>);

pub type B256Wrapper = FixedBytesWrapper<32>;
pub type AddressWrapper = FixedBytesWrapper<20>;
pub type BloomWrapper = FixedBytesWrapper<256>;

// Wrapper trait and its implementations

trait Wrapper {
    type CharybdisType;
    fn to_ct(&self) -> Self::CharybdisType;
    fn from_ct(value: &Self::CharybdisType) -> Self;
}

impl<const LEN: usize> Wrapper for FixedBytesWrapper<LEN> {
    type CharybdisType = Blob;

    fn to_ct(&self) -> Self::CharybdisType {
        self.0.as_slice().to_vec()
    }

    fn from_ct(value: &Self::CharybdisType) -> Self {
        Self(FixedBytes::from_slice(value))
    }
}

// alloy-related

impl<const LEN: usize> From<FixedBytes<LEN>> for FixedBytesWrapper<LEN> {
    fn from(value: FixedBytes<LEN>) -> Self {
        Self(value)
    }
}

impl<const LEN: usize> Deref for FixedBytesWrapper<LEN> {
    type Target = FixedBytes<LEN>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl B256Wrapper {
    pub fn to_u256(self) -> U256 {
        U256::try_from(*self).unwrap()
    }
}

// CQL-related, the very same code for each time
// TODO: use a macro to generate it

impl<const LEN: usize> SerializeValue for FixedBytesWrapper<LEN> {
    fn serialize<'b>(
        &self,
        typ: &scylla::cluster::metadata::ColumnType,
        writer: scylla::serialize::writers::CellWriter<'b>,
    ) -> Result<scylla::serialize::writers::WrittenCellProof<'b>, scylla::errors::SerializationError>
    {
        <<Self as Wrapper>::CharybdisType as SerializeValue>::serialize(&self.to_ct(), typ, writer)
    }
}

impl<'frame, 'metadata, const LEN: usize> DeserializeValue<'frame, 'metadata>
    for FixedBytesWrapper<LEN>
{
    fn deserialize(
        typ: &'metadata scylla::cluster::metadata::ColumnType<'metadata>,
        v: Option<scylla::deserialize::FrameSlice<'frame>>,
    ) -> Result<Self, scylla::errors::DeserializationError> {
        let interim = <<Self as Wrapper>::CharybdisType as DeserializeValue>::deserialize(typ, v)?;
        Ok(Self::from_ct(&interim))
    }

    fn type_check(
        typ: &scylla::cluster::metadata::ColumnType,
    ) -> Result<(), scylla::errors::TypeCheckError> {
        <<Self as Wrapper>::CharybdisType as DeserializeValue>::type_check(typ)
    }
}
