//! The verified installer stores one flat command string per label.
//! Operands are separated by NUL, instructions by SOH. Extensions and
//! strings containing either delimiter keep their complete source value.
use std::collections::BTreeMap;
use std::sync::OnceLock;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Body, Instructions, MapScripts, Program};

#[derive(Serialize, Deserialize)]
enum Record {
    Code(Box<str>),
    Source(Value),
}

fn flatten(value: &Value) -> Option<Box<str>> {
    let mut output = String::new();
    for command in value.as_array()? {
        if command.as_object()?.len() != 2 {
            return None;
        }
        let name = command.get("command")?.as_str()?;
        if name.contains(['\0', '\x01']) {
            return None;
        }
        output.push_str(name);
        for operand in command.get("args")?.as_array()? {
            let arg = operand.as_str()?;
            if arg.contains(['\0', '\x01']) {
                return None;
            }
            output.push('\0');
            output.push_str(arg);
        }
        output.push('\x01');
    }
    Some(output.into_boxed_str())
}

impl MapScripts {
    /// Encode verified definitions and check the full source round trip.
    /// Returns an error on encoding failure or any change in source data.
    pub fn native_bytes(&self) -> Result<Vec<u8>> {
        let records: BTreeMap<_, _> = self.iter().map(|(label, body)| {
            let record = flatten(body).map_or_else(|| Record::Source(body.clone()), Record::Code);
            (label, record)
        }).collect();
        let mut bytes = Vec::new();
        ciborium::into_writer(&records, &mut bytes)?;
        anyhow::ensure!(Self::from_native_bytes(&bytes)? == *self, "native script mismatch");
        Ok(bytes)
    }

    /// Open a verified installation script section without allocating
    /// individual instructions. Returns an error for invalid records.
    pub fn from_native_bytes(bytes: &[u8]) -> Result<Self> {
        let records: BTreeMap<String, Record> = ciborium::from_reader(bytes)?;
        let entries = records.into_iter().map(|(label, record)| {
            let body = match record {
                Record::Code(text) => Body::Commands(Program {
                    bytes: Instructions::Native(text),
                    code: OnceLock::new(),
                    source: OnceLock::new(),
                }),
                Record::Source(value) => Body::Other(value),
            };
            (label, body)
        }).collect();
        Ok(Self::packed(entries))
    }
}
