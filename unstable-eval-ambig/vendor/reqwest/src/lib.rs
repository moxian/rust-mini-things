#![feature(panic_internals)]
#![feature(fmt_helpers_for_derive)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(test, deny(warnings))]

pub(crate) use http::header;
pub use http::Method;
pub(crate) use http::StatusCode;
pub(crate) use url::Url;

#[macro_use]
mod error;
mod into_url;

pub(crate) use self::error::Error;
pub(crate) use self::error::Result;
pub(crate) use self::into_url::IntoUrl;

#[cfg(test)]
doctest!("../README.md");

pub(crate) use self::proxy::Proxy;

mod async_impl;
#[cfg(feature = "blocking")]
pub mod blocking;
mod connect;
pub(crate) mod dns;
mod proxy;
pub(crate) mod redirect;
