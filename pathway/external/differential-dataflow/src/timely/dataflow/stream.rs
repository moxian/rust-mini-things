use super::Scope;
use super::channels::TeeHelper;

#[derive(Clone)]
pub(crate) struct StreamCore<S: Scope, D> {
    scope: S,
    ports: TeeHelper<S::Timestamp, D>,
}

pub(crate) type Stream<S, D> = StreamCore<S, Vec<D>>;

impl<S: Scope, D> StreamCore<S, D> {
    pub(crate) fn scope(&self) -> S {
        self.scope.clone()
    }
}
