use http::Uri;
use hyper::rt::Read;
use hyper::rt::ReadBufCursor;
use hyper::rt::Write;
use hyper_util::client::legacy::connect::Connected;
use hyper_util::client::legacy::connect::Connection;
use tower::util::BoxCloneSyncServiceLayer;
use tower::util::MapRequestLayer;
use tower::timeout::TimeoutLayer;
use tower::util::BoxCloneSyncService;
use tower::ServiceBuilder;
use tower_service::Service;
use std::future::Future;
use std::io;
use std::io::IoSlice;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;
use std::time::Duration;
use crate::dns::DynResolver;
use crate::error::cast_to_internal_error;
use crate::error::BoxError;
use crate::proxy::Proxy;
use crate::proxy::ProxyScheme;
use sealed::Conn;
use sealed::Unnameable;

pub(crate) type HttpConnector = hyper_util::client::legacy::connect::HttpConnector<DynResolver>;

#[derive(Clone)]
pub(crate) enum Connector {
    Simple(ConnectorService),
    WithLayers(BoxCloneSyncService<Unnameable, Conn, BoxError>),
}

impl Service<Uri> for Connector {
    type Response = Conn;
    type Error = BoxError;
    type Future = Connecting;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        match self {
            Connector::Simple(service) => service.poll_ready(cx),
            Connector::WithLayers(service) => service.poll_ready(cx),
        }
    }

    fn call(&mut self, dst: Uri) -> Self::Future {
        match self {
            Connector::Simple(service) => service.call(dst),
            Connector::WithLayers(service) => service.call(Unnameable(dst)),
        }
    }
}

pub(crate) type BoxedConnectorService = BoxCloneSyncService<Unnameable, Conn, BoxError>;
pub(crate) type BoxedConnectorLayer = BoxCloneSyncServiceLayer<BoxedConnectorService, Unnameable, Conn, BoxError>;

pub(crate) struct ConnectorBuilder {
    inner: Inner,
    proxies: Arc<Vec<Proxy>>,
    verbose: verbose::Wrapper,
    timeout: Option<Duration>,
}

impl ConnectorBuilder {
    pub(crate) fn build(self, layers: Vec<BoxedConnectorLayer>) -> Connector
    where
        {
        let mut base_service = ConnectorService {
            inner: self.inner,
            proxies: self.proxies,
            verbose: self.verbose,
            #[cfg(feature = "__tls")]
            nodelay: self.nodelay,
            #[cfg(feature = "__tls")]
            tls_info: self.tls_info,
            #[cfg(feature = "__tls")]
            user_agent: self.user_agent,
            simple_timeout: None,
        };
        if layers.is_empty() {
            base_service.simple_timeout = self.timeout;
            return Connector::Simple(base_service);
        }
        let unnameable_service =
            ServiceBuilder::new()
                .layer(MapRequestLayer::new(|request: Unnameable| request.0))
                .service(base_service);
        let mut service = BoxCloneSyncService::new(unnameable_service);
        for layer in layers {
            service = ServiceBuilder::new().layer(layer).service(service);
        }
        match self.timeout {
            Some(timeout) => {
                let service = ServiceBuilder::new().layer(TimeoutLayer::new(timeout)).service(service);
                let service =
                    ServiceBuilder::new()
                        .map_err(|error: BoxError| cast_to_internal_error(error))
                        .service(service);
                let service = BoxCloneSyncService::new(service);
                Connector::WithLayers(service)
            },
            None => {
                let service = ServiceBuilder::new().service(service);
                let service =
                    ServiceBuilder::new()
                        .map_err(|error: BoxError| cast_to_internal_error(error))
                        .service(service);
                let service = BoxCloneSyncService::new(service);
                Connector::WithLayers(service)
            },
        }
    }

    #[cfg(not(feature = "__tls"))]
    pub(crate) fn new<T>(
        mut http: HttpConnector,
        proxies: Arc<Vec<Proxy>>,
        local_addr: T,
        #[cfg(
            any(
                target_os = "android",
                target_os = "fuchsia",
                target_os = "illumos",
                target_os = "ios",
                target_os = "linux",
                target_os = "macos",
                target_os = "solaris",
                target_os = "tvos",
                target_os = "visionos",
                target_os = "watchos",
            )
        )]
        interface: Option<&str>,
        nodelay: bool,
    ) -> ConnectorBuilder
    where
        T: Into<Option<IpAddr>> {
        http.set_local_address(local_addr.into());
        #[cfg(
            any(
                target_os = "android",
                target_os = "fuchsia",
                target_os = "illumos",
                target_os = "ios",
                target_os = "linux",
                target_os = "macos",
                target_os = "solaris",
                target_os = "tvos",
                target_os = "visionos",
                target_os = "watchos",
            )
        )]
        if let Some(interface) = interface {
            http.set_interface(interface.to_owned());
        }
        http.set_nodelay(nodelay);
        ConnectorBuilder {
            inner: Inner::Http(http),
            proxies,
            verbose: verbose::OFF,
            timeout: None,
        }
    }

    pub(crate) fn set_timeout(&mut self, timeout: Option<Duration>) { }

    pub(crate) fn set_verbose(&mut self, enabled: bool) { }

    pub(crate) fn set_keepalive(&mut self, dur: Option<Duration>) { }
}

#[allow(missing_debug_implementations)]
#[derive(Clone)]
pub(crate) struct ConnectorService {
    inner: Inner,
    proxies: Arc<Vec<Proxy>>,
    verbose: verbose::Wrapper,
    #[doc = " When there is a single timeout layer and no other layers,"]
    #[doc = " we embed it directly inside our base Service::call()."]
    #[doc = " This lets us avoid an extra `Box::pin` indirection layer"]
    #[doc = " since `tokio::time::Timeout` is `Unpin`"]
    simple_timeout: Option<Duration>,
}

#[derive(Clone)]
enum Inner {
    #[cfg(not(feature = "__tls"))]
    Http(HttpConnector),
    #[cfg(feature = "default-tls")]
    DefaultTls(HttpConnector),
    #[cfg(feature = "__rustls")]
    RustlsTls {},
}

impl ConnectorService {
    async fn connect_with_maybe_proxy(self, dst: Uri, is_proxy: bool) -> Result<Conn, BoxError> {
        match self.inner {
            #[cfg(not(feature = "__tls"))]
            Inner::Http(mut http) => {
                let io = http.call(dst).await?;
                Ok(Conn {
                    inner: self.verbose.wrap(io),
                    is_proxy,
                    tls_info: false,
                })
            },
            #[cfg(feature = "default-tls")]
            Inner::DefaultTls(http, tls) => {
                let mut http = http.clone();
                if !self.nodelay && (dst.scheme() == Some(&Scheme::HTTPS)) {
                    http.set_nodelay(true);
                }
                let tls_connector = tokio_native_tls::TlsConnector::from(tls.clone());
                let mut http = hyper_tls::HttpsConnector::from((http, tls_connector));
                let io = http.call(dst).await?;
                if let hyper_tls::MaybeHttpsStream::Https(stream) = io {
                    if !self.nodelay {
                        stream.inner().get_ref().get_ref().get_ref().inner().inner().set_nodelay(false)?;
                    }
                    Ok(Conn {
                        inner: self.verbose.wrap(NativeTlsConn { inner: stream }),
                        is_proxy,
                        tls_info: self.tls_info,
                    })
                } else {
                    Ok(Conn {
                        inner: self.verbose.wrap(io),
                        is_proxy,
                        tls_info: false,
                    })
                }
            },
            #[cfg(feature = "__rustls")]
            Inner::RustlsTls { http, tls, .. } => {
                let mut http = http.clone();
                if !self.nodelay && (dst.scheme() == Some(&Scheme::HTTPS)) {
                    http.set_nodelay(true);
                }
                let mut http = hyper_rustls::HttpsConnector::from((http, tls.clone()));
                let io = http.call(dst).await?;
                if let hyper_rustls::MaybeHttpsStream::Https(stream) = io {
                    if !self.nodelay {
                        let (io, _) = stream.inner().get_ref();
                        io.inner().inner().set_nodelay(false)?;
                    }
                    Ok(Conn {
                        inner: self.verbose.wrap(RustlsTlsConn { inner: stream }),
                        is_proxy,
                        tls_info: self.tls_info,
                    })
                } else {
                    Ok(Conn {
                        inner: self.verbose.wrap(io),
                        is_proxy,
                        tls_info: false,
                    })
                }
            },
        }
    }

    async fn connect_via_proxy(self, dst: Uri, proxy_scheme: ProxyScheme) -> Result<Conn, BoxError> {
        panic!("minimization")
    }
}

async fn with_timeout<T, F>(f: F, timeout: Option<Duration>) -> Result<T, BoxError>
where
    F: Future<Output = Result<T, BoxError>> {
    if let Some(to) = timeout {
        match tokio::time::timeout(to, f).await {
            Err(_elapsed) => Err(Box::new(crate::error::TimedOut) as BoxError),
            Ok(Ok(try_res)) => Ok(try_res),
            Ok(Err(e)) => Err(e),
        }
    } else {
        f.await
    }
}

impl Service<Uri> for ConnectorService {
    type Response = Conn;
    type Error = BoxError;
    type Future = Connecting;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, dst: Uri) -> Self::Future {
        log::debug!("starting new connection: {dst:?}");
        let timeout = self.simple_timeout;
        for prox in self.proxies.iter() {
            if let Some(proxy_scheme) = prox.intercept(&dst) {
                return Box::pin(with_timeout(self.clone().connect_via_proxy(dst, proxy_scheme), timeout));
            }
        }
        Box::pin(with_timeout(self.clone().connect_with_maybe_proxy(dst, false), timeout))
    }
}

pub(crate) trait AsyncConn: Read + Write + Connection + Send + Sync + Unpin + 'static { }

impl<T: Read + Write + Connection + Send + Sync + Unpin + 'static> AsyncConn for T { }

#[cfg(feature = "__tls")]
trait AsyncConnWithInfo: AsyncConn + TlsInfoFactory { }

#[cfg(not(feature = "__tls"))]
trait AsyncConnWithInfo: AsyncConn { }

#[cfg(feature = "__tls")]
impl<T: AsyncConn + TlsInfoFactory> AsyncConnWithInfo for T { }

#[cfg(not(feature = "__tls"))]
impl<T: AsyncConn> AsyncConnWithInfo for T { }

type BoxConn = Box<dyn AsyncConnWithInfo>;

pub(crate) mod sealed {
    use super::*;

    pub(crate) struct Unnameable(pub(super) Uri);

    #[doc = " Note: the `is_proxy` member means *is plain text HTTP proxy*."]
    #[doc = " This tells hyper whether the URI should be written in"]
    #[doc = " * origin-form (`GET /just/a/path HTTP/1.1`), when `is_proxy == false`, or"]
    #[doc = " * absolute-form (`GET http://foo.bar/and/a/path HTTP/1.1`), otherwise."]
    #[allow(missing_debug_implementations)]
    pub(crate) struct Conn {
        pub(super) inner: BoxConn,
        pub(super) is_proxy: bool,
        pub(super) tls_info: bool,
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
        Conn: '__pin {
        pub(super) inner: ::pin_project_lite::__private::Pin<&'__pin mut (BoxConn)>,
        pub(super) is_proxy: &'__pin mut (bool),
        pub(super) tls_info: &'__pin mut (bool),
    }

    impl Conn {
        #[doc(hidden)]
        #[inline]
        pub(crate) fn project<'__pin>(self: ::pin_project_lite::__private::Pin<&'__pin mut Self>) -> Projection<'__pin> {
            unsafe {
                let Self { inner, is_proxy, tls_info } = self.get_unchecked_mut();
                Projection {
                    inner: ::pin_project_lite::__private::Pin::new_unchecked(inner),
                    is_proxy: is_proxy,
                    tls_info: tls_info,
                }
            }
        }
    }

    impl Connection for Conn {
        fn connected(&self) -> Connected {
            let connected = self.inner.connected().proxy(self.is_proxy);
            #[cfg(not(feature = "__tls"))]
            connected
        }
    }

    impl Read for Conn {
        fn poll_read(self: Pin<&mut Self>, cx: &mut Context, buf: ReadBufCursor<'_>) -> Poll<io::Result<()>> {
            let this = self.project();
            Read::poll_read(this.inner, cx, buf)
        }
    }

    impl Write for Conn {
        fn poll_write(self: Pin<&mut Self>, cx: &mut Context, buf: &[u8]) -> Poll<Result<usize, io::Error>> {
            panic!("minimization")
        }

        fn poll_write_vectored(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            bufs: &[IoSlice<'_>],
        ) -> Poll<Result<usize, io::Error>> {
            let this = self.project();
            Write::poll_write_vectored(this.inner, cx, bufs)
        }

        fn is_write_vectored(&self) -> bool {
            self.inner.is_write_vectored()
        }

        fn poll_flush(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), io::Error>> {
            let this = self.project();
            Write::poll_flush(this.inner, cx)
        }

        fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), io::Error>> {
            panic!("minimization")
        }
    }
}

pub(crate) type Connecting = Pin<Box<dyn Future<Output = Result<Conn, BoxError>> + Send>>;

mod verbose {
    pub(super) const OFF: Wrapper = Wrapper(false);

    #[derive(Clone, Copy)]
    pub(super) struct Wrapper(pub(super) bool);

    impl Wrapper {
        pub(super) fn wrap<T: super::AsyncConnWithInfo>(&self, conn: T) -> super::BoxConn {
            Box::new(conn)
        }
    }
}
