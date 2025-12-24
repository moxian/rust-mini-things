#![allow(array_into_iter)]
#![allow(non_local_definitions)]

pub mod timely;
pub(crate) mod difference;
pub(crate) mod collection;

pub(crate) trait Data: crate::timely::Data + Ord + Debug { }

pub use collection::Collection;

impl<T: crate::timely::Data + Ord + Debug> Data for T { }

use std::fmt::Debug;
