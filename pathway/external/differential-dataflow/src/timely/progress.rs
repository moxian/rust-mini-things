pub(crate) use self::change_batch::ChangeBatch;
pub(crate) use self::subgraph::SubgraphBuilder;
pub use self::timestamp::Timestamp;

pub(crate) mod change_batch {
    pub(crate) struct ChangeBatch<T> {
        updates: Vec<(T, i64)>,
        clean: usize,
    }

    impl<T> ChangeBatch<T> {
        pub(crate) fn new() -> ChangeBatch<T> {
            ChangeBatch {
                updates: Vec::new(),
                clean: 0,
            }
        }
    }

    impl<T> ChangeBatch<T>
    where
        T: Ord { }
}

pub(crate) mod frontier {
    use crate::timely::progress::ChangeBatch;

    pub(crate) struct MutableAntichain<T> {
        updates: ChangeBatch<T>,
    }
}

pub mod timestamp {
    use crate::timely::order::PartialOrder;
    use std::any::Any;
    use std::fmt::Debug;

    pub trait Timestamp: Clone + Any + Ord {
        type Summary: PathSummary<Self> + 'static;
    }

    pub(crate) trait PathSummary<T>: Clone + 'static + Eq + PartialOrder + Debug + Default { }

    pub use self::refines::Refines;

    mod refines {
        use crate::timely::progress::Timestamp;

        pub trait Refines<T: Timestamp>: Timestamp { }
    }
}

pub(crate) mod subgraph {
    use crate::timely::progress::frontier::MutableAntichain;

    pub(crate) struct SubgraphBuilder<TOuter, TInner> {
        children: Vec<PerOperatorState<TInner>>,
        output_capabilities: Vec<MutableAntichain<TOuter>>,
    }

    struct PerOperatorState<T> {
        p: std::marker::PhantomData<T>,
    }
}
