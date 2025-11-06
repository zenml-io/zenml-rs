use serde::{Deserialize, Serialize};

use crate::workspace::models::Tag;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TagWrapper {
    ComplexTag(Tag),
    SimpleTag(String),
}
