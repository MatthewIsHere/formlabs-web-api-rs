/*!
This module controls how requests are sent to Cloudflare's API, and how responses are parsed from it.
 */
// Derived from cloudflare-rs (BSD-3-Clause)
// Source: https://github.com/cloudflare/cloudflare-rs
// Modified for formlabs-web-api


// pub mod auth;
mod client;
pub use client::*;
mod auth;
pub use auth::*;
mod config;
pub use config::*;
pub mod endpoint;
mod environment;
pub use environment::*;
pub mod response;

#[derive(thiserror::Error, Debug)]
/// Errors encountered while using or building the client
pub enum Error {
    /// An error via the `reqwest` crate
    #[error("Reqwest returned an error when building it's client")]
    ClientBuild(#[source] reqwest::Error),
}