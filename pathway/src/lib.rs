use differential_dataflow::timely::dataflow::Scope;
use differential_dataflow::timely::progress::Timestamp;

pub(crate) trait MaybeTotalScope: Scope<Timestamp = Self::MaybeTotalTimestamp> {
    type MaybeTotalTimestamp: Timestamp;
}

use differential_dataflow::timely::dataflow::scopes::Child;
use differential_dataflow::timely::progress::timestamp::Refines;
use differential_dataflow::Collection;
use std::marker::PhantomData;

struct ImportedColumn<I> {
    // outer: PhantomData<*mut O>,
    inner: PhantomData<*mut I>,
}

fn produce_collection<S: MaybeTotalScope>() -> Collection<S, ()> {
    loop {}
}

impl<'c, S: MaybeTotalScope, T> ImportedColumn<Child<'c, S, T>>
where
    T: Refines<S::MaybeTotalTimestamp>,
    Child<'c, S, T>: MaybeTotalScope,
{
    fn create(inner: Child<'c, S, T>) -> () {
        let _new_values = produce_collection().enter(&inner);
        loop {}
    }
}
