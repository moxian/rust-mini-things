use std::time::Duration;
use super::client::KeepCoreThreadAlive;
use crate::async_impl;

#[doc = " A Response to a submitted `Request`."]
pub struct Response {}

impl Response {
    pub(crate) fn new(
        res: async_impl::Response,
        timeout: Option<Duration>,
        thread: KeepCoreThreadAlive,
    ) -> Response {
        panic!("minimization")
    }
}
