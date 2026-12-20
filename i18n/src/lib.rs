#![allow(
    clippy::default_trait_access,
    clippy::empty_enums,
    clippy::ignored_unit_patterns,
    clippy::match_same_arms,
    clippy::missing_const_for_fn,
    clippy::use_self,
    clippy::used_underscore_binding
)]

include!(concat!(env!("OUT_DIR"), "/i18n/mod.rs"));
pub use i18n::*;
