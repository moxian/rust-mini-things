#![allow(warnings)]
#![allow(non_local_definitions)]

pub(crate) mod worker {
    pub(crate) trait AsWorker {
        fn logging(&self) -> Option<crate::timely::logging::TimelyLogger> {
            loop { }
        }
    }
}
pub mod progress;
pub mod dataflow;

pub(crate) mod order {
    pub(crate) trait PartialOrder { }
}

pub(crate) mod logging {
    pub(crate) type Logger<Event> = Event;
    pub(crate) type TimelyLogger = Logger<()>;
}

pub(crate) trait Data: Clone + 'static { }

impl<T: Clone + 'static> Data for T { }
