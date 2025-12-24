#[derive(Clone)]
pub(crate) struct OperatorInfo {
    pub(crate) local_id: usize,
    pub(crate) global_id: usize,
    pub(crate) address: Vec<usize>,
}

impl OperatorInfo {
    pub(crate) fn new(local_id: usize, global_id: usize, address: &[usize]) -> OperatorInfo {
        OperatorInfo {
            local_id,
            global_id,
            address: address.to_vec(),
        }
    }
}
