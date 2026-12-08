/*
 * chrono-protocol
 * control.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/25.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Private application operations. Authentication and target authorization are
//! separate: decoding this value alone never authorizes editing a local row.
use crate::InvalidManifest;
use prost::Message;
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

#[derive(Clone, PartialEq, Message, Serialize, Deserialize)]
#[prost(skip_debug)]
#[serde(deny_unknown_fields)]
pub struct MessageControl {
    #[prost(uint32, tag = "1")]
    pub version: u32,
    #[prost(uint32, tag = "2")]
    pub kind: u32,
    #[prost(bytes = "vec", tag = "3")]
    pub target_logical_id: Vec<u8>,
    #[prost(uint64, tag = "4")]
    pub revision: u64,
    #[prost(string, tag = "5")]
    pub emoji: String,
}
impl Drop for MessageControl {
    fn drop(&mut self) {
        self.target_logical_id.zeroize();
        self.emoji.zeroize();
    }
}
impl MessageControl {
    pub fn validate(&self) -> Result<(), InvalidManifest> {
        if self.version != 1
            || !(1..=5).contains(&self.kind)
            || self.target_logical_id.len() != 16
            || self.target_logical_id.iter().all(|b| *b == 0)
            || self.revision == 0
            || self.revision > i64::MAX as u64
            || (self.kind == 1 && self.revision != 1)
        {
            return Err(InvalidManifest);
        }
        if matches!(self.kind, 3 | 4) {
            if !matches!(self.emoji.as_str(), "👍" | "❤️" | "😂" | "😮" | "😢" | "🙏")
            {
                return Err(InvalidManifest);
            }
        } else if !self.emoji.is_empty() {
            return Err(InvalidManifest);
        }
        Ok(())
    }
    pub fn delivery_class(&self) -> u32 {
        if self.kind == 1 {
            0
        } else {
            1
        }
    }
}
