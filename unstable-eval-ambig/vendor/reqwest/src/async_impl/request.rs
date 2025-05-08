use std::time::Duration;
use super::body::Body;
use crate::header::HeaderMap;
use crate::Method;
use crate::Url;
use http::Version;

#[doc = " A request which can be executed with `Client::execute()`."]
pub(crate) struct Request {
    method: Method,
    url: Url,
    headers: HeaderMap,
    body: Option<Body>,
    timeout: Option<Duration>,
    version: Version,
}

impl Request {
    #[doc = " Constructs a new request."]
    #[inline]
    pub(crate) fn new(method: Method, url: Url) -> Self {
        Request {
            method,
            url,
            headers: HeaderMap::new(),
            body: None,
            timeout: None,
            version: Version::default(),
        }
    }

    #[doc = " Get the url."]
    #[inline]
    pub(crate) fn url(&self) -> &Url {
        &self.url
    }

    #[doc = " Get a mutable reference to the url."]
    #[inline]
    pub(crate) fn url_mut(&mut self) -> &mut Url {
        &mut self.url
    }

    #[doc = " Get a mutable reference to the headers."]
    #[inline]
    pub(crate) fn headers_mut(&mut self) -> &mut HeaderMap {
        panic!("minimization")
    }

    #[doc = " Get a mutable reference to the body."]
    #[inline]
    pub(crate) fn body_mut(&mut self) -> &mut Option<Body> {
        panic!("minimization")
    }

    #[doc = " Get the timeout."]
    #[inline]
    pub(crate) fn timeout(&self) -> Option<&Duration> {
        self.timeout.as_ref()
    }

    pub(super) fn pieces(self) -> (Method, Url, HeaderMap, Option<Body>, Option<Duration>, Version) {
        (self.method, self.url, self.headers, self.body, self.timeout, self.version)
    }
}

#[doc = " Check the request URL for a \"username:password\" type authority, and if"]
#[doc = " found, remove it from the URL and return it."]
pub(crate) fn extract_authority(url: &mut Url) -> Option<(String, Option<String>)> {
    use percent_encoding::percent_decode;

    if url.has_authority() {
        let username: String = percent_decode(url.username().as_bytes()).decode_utf8().ok()?.into();
        let password = url.password().and_then(|pass| {
            percent_decode(pass.as_bytes()).decode_utf8().ok().map(String::from)
        });
        if !username.is_empty() || password.is_some() {
            url.set_username("").expect("has_authority means set_username shouldn't fail");
            url.set_password(None).expect("has_authority means set_password shouldn't fail");
            return Some((username, password));
        }
    }
    None
}
