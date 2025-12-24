use crate::timely::progress::Timestamp;
use crate::timely::dataflow::channels::Counter as PullCounter;
use crate::timely::dataflow::channels::CounterCore as PushCounter;
use crate::timely::dataflow::channels::buffer::BufferCore;
use crate::timely::dataflow::channels::buffer::Session;
use crate::timely::dataflow::operators::InputCapability;
use crate::timely::dataflow::operators::CapabilityTrait;

pub(crate) struct InputHandleCore<T: Timestamp, D, P> {
    pull_counter: PullCounter<T, D, P>,
}

impl<'a, T: Timestamp, D, P> InputHandleCore<T, D, P> {
    #[inline]
    pub(crate) fn for_each<F: FnMut(InputCapability<T>, D)>(&mut self, mut logic: F) { }
}

pub(crate) struct OutputHandleCore<'a, T: Timestamp, C: 'a, P: 'a> {
    push_buffer: &'a mut BufferCore<T, C, PushCounter<T, C, P>>,
}

impl<'a, T: Timestamp, C, P> OutputHandleCore<'a, T, C, P> {
    pub(crate) fn session<
        'b,
        CT: CapabilityTrait<T>,
    >(&'b mut self, cap: &'b CT) -> Session<'b, T, C, PushCounter<T, C, P>> {
        loop { }
    }
}
