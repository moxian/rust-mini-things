#![doc = " Redirect Handling"]
#![doc = ""]
#![doc = " By default, a `Client` will automatically handle HTTP redirects, having a"]
#![doc = " maximum redirect chain of 10 hops. To customize this behavior, a"]
#![doc = " `redirect::Policy` can be used with a `ClientBuilder`."]

use std::error::Error as StdError;
use crate::header::HeaderMap;
use hyper::StatusCode;
use crate::Url;

#[doc = " A type that controls the policy on how to handle the following of redirects."]
#[doc = ""]
#[doc = " The default value will catch redirect loops, and has a maximum of 10"]
#[doc = " redirects it will follow in a chain before returning an error."]
#[doc = ""]
#[doc = " - `limited` can be used have the same as the default behavior, but adjust"]
#[doc = "   the allowed maximum redirect hops in a chain."]
#[doc = " - `none` can be used to disable all redirect behavior."]
#[doc = " - `custom` can be used to create a customized policy."]
pub(crate) struct Policy {
    inner: PolicyKind,
}

#[doc = " A type that holds information on the next request and previous requests"]
#[doc = " in redirect chain."]
#[derive(Debug)]
pub(crate) struct Attempt<'a> {
    next: &'a Url,
}

#[doc = " An action to perform when a redirect status code is found."]
#[derive(Debug)]
pub(crate) struct Action {}

impl Policy {
    #[doc = " Create a `Policy` with a maximum number of redirects."]
    #[doc = ""]
    #[doc = " An `Error` will be returned if the max is reached."]
    pub(crate) fn limited(max: usize) -> Self {
        Self { inner: PolicyKind::Limit(max) }
    }

    pub(crate) fn check(&self, status: StatusCode, next: &Url, previous: &[Url]) -> ActionKind {
        panic!("minimization")
    }
}

impl Default for Policy {
    fn default() -> Policy {
        Policy::limited(10)
    }
}

enum PolicyKind {
    Custom(Box<dyn Fn(Attempt) -> Action + Send + Sync + 'static>),
    Limit(usize),
    None,
}

#[derive(Debug)]
pub(crate) enum ActionKind {
    Follow,
    Stop,
    Error(Box<dyn StdError + Send + Sync>),
}

pub(crate) fn remove_sensitive_headers(headers: &mut HeaderMap, next: &Url, previous: &[Url]) {
    panic!("minimization")
}
