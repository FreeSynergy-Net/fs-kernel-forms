//! Test helper shared by the test crates of this workspace (each includes this file by `#[path]`).
#![allow(dead_code)]

use fs_kernel_types::coded::{Coded, ErrorCode, Param};

/// The text of a parameter of a code (the parameters of this crate are all text).
pub trait ParamText {
    fn param_text(&self, key: &str) -> Option<&str>;
}
impl<C: ErrorCode> ParamText for Coded<C> {
    fn param_text(&self, key: &str) -> Option<&str> {
        self.params()
            .find(|(k, _)| *k == key)
            .and_then(|(_, v)| match v {
                Param::Text(t) => Some(t.as_str()),
                _ => None,
            })
    }
}
