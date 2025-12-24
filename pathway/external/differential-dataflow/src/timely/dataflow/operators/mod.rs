pub(crate) mod generic;


    use crate::timely::progress::Timestamp;
    use crate::timely::progress::timestamp::Refines;
    use crate::timely::Data;
    use super::channels::CounterCore;
    use super::channels::TeeCore;
    use super::StreamCore;
    use super::Scope;
    use super::scopes::Child;

    impl<G: Scope, C: Data> StreamCore<G, C> {
        pub(crate) fn enter<
            'a,
            T: Timestamp + Refines<G::Timestamp>,
        >(&self, scope: &Child<'a, G, T>) -> StreamCore<Child<'a, G, T>, C> {
            let (targets, registrar) = TeeCore::<T, C>::new();
            let ingress = IngressNub { targets: CounterCore::new(targets) };
            loop { }
        }
    }

    struct IngressNub<TInner: Timestamp, TData> {
        targets: CounterCore<TInner, TData, TeeCore<TInner, TData>>,
    }



    
    use crate::timely::dataflow::Stream;
    
    use crate::timely::dataflow::channels::pact::Pipeline;

    impl<S: Scope, D: Data> Stream<S, D> {
        pub(crate) fn map<D2: Data, L: FnMut(D) -> D2 + 'static>(&self, mut logic: L) -> Stream<S, D2> {
            let mut vector = Vec::new();
            self.unary(Pipeline, "Map", move |_, _| move |input, output| {
                input.for_each(|time, data| {
                    output.session(&time).give_iterator(vector.drain(..).map(|x| logic(x)));
                });
            })
        }
    }



    use std::rc::Rc;
    use std::cell::RefCell;
    
    use crate::timely::progress::ChangeBatch;
    use crate::timely::dataflow::channels::ConsumedGuard;

    pub(crate) trait CapabilityTrait<T: Timestamp> { }

    pub(crate) struct Capability<T: Timestamp> {
        internal: Rc<RefCell<ChangeBatch<T>>>,
    }

    pub(crate) struct InputCapability<T: Timestamp> {
        consumed_guard: ConsumedGuard<T>,
    }

    impl<T: Timestamp> CapabilityTrait<T> for InputCapability<T> { }



