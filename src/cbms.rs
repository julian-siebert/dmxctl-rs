use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Channel {
    channel: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<u8>,
}
