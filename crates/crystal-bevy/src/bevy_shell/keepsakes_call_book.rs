//! The build script and the pause screen must accept exactly the same phone data.
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Contact<'a> {
    pub(super) name: &'a str,
    pub(super) place: &'a str,
    pub(super) scene: usize,
    #[serde(borrow)]
    pub(super) updates: Vec<Exchange<'a>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Exchange<'a> {
    pub(super) when: &'a str,
    pub(super) requires: Option<&'a str>,
    #[serde(default, borrow)]
    pub(super) unless: Vec<&'a str>,
    pub(super) current: Option<bool>,
    pub(super) title: &'a str,
    pub(super) hello: &'a str,
    pub(super) topics: [[&'a str; 2]; 2],
}

pub(super) fn parse(text: &str) -> serde_json::Result<Vec<Contact<'_>>> {
    serde_json::from_str(text)
}
