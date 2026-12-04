//! Running blocking git work off the async threads, and stopping it when
//! the request that started it goes away.

mod cancel_on_drop;
mod run_cancellable;

pub(crate) use crate::blocking::{cancel_on_drop::CancelOnDrop, run_cancellable::run_cancellable};
