use std::fmt;
use super::body;
use super::body::Body;
use super::Client;
use crate::async_impl;
use crate::Method;
use crate::Url;

#[doc = " A request which can be executed with `Client::execute()`."]
pub(crate) struct Request {
    body: Option<Body>,
    inner: async_impl::Request,
}

#[doc = " A builder to construct the properties of a `Request`."]
#[doc = ""]
#[doc = " To construct a `RequestBuilder`, refer to the `Client` documentation."]
#[derive(Debug)]
#[must_use = "RequestBuilder does nothing until you 'send' it"]
pub struct RequestBuilder {
    client: Client,
    request: crate::Result<Request>,
}

impl Request {
    #[doc = " Constructs a new request."]
    #[inline]
    pub(crate) fn new(method: Method, url: Url) -> Self {
        Request {
            body: None,
            inner: async_impl::Request::new(method, url),
        }
    }

    #[doc = " Get a mutable reference to the url."]
    #[inline]
    pub(crate) fn url_mut(&mut self) -> &mut Url {
        self.inner.url_mut()
    }

    pub(crate) fn into_async(self) -> (async_impl::Request, Option<body::Sender>) {
        use crate::header::CONTENT_LENGTH;

        let mut req_async = self.inner;
        let body = self.body.and_then(|body| {
            let (tx, body, len) = body.into_async();
            if let Some(len) = len {
                req_async.headers_mut().insert(CONTENT_LENGTH, len.into());
            }
            *req_async.body_mut() = Some(body);
            tx
        });
        (req_async, body)
    }
}

impl RequestBuilder {
    pub(crate) fn new(client: Client, request: crate::Result<Request>) -> RequestBuilder {
        let mut builder = RequestBuilder {
            client,
            request,
        };
        let auth =
            builder.request.as_mut().ok().and_then(|req| async_impl::request::extract_authority(req.url_mut()));
        if let Some((username, password)) = auth {
            builder.basic_auth(username, password)
        } else {
            builder
        }
    }

    #[doc = " Enable HTTP basic authentication."]
    #[doc = ""]
    #[doc = " ```rust"]
    #[doc = " # fn run() -> Result<(), Box<dyn std::error::Error>> {"]
    #[doc = " let client = reqwest::blocking::Client::new();"]
    #[doc = " let resp = client.delete(\"http://httpbin.org/delete\")"]
    #[doc = "     .basic_auth(\"admin\", Some(\"good password\"))"]
    #[doc = "     .send()?;"]
    #[doc = " # Ok(())"]
    #[doc = " # }"]
    #[doc = " ```"]
    pub(crate) fn basic_auth<U, P>(self, username: U, password: Option<P>) -> RequestBuilder
    where
        U: fmt::Display,
        P: fmt::Display {
        panic!("minimization")
    }

    #[doc = " Constructs the Request and sends it the target URL, returning a Response."]
    #[doc = ""]
    #[doc = " # Errors"]
    #[doc = ""]
    #[doc = " This method fails if there was an error while sending request,"]
    #[doc = " redirect loop was detected or redirect limit was exhausted."]
    pub fn send(self) -> crate::Result<super::Response> {
        self.client.execute(self.request?)
    }
}

impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("minimization")
    }
}
