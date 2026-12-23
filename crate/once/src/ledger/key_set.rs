use std::collections::HashSet;
use std::hash::BuildHasherDefault;

use super::key_hasher::KeyHasher;
use crate::Key;

pub(super) type KeySet = HashSet<Key, BuildHasherDefault<KeyHasher>>;
