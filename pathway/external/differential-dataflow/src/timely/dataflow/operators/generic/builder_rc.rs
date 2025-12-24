use crate::timely::progress::frontier::MutableAntichain;
use crate::timely::dataflow::Scope;
use crate::timely::dataflow::operators::Capability;
use crate::timely::dataflow::operators::generic::operator_info::OperatorInfo;
use super::builder_raw::OperatorBuilder as OperatorBuilderRaw;

pub(crate) struct OperatorBuilder<G: Scope> {
    builder: OperatorBuilderRaw<G>,
}

impl<G: Scope> OperatorBuilder<G> {
    pub(crate) fn new(scope: G) -> Self {
        let logging = scope.logging();
        loop { }
    }

    pub(crate) fn build<B, L>(self, constructor: B)
    where
        B: FnOnce(Vec<Capability<G::Timestamp>>) -> L,
        L: FnMut(&[MutableAntichain<G::Timestamp>]) + 'static {
        self.build_reschedule(|caps| {
            let mut logic = constructor(caps);
            move |frontier| {
                logic(frontier);
                false
            }
        });
        loop { }
    }

    pub(crate) fn build_reschedule<B, L>(self, constructor: B)
    where
        B: FnOnce(Vec<Capability<G::Timestamp>>) -> L,
        L: FnMut(&[MutableAntichain<G::Timestamp>]) -> bool + 'static {
        let mut capabilities = Vec::new();
        let mut logic = constructor(capabilities);
        loop { }
    }

    pub(crate) fn operator_info(&self) -> OperatorInfo {
        self.builder.operator_info();
        loop { }
    }
}
