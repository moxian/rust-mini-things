#![doc = " DNS resolution"]

pub(crate) use resolve::Name;
pub(crate) use resolve::Resolve;
pub(crate) use resolve::Resolving;
pub(crate) use resolve::DnsResolverWithOverrides;
pub(crate) use resolve::DynResolver;

pub(crate) mod gai;
pub(crate) mod resolve;
