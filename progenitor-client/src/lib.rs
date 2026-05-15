// Copyright 2022 Oxide Computer Company

//! Support for generated clients.

#![deny(missing_docs)]

mod http_send;
mod progenitor_client;

#[cfg(feature = "reqwest")]
mod reqwest_client;

#[cfg(feature = "tower")]
mod tower_client;

pub use crate::http_send::*;
pub use crate::progenitor_client::*;

#[cfg(feature = "reqwest")]
pub use crate::reqwest_client::*;

#[cfg(feature = "tower")]
pub use crate::tower_client::*;

// For stand-alone crates, rather than adding a dependency on
// progenitor-client, we simply dump the code right in. This means we don't
// need to determine the provenance of progenitor (crates.io, github, etc.)
// when generating the stand-alone crate.
#[doc(hidden)]
pub fn code() -> &'static str {
    include_str!("progenitor_client.rs")
}

#[doc(hidden)]
pub fn http_send_code() -> &'static str {
    include_str!("http_send.rs")
}

#[cfg(feature = "reqwest")]
#[doc(hidden)]
pub fn reqwest_client_code() -> &'static str {
    include_str!("reqwest_client.rs")
}

#[cfg(feature = "tower")]
#[doc(hidden)]
pub fn tower_client_code() -> &'static str {
    include_str!("tower_client.rs")
}
