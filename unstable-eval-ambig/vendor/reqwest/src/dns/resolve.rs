use hyper_util::client::legacy::connect::dns::Name as HyperName;
use tower_service::Service;
use std::collections::HashMap;
use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;
use crate::error::BoxError;

#[doc = " Alias for an `Iterator` trait object over `SocketAddr`."]
pub(crate) type Addrs = Box<dyn Iterator<Item = SocketAddr> + Send>;
#[doc = " Alias for the `Future` type returned by a DNS resolver."]
pub(crate) type Resolving = Pin<Box<dyn Future<Output = Result<Addrs, BoxError>> + Send>>;

#[doc = " Trait for customizing DNS resolution in reqwest."]
pub(crate) trait Resolve: Send + Sync {
    #[doc = " Performs DNS resolution on a `Name`."]
    #[doc = " The return type is a future containing an iterator of `SocketAddr`."]
    #[doc = ""]
    #[doc = " It differs from `tower_service::Service<Name>` in several ways:"]
    #[doc = "  * It is assumed that `resolve` will always be ready to poll."]
    #[doc = "  * It does not need a mutable reference to `self`."]
    #[doc = "  * Since trait objects cannot make use of associated types, it requires"]
    #[doc = "    wrapping the returned `Future` and its contained `Iterator` with `Box`."]
    #[doc = ""]
    #[doc = " Explicitly specified port in the URL will override any port in the resolved `SocketAddr`s."]
    #[doc = " Otherwise, port `0` will be replaced by the conventional port for the given scheme (e.g. 80 for http)."]
    fn resolve(&self, name: Name) -> Resolving;
}

#[doc = " A name that must be resolved to addresses."]
#[derive(Debug)]
pub(crate) struct Name();

#[derive(Clone)]
pub(crate) struct DynResolver {
    resolver: Arc<dyn Resolve>,
}

impl DynResolver {
    pub(crate) fn new(resolver: Arc<dyn Resolve>) -> Self {
        Self { resolver }
    }
}

impl Service<HyperName> for DynResolver {
    type Response = Addrs;
    type Error = BoxError;
    type Future = Resolving;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        panic!("minimization")
    }

    fn call(&mut self, name: HyperName) -> Self::Future {
        panic!("minimization")
    }
}

pub(crate) struct DnsResolverWithOverrides {}

impl DnsResolverWithOverrides {
    pub(crate) fn new(dns_resolver: Arc<dyn Resolve>, overrides: HashMap<String, Vec<SocketAddr>>) -> Self {
        panic!("minimization")
    }
}

impl Resolve for DnsResolverWithOverrides {
    fn resolve(&self, name: Name) -> Resolving {
        panic!("minimization")
    }
}
