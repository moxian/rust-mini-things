use std::future::Future;
use crate::async_impl;

#[doc = " The body of a `Request`."]
#[doc = ""]
#[doc = " In most cases, this is not needed directly, as the"]
#[doc = " [`RequestBuilder.body`][builder] method uses `Into<Body>`, which allows"]
#[doc = " passing many things (like a string or vector of bytes)."]
#[doc = ""]
#[doc = " [builder]: ./struct.RequestBuilder.html#method.body"]
#[derive(Debug)]
pub(crate) struct Body {}

impl Body {
    pub(crate) fn into_async(self) -> (Option<Sender>, async_impl::Body, Option<u64>) {
        panic!("minimization")
    }
}

pub(crate) struct Sender {}

async fn send_future(sender: Sender) -> Result<(), crate::Error> {
    panic!("minimization")
}

impl Sender {
    pub(crate) fn send(self) -> impl Future<Output = Result<(), crate::Error>> {
        send_future(self)
    }
}
