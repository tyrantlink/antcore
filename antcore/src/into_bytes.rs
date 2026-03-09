use anyhow::Result;
use lz4_flex::{compress_prepend_size, decompress_size_prepended};
use rkyv::{
    Archive,
    Deserialize,
    Serialize,
    api::high::{HighSerializer, HighValidator, to_bytes_in},
    bytecheck::CheckBytes,
    de::Pool,
    from_bytes,
    rancor::{Error as RkyvError, Strategy},
    ser::allocator::ArenaHandle
};


pub trait IntoBytes: Sized + Archive
where
    Self: for<'arena> Serialize<
        HighSerializer<Vec<u8>, ArenaHandle<'arena>, RkyvError>
    >,
    Self::Archived: for<'arena> CheckBytes<HighValidator<'arena, RkyvError>>
        + Deserialize<Self, Strategy<Pool, RkyvError>> {
    const COMPRESSION: bool = true;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if Self::COMPRESSION {
            from_bytes::<Self, RkyvError>(&decompress_size_prepended(bytes)?)
                .map_err(Into::into)
        } else {
            from_bytes::<Self, RkyvError>(bytes).map_err(Into::into)
        }
    }

    #[inline]
    fn from_owned_bytes(bytes: Vec<u8>) -> Result<Self> {
        Self::from_bytes(&bytes)
    }

    fn to_bytes(&self) -> Result<Vec<u8>> {
        let bytes = to_bytes_in::<Vec<u8>, RkyvError>(self, Vec::new())?;

        if Self::COMPRESSION {
            Ok(compress_prepend_size(&bytes))
        } else {
            Ok(bytes)
        }
    }
}
