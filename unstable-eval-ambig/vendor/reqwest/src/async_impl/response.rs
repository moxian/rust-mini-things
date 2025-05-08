use std::pin::Pin;
use std::time::Duration;
use tokio::time::Sleep;
use url::Url;
use super::decoder::Accepts;
use crate::async_impl::body::ResponseBody;

#[doc = " A Response to a submitted `Request`."]
pub(crate) struct Response {}

impl Response {
    pub(super) fn new(
        res: hyper::Response<ResponseBody>,
        url: Url,
        accepts: Accepts,
        total_timeout: Option<Pin<Box<Sleep>>>,
        read_timeout: Option<Duration>,
    ) -> Response {
        panic!("minimization")
    }
}
