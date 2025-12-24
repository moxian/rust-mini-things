use crate::timely::dataflow::channels::TeeCore;
use crate::timely::dataflow::channels::pact::ParallelizationContractCore;
use super::handles::InputHandleCore;
use super::handles::OutputHandleCore;
use super::super::Capability;
use crate::timely::dataflow::Scope;
use crate::timely::dataflow::StreamCore;
use super::builder_rc::OperatorBuilder;
use crate::timely::dataflow::operators::generic::OperatorInfo;

impl<G: Scope, D1> StreamCore<G, D1> {
    pub(crate) fn unary<D2, B, L, P>(&self, pact: P, name: &str, constructor: B) -> StreamCore<G, D2>
    where
        B: FnOnce(Capability<G::Timestamp>, OperatorInfo) -> L,
        L:
            FnMut(
                &mut InputHandleCore<G::Timestamp, D1, P::Puller>,
                &mut OutputHandleCore<G::Timestamp, D2, TeeCore<G::Timestamp, D2>>,
            ) +
            'static,
        P: ParallelizationContractCore<G::Timestamp, D1>,
        <P as ParallelizationContractCore<G::Timestamp, D1>>::Puller: 'static {
        let mut builder = OperatorBuilder::new(self.scope());
        let operator_info = builder.operator_info();
        builder.build(move |mut capabilities| {
            let capability = capabilities.pop().unwrap();
            let mut logic = constructor(capability, operator_info);
            move |_frontiers| { }
        });
        loop { }
    }
}
