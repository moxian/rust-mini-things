use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;
use std::time::Duration;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::str;
use super::decoder::Accepts;
use super::request::Request;
use super::response::Response;
use super::Body;
use crate::connect::BoxedConnectorLayer;
use crate::connect::Connector;
use crate::connect::ConnectorBuilder;
use crate::dns::gai::GaiResolver;
use crate::dns::DnsResolverWithOverrides;
use crate::dns::DynResolver;
use crate::dns::Resolve;
use crate::error;
use crate::into_url::try_uri;
use crate::redirect;
use crate::redirect::remove_sensitive_headers;
use crate::Method;
use crate::Proxy;
use crate::StatusCode;
use crate::Url;
use bytes::Bytes;
use http::header::Entry;
use http::header::HeaderMap;
use http::header::HeaderValue;
use http::header::ACCEPT;
use http::header::ACCEPT_ENCODING;
use http::header::CONTENT_ENCODING;
use http::header::CONTENT_LENGTH;
use http::header::CONTENT_TYPE;
use http::header::LOCATION;
use http::header::RANGE;
use http::header::REFERER;
use http::header::TRANSFER_ENCODING;
use http::Uri;
use hyper_util::client::legacy::connect::HttpConnector;
use tokio::time::Sleep;

type HyperResponseFuture = hyper_util::client::legacy::ResponseFuture;

#[doc = " An asynchronous `Client` to make Requests with."]
#[doc = ""]
#[doc = " The Client has various configuration values to tweak, but the defaults"]
#[doc = " are set to what is usually the most commonly desired value. To configure a"]
#[doc = " `Client`, use `Client::builder()`."]
#[doc = ""]
#[doc = " The `Client` holds a connection pool internally, so it is advised that"]
#[doc = " you create one and **reuse** it."]
#[doc = ""]
#[doc = " You do **not** have to wrap the `Client` in an [`Rc`] or [`Arc`] to **reuse** it,"]
#[doc = " because it already uses an [`Arc`] internally."]
#[doc = ""]
#[doc = " [`Rc`]: std::rc::Rc"]
pub(crate) struct Client {
    inner: Arc<ClientRef>,
}

#[doc = " A `ClientBuilder` can be used to create a `Client` with custom configuration."]
#[must_use]
pub(crate) struct ClientBuilder {
    config: Config,
}

enum HttpVersionPref {
    Http1,
    All,
}

struct Config {
    accepts: Accepts,
    headers: HeaderMap,
    connect_timeout: Option<Duration>,
    connection_verbose: bool,
    pool_idle_timeout: Option<Duration>,
    pool_max_idle_per_host: usize,
    tcp_keepalive: Option<Duration>,
    proxies: Vec<Proxy>,
    auto_sys_proxy: bool,
    redirect_policy: redirect::Policy,
    referer: bool,
    read_timeout: Option<Duration>,
    timeout: Option<Duration>,
    connector_layers: Vec<BoxedConnectorLayer>,
    http_version_pref: HttpVersionPref,
    http09_responses: bool,
    http1_title_case_headers: bool,
    http1_allow_obsolete_multiline_headers_in_responses: bool,
    http1_ignore_invalid_headers_in_responses: bool,
    http1_allow_spaces_after_header_name_in_responses: bool,
    local_address: Option<IpAddr>,
    nodelay: bool,
    hickory_dns: bool,
    error: Option<crate::Error>,
    https_only: bool,
    dns_overrides: HashMap<String, Vec<SocketAddr>>,
    dns_resolver: Option<Arc<dyn Resolve>>,
}

impl ClientBuilder {
    #[doc = " Constructs a new `ClientBuilder`."]
    #[doc = ""]
    #[doc = " This is the same as `Client::builder()`."]
    pub(crate) fn new() -> Self {
        let mut headers: HeaderMap<HeaderValue> = HeaderMap::with_capacity(2);
        headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
        ClientBuilder { config: Config {
            error: None,
            accepts: Accepts::default(),
            headers,
            connect_timeout: None,
            connection_verbose: false,
            pool_idle_timeout: Some(Duration::from_secs(90)),
            pool_max_idle_per_host: usize::MAX,
            tcp_keepalive: None,
            proxies: Vec::new(),
            auto_sys_proxy: false,
            redirect_policy: redirect::Policy::default(),
            referer: true,
            read_timeout: None,
            timeout: None,
            connector_layers: Vec::new(),
            http_version_pref: HttpVersionPref::All,
            http09_responses: false,
            http1_title_case_headers: false,
            http1_allow_obsolete_multiline_headers_in_responses: false,
            http1_ignore_invalid_headers_in_responses: false,
            http1_allow_spaces_after_header_name_in_responses: false,
            local_address: None,
            nodelay: true,
            hickory_dns: false,
            https_only: false,
            dns_overrides: HashMap::new(),
            dns_resolver: None,
        } }
    }
}

impl ClientBuilder {
    #[doc = " Returns a `Client` that uses this `ClientBuilder` configuration."]
    #[doc = ""]
    #[doc = " # Errors"]
    #[doc = ""]
    #[doc = " This method fails if a TLS backend cannot be initialized, or the resolver"]
    #[doc = " cannot load the system configuration."]
    pub(crate) fn build(self) -> crate::Result<Client> {
        let config = self.config;
        if let Some(err) = config.error {
            return Err(err);
        }
        let mut proxies = config.proxies;
        let proxies = Arc::new(proxies);
        let mut connector_builder = {
            let mut resolver: Arc<dyn Resolve> = match config.hickory_dns {
                false => Arc::new(GaiResolver::new()),
                #[cfg(not(feature = "hickory-dns"))]
                true => {
                    ::core::panicking::panic_fmt(
                        format_args!(
                            "internal error: entered unreachable code: {0}",
                            format_args!("hickory-dns shouldn\'t be enabled unless the feature is"),
                        ),
                    );
                },
            };
            if let Some(dns_resolver) = config.dns_resolver {
                resolver = dns_resolver;
            }
            if !config.dns_overrides.is_empty() {
                resolver = Arc::new(DnsResolverWithOverrides::new(resolver, config.dns_overrides));
            }
            let mut http = HttpConnector::new_with_resolver(DynResolver::new(resolver.clone()));
            http.set_connect_timeout(config.connect_timeout);
            #[cfg(not(feature = "__tls"))]
            ConnectorBuilder::new(http, proxies.clone(), config.local_address, config.nodelay)
        };
        connector_builder.set_timeout(config.connect_timeout);
        connector_builder.set_verbose(config.connection_verbose);
        connector_builder.set_keepalive(config.tcp_keepalive);
        let mut builder = hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new());
        builder.timer(hyper_util::rt::TokioTimer::new());
        builder.pool_timer(hyper_util::rt::TokioTimer::new());
        builder.pool_idle_timeout(config.pool_idle_timeout);
        builder.pool_max_idle_per_host(config.pool_max_idle_per_host);
        if config.http09_responses {
            builder.http09_responses(true);
        }
        if config.http1_title_case_headers {
            builder.http1_title_case_headers(true);
        }
        if config.http1_allow_obsolete_multiline_headers_in_responses {
            builder.http1_allow_obsolete_multiline_headers_in_responses(true);
        }
        if config.http1_ignore_invalid_headers_in_responses {
            builder.http1_ignore_invalid_headers_in_responses(true);
        }
        if config.http1_allow_spaces_after_header_name_in_responses {
            builder.http1_allow_spaces_after_header_name_in_responses(true);
        }
        let proxies_maybe_http_auth = proxies.iter().any(|p| p.maybe_has_http_auth());
        Ok(Client { inner: Arc::new(ClientRef {
            accepts: config.accepts,
            hyper: builder.build(connector_builder.build(config.connector_layers)),
            headers: config.headers,
            redirect_policy: config.redirect_policy,
            referer: config.referer,
            read_timeout: config.read_timeout,
            request_timeout: config.timeout,
            proxies,
            proxies_maybe_http_auth,
            https_only: config.https_only,
        }) })
    }
}

type HyperClient = hyper_util::client::legacy::Client<Connector, super::Body>;

impl Client {
    #[doc = " Executes a `Request`."]
    #[doc = ""]
    #[doc = " A `Request` can be built manually with `Request::new()` or obtained"]
    #[doc = " from a RequestBuilder with `RequestBuilder::build()`."]
    #[doc = ""]
    #[doc = " You should prefer to use the `RequestBuilder` and"]
    #[doc = " `RequestBuilder::send()`."]
    #[doc = ""]
    #[doc = " # Errors"]
    #[doc = ""]
    #[doc = " This method fails if there was an error while sending request,"]
    #[doc = " redirect loop was detected or redirect limit was exhausted."]
    pub(crate) fn execute(&self, request: Request) -> impl Future<Output = Result<Response, crate::Error>> {
        self.execute_request(request)
    }

    pub(super) fn execute_request(&self, req: Request) -> Pending {
        let (method, url, mut headers, body, timeout, version) = req.pieces();
        if url.scheme() != "http" && url.scheme() != "https" {
            return Pending::new_err(error::url_bad_scheme(url));
        }
        if self.inner.https_only && url.scheme() != "https" {
            return Pending::new_err(error::url_bad_scheme(url));
        }
        for (key, value) in &self.inner.headers {
            if let Entry::Vacant(entry) = headers.entry(key) {
                entry.insert(value.clone());
            }
        }
        let accept_encoding = self.inner.accepts.as_str();
        if let Some(accept_encoding) = accept_encoding {
            if !headers.contains_key(ACCEPT_ENCODING) && !headers.contains_key(RANGE) {
                headers.insert(ACCEPT_ENCODING, HeaderValue::from_static(accept_encoding));
            }
        }
        let uri = match try_uri(&url) {
            Ok(uri) => uri,
            _ => return Pending::new_err(error::url_invalid_uri(url)),
        };
        let (reusable, body) = match body {
            Some(body) => {
                let (reusable, body) = body.try_reuse();
                (Some(reusable), body)
            },
            None => (None, Body::empty()),
        };
        self.proxy_auth(&uri, &mut headers);
        let builder = hyper::Request::builder().method(method.clone()).uri(uri).version(version);
        let in_flight = match version {
            _ => {
                let mut req = builder.body(body).expect("valid request parts");
                *req.headers_mut() = headers.clone();
                ResponseFuture::Default(self.inner.hyper.request(req))
            },
        };
        let total_timeout = timeout.or(self.inner.request_timeout).map(tokio::time::sleep).map(Box::pin);
        let read_timeout_fut = self.inner.read_timeout.map(tokio::time::sleep).map(Box::pin);
        Pending { inner: PendingInner::Request(PendingRequest {
            method,
            url,
            headers,
            body: reusable,
            urls: Vec::new(),
            retry_count: 0,
            client: self.inner.clone(),
            in_flight,
            total_timeout,
            read_timeout_fut,
            read_timeout: self.inner.read_timeout,
        }) }
    }

    fn proxy_auth(&self, dst: &Uri, headers: &mut HeaderMap) { }
}

struct ClientRef {
    accepts: Accepts,
    headers: HeaderMap,
    hyper: HyperClient,
    redirect_policy: redirect::Policy,
    referer: bool,
    request_timeout: Option<Duration>,
    read_timeout: Option<Duration>,
    proxies: Arc<Vec<Proxy>>,
    proxies_maybe_http_auth: bool,
    https_only: bool,
}

pub(crate) struct Pending {
    inner: PendingInner,
}

#[doc(hidden)]
#[allow(
    dead_code,
    single_use_lifetimes,
    clippy::unknown_clippy_lints,
    clippy::absolute_paths,
    clippy::min_ident_chars,
    clippy::mut_mut,
    clippy::redundant_pub_crate,
    clippy::ref_option_ref,
    clippy::single_char_lifetime_names,
    clippy::type_repetition_in_bounds
)]
pub(crate) struct Projection<'__pin>
where
    Pending: '__pin {
    inner: ::pin_project_lite::__private::Pin<&'__pin mut (PendingInner)>,
}

impl Pending {
    #[doc(hidden)]
    #[inline]
    pub(crate) fn project<'__pin>(self: ::pin_project_lite::__private::Pin<&'__pin mut Self>) -> Projection<'__pin> {
        unsafe {
            let Self { inner } = self.get_unchecked_mut();
            Projection { inner: ::pin_project_lite::__private::Pin::new_unchecked(inner) }
        }
    }
}

enum PendingInner {
    Request(PendingRequest),
    Error(Option<crate::Error>),
}

struct PendingRequest {
    method: Method,
    url: Url,
    headers: HeaderMap,
    body: Option<Option<Bytes>>,
    urls: Vec<Url>,
    retry_count: usize,
    client: Arc<ClientRef>,
    in_flight: ResponseFuture,
    total_timeout: Option<Pin<Box<Sleep>>>,
    read_timeout_fut: Option<Pin<Box<Sleep>>>,
    read_timeout: Option<Duration>,
}

#[doc(hidden)]
#[allow(
    dead_code,
    single_use_lifetimes,
    clippy::unknown_clippy_lints,
    clippy::absolute_paths,
    clippy::min_ident_chars,
    clippy::mut_mut,
    clippy::redundant_pub_crate,
    clippy::ref_option_ref,
    clippy::single_char_lifetime_names,
    clippy::type_repetition_in_bounds
)]
struct Projection2<'__pin>
where
    PendingRequest: '__pin {
    method: &'__pin mut (Method),
    url: &'__pin mut (Url),
    headers: &'__pin mut (HeaderMap),
    body: &'__pin mut (Option<Option<Bytes>>),
    urls: &'__pin mut (Vec<Url>),
    retry_count: &'__pin mut (usize),
    client: &'__pin mut (Arc<ClientRef>),
    in_flight: ::pin_project_lite::__private::Pin<&'__pin mut (ResponseFuture)>,
    total_timeout: ::pin_project_lite::__private::Pin<&'__pin mut (Option<Pin<Box<Sleep>>>)>,
    read_timeout_fut: ::pin_project_lite::__private::Pin<&'__pin mut (Option<Pin<Box<Sleep>>>)>,
    read_timeout: &'__pin mut (Option<Duration>),
}

impl PendingRequest {
    #[doc(hidden)]
    #[inline]
    fn project<'__pin>(self: ::pin_project_lite::__private::Pin<&'__pin mut Self>) -> Projection2<'__pin> {
        unsafe {
            let Self {
                method,
                url,
                headers,
                body,
                urls,
                retry_count,
                client,
                in_flight,
                total_timeout,
                read_timeout_fut,
                read_timeout,
            } =
                self.get_unchecked_mut();
            Projection2 {
                method: method,
                url: url,
                headers: headers,
                body: body,
                urls: urls,
                retry_count: retry_count,
                client: client,
                in_flight: ::pin_project_lite::__private::Pin::new_unchecked(in_flight),
                total_timeout: ::pin_project_lite::__private::Pin::new_unchecked(total_timeout),
                read_timeout_fut: ::pin_project_lite::__private::Pin::new_unchecked(read_timeout_fut),
                read_timeout: read_timeout,
            }
        }
    }
}

enum ResponseFuture {
    Default(HyperResponseFuture),
}

impl PendingRequest {
    fn in_flight(self: Pin<&mut Self>) -> Pin<&mut ResponseFuture> {
        self.project().in_flight
    }

    fn total_timeout(self: Pin<&mut Self>) -> Pin<&mut Option<Pin<Box<Sleep>>>> {
        self.project().total_timeout
    }

    fn read_timeout(self: Pin<&mut Self>) -> Pin<&mut Option<Pin<Box<Sleep>>>> {
        self.project().read_timeout_fut
    }

    fn urls(self: Pin<&mut Self>) -> &mut Vec<Url> {
        panic!("minimization")
    }

    fn headers(self: Pin<&mut Self>) -> &mut HeaderMap {
        panic!("minimization")
    }
}

impl Pending {
    pub(super) fn new_err(err: crate::Error) -> Pending {
        panic!("minimization")
    }

    fn inner(self: Pin<&mut Self>) -> Pin<&mut PendingInner> {
        self.project().inner
    }
}

impl Future for Pending {
    type Output = Result<Response, crate::Error>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let inner = self.inner();
        match inner.get_mut() {
            PendingInner::Request(ref mut req) => Pin::new(req).poll(cx),
            PendingInner::Error(ref mut err) => {
                Poll::Ready(Err(err.take().expect("Pending error polled more than once")))
            },
        }
    }
}

impl Future for PendingRequest {
    type Output = Result<Response, crate::Error>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(delay) = self.as_mut().total_timeout().as_mut().as_pin_mut() {
            if let Poll::Ready(()) = delay.poll(cx) {
                return Poll::Ready(Err(crate::error::request(crate::error::TimedOut).with_url(self.url.clone())));
            }
        }
        if let Some(delay) = self.as_mut().read_timeout().as_mut().as_pin_mut() {
            if let Poll::Ready(()) = delay.poll(cx) {
                return Poll::Ready(Err(crate::error::request(crate::error::TimedOut).with_url(self.url.clone())));
            }
        }
        loop {
            let res = match self.as_mut().in_flight().get_mut() {
                ResponseFuture::Default(r) => {
                    match Pin::new(r).poll(cx) {
                        Poll::Ready(Err(e)) => {
                            return Poll::Ready(Err(crate::error::request(e).with_url(self.url.clone())));
                        },
                        Poll::Ready(Ok(res)) => res.map(super::body::boxed),
                        Poll::Pending => return Poll::Pending,
                    }
                },
            };
            let should_redirect = match res.status() {
                StatusCode::MOVED_PERMANENTLY | StatusCode::FOUND | StatusCode::SEE_OTHER => {
                    self.body = None;
                    for header in &[TRANSFER_ENCODING, CONTENT_ENCODING, CONTENT_TYPE, CONTENT_LENGTH] {
                        self.headers.remove(header);
                    }
                    match self.method {
                        Method::GET | Method::HEAD => { },
                        _ => {
                            self.method = Method::GET;
                        },
                    }
                    true
                },
                StatusCode::TEMPORARY_REDIRECT | StatusCode::PERMANENT_REDIRECT => {
                    match self.body {
                        Some(Some(_)) | None => true,
                        Some(None) => false,
                    }
                },
                _ => false,
            };
            if should_redirect {
                let loc = res.headers().get(LOCATION).and_then(|val| {
                    let loc = (|| -> Option<Url> {
                        self.url.join(str::from_utf8(val.as_bytes()).ok()?).ok()
                    })();
                    let loc = loc.and_then(|url| {
                        if try_uri(&url).is_ok() {
                            Some(url)
                        } else {
                            None
                        }
                    });
                    if loc.is_none() {
                        { };
                    }
                    loc
                });
                if let Some(loc) = loc {
                    if self.client.referer {
                        if let Some(referer) = make_referer(&loc, &self.url) {
                            self.headers.insert(REFERER, referer);
                        }
                    }
                    let url = self.url.clone();
                    self.as_mut().urls().push(url);
                    let action = self.client.redirect_policy.check(res.status(), &loc, &self.urls);
                    match action {
                        redirect::ActionKind::Follow => {
                            { };
                            if loc.scheme() != "http" && loc.scheme() != "https" {
                                return Poll::Ready(Err(error::url_bad_scheme(loc)));
                            }
                            if self.client.https_only && loc.scheme() != "https" {
                                return Poll::Ready(Err(error::redirect(error::url_bad_scheme(loc.clone()), loc)));
                            }
                            self.url = loc;
                            let mut headers = std::mem::replace(self.as_mut().headers(), HeaderMap::new());
                            remove_sensitive_headers(&mut headers, &self.url, &self.urls);
                            let uri = try_uri(&self.url)?;
                            let body = match self.body {
                                Some(Some(ref body)) => Body::reusable(body.clone()),
                                _ => Body::empty(),
                            };
                            *self.as_mut().in_flight().get_mut() = match *self.as_mut().in_flight().as_ref() {
                                _ => {
                                    let mut req =
                                        hyper::Request::builder()
                                            .method(self.method.clone())
                                            .uri(uri.clone())
                                            .body(body)
                                            .expect("valid request parts");
                                    *req.headers_mut() = headers.clone();
                                    std::mem::swap(self.as_mut().headers(), &mut headers);
                                    ResponseFuture::Default(self.client.hyper.request(req))
                                },
                            };
                            continue;
                        },
                        redirect::ActionKind::Stop => {
                            { };
                        },
                        redirect::ActionKind::Error(err) => {
                            return Poll::Ready(Err(crate::error::redirect(err, self.url.clone())));
                        },
                    }
                }
            }
            let res =
                Response::new(
                    res,
                    self.url.clone(),
                    self.client.accepts,
                    self.total_timeout.take(),
                    self.read_timeout,
                );
            return Poll::Ready(Ok(res));
        }
    }
}

fn make_referer(next: &Url, previous: &Url) -> Option<HeaderValue> {
    panic!("minimization")
}
