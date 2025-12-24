use crate::timely::progress::Timestamp;
use crate::timely::worker::AsWorker;


    use std::cell::RefCell;

    use crate::timely::progress::SubgraphBuilder;
    use crate::timely::progress::timestamp::Refines;


    pub struct Child<'a, G, T>
    where
        G: ScopeParent,
        T: Timestamp {
        pub(crate) subgraph: &'a RefCell<SubgraphBuilder<G::Timestamp, T>>,
    }

    impl<'a, G, T> AsWorker for Child<'a, G, T>
    where
        G: ScopeParent,
        T: Timestamp + Refines<G::Timestamp> { }

    impl<'a, G, T> ScopeParent for Child<'a, G, T>
    where
        G: ScopeParent,
        T: Timestamp + Refines<G::Timestamp> {
        type Timestamp = T;
    }

    impl<'a, G, T> Scope for Child<'a, G, T>
    where
        G: ScopeParent,
        T: Timestamp + Refines<G::Timestamp> { }

    impl<'a, G, T> Clone for Child<'a, G, T>
    where
        G: ScopeParent,
        T: Timestamp + Refines<G::Timestamp> {
        fn clone(&self) -> Self {
            loop { }
        }
    }



pub trait ScopeParent: AsWorker + Clone {
    type Timestamp: Timestamp;
}

pub trait Scope: ScopeParent { }
