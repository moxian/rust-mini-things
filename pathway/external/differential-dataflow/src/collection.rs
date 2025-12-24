use crate::timely::Data;
use crate::timely::dataflow::scopes::Child;
use crate::timely::dataflow::Scope;
use crate::timely::dataflow::Stream;
use ::difference::Semigroup;
use ::difference::Abelian;

pub struct Collection<G: Scope, D, R: Semigroup = isize> {
    pub(crate) inner: Stream<G, (D, G::Timestamp, R)>,
}

impl<G: Scope, D: Data, R: Semigroup> Collection<G, D, R>
where
    G::Timestamp: Data {
    pub fn enter<'a, T>(&self, child: &Child<'a, G, T>) -> Collection<Child<'a, G, T>, D, R>
    where
        T: Refines<<G as ScopeParent>::Timestamp> {
        self.inner.enter(child).map(|(data, time, diff)| ());
        loop { }
    }
}

use crate::timely::dataflow::scopes::ScopeParent;
use crate::timely::progress::timestamp::Refines;

impl<G: Scope, D: Data, R: Abelian> Collection<G, D, R>
where
    { }
