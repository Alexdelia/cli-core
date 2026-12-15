use serde::{Deserialize, Serialize};

use super::TaskId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReportRowId(pub TaskId);
