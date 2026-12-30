use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize as _, Serializer};

#[derive(Deserialize)]
#[serde(untagged)]
enum StoredPath {
	ByteList(Vec<u8>),
	Text(String),
}

pub(super) fn deserialize<'de, D>(deserializer: D) -> Result<PathBuf, D::Error>
where
	D: Deserializer<'de>,
{
	StoredPath::deserialize(deserializer).map(|stored| match stored {
		StoredPath::ByteList(byte_list) => PathBuf::from(OsString::from_vec(byte_list)),
		StoredPath::Text(text) => PathBuf::from(text),
	})
}

pub(super) fn serialize<S>(path: &Path, serializer: S) -> Result<S::Ok, S::Error>
where
	S: Serializer,
{
	match path.to_str() {
		Some(text) => serializer.serialize_str(text),
		None => path.as_os_str().as_bytes().serialize(serializer),
	}
}
