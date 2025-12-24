use crate::timely::dataflow::Scope;
use crate::timely::dataflow::operators::generic::operator_info::OperatorInfo;

pub(crate) struct OperatorBuilder<G: Scope> {
    scope: G,
    index: usize,
    global: usize,
    address: Vec<usize>,
}

impl<G: Scope> OperatorBuilder<G> {
    pub(crate) fn operator_info(&self) -> OperatorInfo {
        OperatorInfo::new(self.index, self.global, &self.address[..])
    }
}
