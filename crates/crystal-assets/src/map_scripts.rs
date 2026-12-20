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
struct Program {
    bytes: Box<[u8]>,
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
            bytes: bytes.into_boxed_slice(),
            code: OnceLock::new(),
            source: OnceLock::new(),
        })
    }

    fn instructions(&self) -> &[Instruction] {
        self.code.get_or_init(|| {
            // This buffer is private and came from the checked tuple encoder
            // above. No untrusted file bytes reach this decoder.
            ciborium::from_reader(self.bytes.as_ref()).expect("internally encoded instructions")
        })
    }

    fn value(&self) -> Value {
        Value::Array(
            self.instructions()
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
    /// Convert canonical command arrays into compact, independently loaded
    /// programs. Call after all authoring, validation and patching has finished.
    pub fn compact(&mut self) {
        let Storage::Source(source) = &mut self.0 else {
            return;
        };
        if source.is_empty() {
            return;
        }
        let entries = std::mem::take(source)
            .into_iter()
            .map(|(label, value)| {
                let body = match Program::pack(&value) {
                    Some(program) => Body::Commands(program),
                    None => Body::Other(value),
                };
                (label, body)
            })
            .collect();
        self.0 = Storage::Packed(Arc::new(Packed {
            entries,
            expanded: OnceLock::new(),
        }));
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
                Body::Commands(program) => Some(program.source.get_or_init(|| program.value())),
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

impl Deref for MapScripts {
    type Target = Source;

    fn deref(&self) -> &Source {
        match &self.0 {
            Storage::Source(source) => source,
            Storage::Packed(packed) => packed.expanded.get_or_init(|| {
                packed
                    .entries
                    .iter()
                    .map(|(label, body)| {
                        let value = match body {
                            Body::Commands(program) => program.value(),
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
        if matches!(self.0, Storage::Packed(_)) {
            self.0 = Storage::Source(Source::clone(self));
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
        self.deref().serialize(serializer)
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
