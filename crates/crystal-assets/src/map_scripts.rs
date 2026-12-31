//! Compact storage for verified map scripts. Keep the pack's object layout at
//! the serialization boundary and decode only the selected program at play time.
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;

type Source = BTreeMap<String, Value>;

/// The command and operands in one verified source instruction. Tuple encoding
/// avoids repeating JSON property names and map nodes for every instruction.
#[derive(Debug, Serialize, Deserialize)]
struct Instruction(Box<str>, Box<[Box<str>]>);

#[derive(Debug)]
enum Instructions {
    Cbor(Box<[u8]>),
    #[cfg(not(target_arch = "wasm32"))]
    Native(Box<str>),
}

#[cfg(not(target_arch = "wasm32"))]
#[path = "native_scripts.rs"]
mod native_scripts;

#[derive(Debug)]
struct Program {
    bytes: Instructions,
    code: OnceLock<Box<[Instruction]>>,
    source: OnceLock<Value>,
}

impl Program {
    fn pack(body: &Value) -> Option<Self> {
        let commands = body.as_array()?;
        let mut bytes = Vec::new();
        let mut records = Vec::with_capacity(commands.len());
        for entry in commands {
            // Preserve arbitrary extensions and non-command definitions exactly.
            if entry.as_object()?.len() != 2 {
                return None;
            }
            let args = entry.get("args")?.as_array()?;
            if !args.iter().all(Value::is_string) {
                return None;
            }
            records.push((entry.get("command")?.as_str()?, args));
        }
        ciborium::into_writer(&records, &mut bytes).ok()?;
        Some(Self {
            bytes: Instructions::Cbor(bytes.into_boxed_slice()),
            code: OnceLock::new(),
            source: OnceLock::new(),
        })
    }

    fn instructions(&self) -> &[Instruction] {
        self.code.get_or_init(|| self.decode())
    }

    fn decode(&self) -> Box<[Instruction]> {
        match &self.bytes {
            Instructions::Cbor(bytes) => {
                ciborium::from_reader(bytes.as_ref()).expect("internally encoded instructions")
            }
            #[cfg(not(target_arch = "wasm32"))]
            Instructions::Native(text) => text.split_terminator('\x01').map(|line| {
                let mut fields = line.split('\0');
                let name = fields.next().expect("split always yields a first field");
                Instruction(name.into(), fields.map(Box::from).collect())
            }).collect(),
        }
    }

    fn value(&self) -> Value {
        Self::source_value(self.instructions())
    }

    fn source_value(instructions: &[Instruction]) -> Value {
        Value::Array(
            instructions
                .iter()
                .map(|Instruction(name, args)| serde_json::json!({"command": name, "args": args}))
                .collect(),
        )
    }
}

#[derive(Debug)]
enum Body {
    Commands(Program),
    Other(Value),
}

impl From<Value> for Body {
    fn from(value: Value) -> Self {
        match Program::pack(&value) {
            Some(program) => Self::Commands(program),
            None => Self::Other(value),
        }
    }
}

impl Body {
    fn into_value(self) -> Value {
        match self {
            Self::Commands(mut program) => program.source.take().unwrap_or_else(|| program.value()),
            Self::Other(value) => value,
        }
    }
}

impl Serialize for Body {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Other(value) => value.serialize(serializer),
            // Do not populate either cache while computing a pack identity.
            Self::Commands(program) => {
                Program::source_value(&program.decode()).serialize(serializer)
            }
        }
    }
}

#[derive(Debug)]
struct Packed {
    entries: BTreeMap<String, Body>,
    expanded: OnceLock<Source>,
}

#[derive(Debug)]
enum Storage {
    Source(Source),
    Packed(Arc<Packed>),
}

/// Script definitions in canonical label order. Authoring and serialization
/// use the original object interface. Standalone play can pack them after
/// validation and query individual instructions without expanding the map.
#[derive(Debug, Deserialize)]
#[serde(from = "Source")]
pub struct MapScripts(Storage);

/// A borrowed executable body. Nonstandard definitions retain source semantics.
#[derive(Clone, Copy)]
pub struct Commands<'a>(CommandSlice<'a>);

#[derive(Clone, Copy)]
enum CommandSlice<'a> {
    Typed(&'a [Instruction]),
    Source(&'a [Value]),
}

impl<'a> Commands<'a> {
    /// Number of commands, including labels with empty bodies.
    pub fn len(self) -> usize {
        match self.0 {
            CommandSlice::Typed(code) => code.len(),
            CommandSlice::Source(code) => code.len(),
        }
    }

    /// Whether execution begins at the end of this body.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// Opcode at the original command index, if present and well formed.
    pub fn name(self, index: usize) -> Option<&'a str> {
        match self.0 {
            CommandSlice::Typed(code) => Some(&code.get(index)?.0),
            CommandSlice::Source(code) => code.get(index)?.get("command")?.as_str(),
        }
    }

    /// String operand at the original command and argument indices.
    pub fn argument(self, index: usize, operand: usize) -> Option<&'a str> {
        match self.0 {
            CommandSlice::Typed(code) => Some(code.get(index)?.1.get(operand)?),
            CommandSlice::Source(code) => code.get(index)?.get("args")?.get(operand)?.as_str(),
        }
    }
}

impl MapScripts {
    fn packed(entries: BTreeMap<String, Body>) -> Self {
        Self(Storage::Packed(Arc::new(Packed {
            entries,
            expanded: OnceLock::new(),
        })))
    }

    /// Query the number of definitions without expanding compact programs.
    pub fn len(&self) -> usize {
        match &self.0 {
            Storage::Source(source) => source.len(),
            Storage::Packed(packed) => packed.entries.len(),
        }
    }

    /// Whether there are no script definitions.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Enumerate only the labels, including during pack validation.
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.labels()
    }

    // Regional patches edit individual labels. Going through DerefMut would
    // rebuild every JSON tree, including the full split map index.
    fn writable(&mut self) -> &mut Storage {
        if let Storage::Packed(packed) = &mut self.0 {
            if let Some(unique) = Arc::get_mut(packed) {
                unique.expanded.take();
            } else {
                let _ = self.deref_mut();
            }
        }
        &mut self.0
    }

    /// Replace one definition, returning its previous contents.
    pub fn insert(&mut self, key: String, value: Value) -> Option<Value> {
        match self.writable() {
            Storage::Source(source) => source.insert(key, value),
            Storage::Packed(packed) => Arc::get_mut(packed)?
                .entries
                .insert(key, Body::from(value))
                .map(Body::into_value),
        }
    }

    /// Remove a definition without expanding its neighbors.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        match self.writable() {
            Storage::Source(source) => source.remove(key),
            Storage::Packed(packed) => Arc::get_mut(packed)?
                .entries
                .remove(key)
                .map(Body::into_value),
        }
    }

    /// Expand just the requested program for an in-place startup patch.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        match self.writable() {
            Storage::Source(source) => source.get_mut(key),
            Storage::Packed(packed) => {
                let body = Arc::get_mut(packed)?.entries.get_mut(key)?;
                if let Body::Commands(program) = body {
                    *body = Body::Other(program.value());
                }
                let Body::Other(value) = body else {
                    unreachable!()
                };
                Some(value)
            }
        }
    }

    /// Convert canonical command arrays into compact, independently loaded
    /// programs. Call after all authoring, validation and patching has finished.
    pub fn compact(&mut self) {
        // Read-only authoring passes can have populated both the whole-table
        // view and individual decoded labels. The bytes are still authoritative.
        if let Storage::Packed(packed) = &mut self.0 {
            if let Some(unique) = Arc::get_mut(packed) {
                unique.expanded.take();
                for body in unique.entries.values_mut() {
                    if let Body::Commands(program) = body {
                        program.source.take();
                        program.code.take();
                    }
                }
            }
            return;
        }
        let Storage::Source(source) = &mut self.0 else {
            return;
        };
        if source.is_empty() {
            return;
        }
        let entries = std::mem::take(source)
            .into_iter()
            .map(|(label, value)| (label, Body::from(value)))
            .collect();
        *self = Self::packed(entries);
    }

    /// Look up one command sequence without decoding unrelated labels.
    pub fn commands(&self, label: &str) -> Option<Commands<'_>> {
        if let Storage::Packed(packed) = &self.0
            && let Body::Commands(program) = packed.entries.get(label)?
        {
            return Some(Commands(CommandSlice::Typed(program.instructions())));
        }
        Some(Commands(CommandSlice::Source(self.get(label)?.as_array()?)))
    }

    /// Check membership without loading the body.
    pub fn contains_key(&self, label: &str) -> bool {
        match &self.0 {
            Storage::Source(source) => source.contains_key(label),
            Storage::Packed(packed) => packed.entries.contains_key(label),
        }
    }

    /// Look up a definition in its original shape for source-level consumers.
    pub fn get(&self, label: &str) -> Option<&Value> {
        match &self.0 {
            Storage::Source(source) => source.get(label),
            Storage::Packed(packed) => match packed.entries.get(label)? {
                Body::Commands(program) => Some(program.source.get_or_init(|| {
                    Program::source_value(&program.decode())
                })),
                Body::Other(value) => Some(value),
            },
        }
    }

    /// Iterate the label index without reading any instructions.
    pub fn labels(&self) -> impl Iterator<Item = &String> {
        let (source, packed) = match &self.0 {
            Storage::Source(source) => (Some(source), None),
            Storage::Packed(packed) => (None, Some(packed)),
        };
        source
            .into_iter()
            .flat_map(|s| s.keys())
            .chain(packed.into_iter().flat_map(|p| p.entries.keys()))
    }
}

impl<K: AsRef<str> + ?Sized> std::ops::Index<&K> for MapScripts {
    type Output = Value;

    fn index(&self, label: &K) -> &Value {
        self.get(label.as_ref()).expect("missing script label")
    }
}

impl Deref for MapScripts {
    type Target = Source;

    fn deref(&self) -> &Source {
        match &self.0 {
            Storage::Source(source) => source,
            Storage::Packed(packed) => packed.expanded.get_or_init(|| {
                let _span = crate::pack_load_trace::Span::new("pack.expand_scripts");
                packed
                    .entries
                    .iter()
                    .map(|(label, body)| {
                        let value = match body {
                            Body::Commands(program) => Program::source_value(&program.decode()),
                            Body::Other(value) => value.clone(),
                        };
                        (label.clone(), value)
                    })
                    .collect()
            }),
        }
    }
}

impl DerefMut for MapScripts {
    fn deref_mut(&mut self) -> &mut Source {
        if let Storage::Packed(packed) = &mut self.0 {
            let source = if let Some(unique) = Arc::get_mut(packed) {
                unique.expanded.take().unwrap_or_else(|| {
                    std::mem::take(&mut unique.entries)
                        .into_iter()
                        .map(|(label, body)| (label, body.into_value()))
                        .collect()
                })
            } else {
                Source::clone(self)
            };
            self.0 = Storage::Source(source);
        }
        let Storage::Source(source) = &mut self.0 else {
            unreachable!()
        };
        source
    }
}

impl From<Source> for MapScripts {
    fn from(source: Source) -> Self {
        Self(Storage::Source(source))
    }
}

impl Extend<(String, Value)> for MapScripts {
    fn extend<T: IntoIterator<Item = (String, Value)>>(&mut self, entries: T) {
        for (label, body) in entries {
            self.insert(label, body);
        }
    }
}

impl Default for MapScripts {
    fn default() -> Self {
        Source::new().into()
    }
}

impl Clone for MapScripts {
    fn clone(&self) -> Self {
        match &self.0 {
            Storage::Source(source) => source.clone().into(),
            Storage::Packed(packed) => Self(Storage::Packed(Arc::clone(packed))),
        }
    }
}

impl Serialize for MapScripts {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.0 {
            Storage::Source(source) => source.serialize(serializer),
            Storage::Packed(packed) => packed.entries.serialize(serializer),
        }
    }
}

impl PartialEq for MapScripts {
    fn eq(&self, other: &Self) -> bool {
        self.deref() == other.deref()
    }
}

impl Eq for MapScripts {}

impl PartialEq<Source> for MapScripts {
    fn eq(&self, other: &Source) -> bool {
        self.deref() == other
    }
}

impl<'a> IntoIterator for &'a MapScripts {
    type Item = (&'a String, &'a Value);
    type IntoIter = std::collections::btree_map::Iter<'a, String, Value>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut MapScripts {
    type Item = (&'a String, &'a mut Value);
    type IntoIter = std::collections::btree_map::IterMut<'a, String, Value>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl IntoIterator for MapScripts {
    type Item = (String, Value);
    type IntoIter = std::collections::btree_map::IntoIter<String, Value>;

    fn into_iter(self) -> Self::IntoIter {
        match self.0 {
            Storage::Source(source) => source.into_iter(),
            Storage::Packed(_) => self.deref().clone().into_iter(),
        }
    }
}
