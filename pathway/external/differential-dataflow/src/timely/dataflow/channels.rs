

        use std::cell::RefCell;
        use std::rc::Rc;
        use crate::timely::Data;

        type PushList<T> = Rc<RefCell<Vec<T>>>;

        pub(crate) struct TeeCore<T, D> {
            shared: PushList<T>,
            m: std::marker::PhantomData<(T, D)>,
        }

        impl<T: Data, D> TeeCore<T, D> { }

        impl<T, D> TeeCore<T, D> {
            pub(crate) fn new() -> (TeeCore<T, D>, TeeHelper<T, D>) {
                let shared = Rc::new(RefCell::new(Vec::new()));
                let port = TeeCore::<T, T> {
                    shared: shared,
                    m: std::marker::PhantomData,
                };
                loop { }
            }
        }

        pub(crate) struct TeeHelper<T, D> {
            m: std::marker::PhantomData<(T, D)>,
        }

        impl<T, D> Clone for TeeHelper<T, D> {
            fn clone(&self) -> Self {
                loop { }
            }
        }



        use std::marker::PhantomData;

        use crate::timely::progress::ChangeBatch;
        use crate::timely::progress::Timestamp;

        pub(crate) struct CounterCore<T, D, P> {
            pushee: P,
            produced: Rc<RefCell<ChangeBatch<T>>>,
            phantom: PhantomData<D>,
        }

        impl<T: Timestamp, D, P> CounterCore<T, D, P> { }

        impl<T, D, P> CounterCore<T, D, P>
        where
            T: Ord + Clone + 'static {
            pub(crate) fn new(pushee: P) -> CounterCore<T, D, P> {
                CounterCore {
                    pushee,
                    produced: Rc::new(RefCell::new(ChangeBatch::new())),
                    phantom: PhantomData,
                }
            }
        }


    pub(crate) mod buffer {
        use crate::timely::Data;

        pub(crate) struct BufferCore<T, D, P> {
            time: Option<T>,
            buffer: D,
            pusher: P,
        }

        pub(crate) struct Session<'a, T, C, P: 'a> {
            buffer: &'a mut BufferCore<T, C, P>,
        }

        impl<'a, T, D: Data, P: 'a> Session<'a, T, Vec<D>, P> {
            #[inline]
            pub(crate) fn give_iterator<I: Iterator<Item = D>>(&mut self, iter: I) { }
        }
    }


    



        pub(crate) struct Counter<T: Ord + Clone + 'static, D, P> {
            pullable: P,
            consumed: Rc<RefCell<ChangeBatch<T>>>,
            phantom: ::std::marker::PhantomData<D>,
        }

        pub(crate) struct ConsumedGuard<T: Ord + Clone + 'static> {
            consumed: Rc<RefCell<ChangeBatch<T>>>,
        }


pub(crate) mod pact {
    use std::marker::PhantomData;

    pub(crate) trait ParallelizationContractCore<T, D> {
        type Pusher;
        type Puller;
    }
    pub(crate) struct Pipeline;

    impl<T: 'static, D> ParallelizationContractCore<T, D> for Pipeline {
        type Pusher = LogPusher<T, D, ()>;
        type Puller = LogPuller<T, D, ()>;
    }

    pub(crate) struct LogPusher<T, D, P> {
        pusher: P,
        phantom: PhantomData<(T, D)>,
    }

    pub(crate) struct LogPuller<T, D, P> {
        puller: P,
        phantom: PhantomData<(T, D)>,
    }
}
