#![cfg_attr(target_arch = "wasm32", allow(unused))]

use std::error::Error as StdError;
use std::fmt;
use crate::Url;

#[doc = " A `Result` alias where the `Err` case is `reqwest::Error`."]
pub(crate) type Result<T> = std::result::Result<T, Error>;

#[doc = " The Errors that may occur when processing a `Request`."]
#[doc = ""]
#[doc = " Note: Errors may include the full URL used to make the `Request`. If the URL"]
#[doc = " contains sensitive information (e.g. an API key as a query parameter), be"]
#[doc = " sure to remove it ([`without_url`](Error::without_url))"]
pub struct Error {}

pub(crate) type BoxError = Box<dyn StdError + Send + Sync>;

impl Error {
    #[doc = " Add a url related to this error (overwriting any existing)"]
    pub(crate) fn with_url(mut self, url: Url) -> Self {
        panic!("minimization")
    }
}

#[doc = " Converts from external types to reqwest's"]
#[doc = " internal equivalents."]
#[doc = ""]
#[doc = " Currently only is used for `tower::timeout::error::Elapsed`."]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn cast_to_internal_error(error: BoxError) -> BoxError {
    panic!("minimization")
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("minimization")
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("minimization")
    }
}

impl StdError for Error { }

pub(crate) fn builder<E: Into<BoxError>>(e: E) -> Error {
    panic!("minimization")
}

pub(crate) fn request<E: Into<BoxError>>(e: E) -> Error {
    panic!("minimization")
}

pub(crate) fn redirect<E: Into<BoxError>>(e: E, url: Url) -> Error {
    panic!("minimization")
}

pub(crate) fn url_bad_scheme(url: Url) -> Error {
    panic!("minimization")
}

pub(crate) fn url_invalid_uri(url: Url) -> Error {
    panic!("minimization")
}
#[derive(Debug)]
pub(crate) struct TimedOut;

impl fmt::Display for TimedOut {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("minimization")
    }
}

impl StdError for TimedOut { }
