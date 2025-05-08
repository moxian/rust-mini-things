use hyper_util::client::legacy::connect::dns::GaiResolver as HyperGaiResolver;
use crate::dns::Name;
use crate::dns::Resolve;
use crate::dns::Resolving;

#[derive(Debug)]
pub(crate) struct GaiResolver(HyperGaiResolver);

impl GaiResolver {
    pub(crate) fn new() -> Self {
        Self(HyperGaiResolver::new())
    }
}

impl Resolve for GaiResolver {
    fn resolve(&self, name: Name) -> Resolving {
        panic!("minimization")
    }
}
