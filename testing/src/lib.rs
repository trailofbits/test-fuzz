mod logged_assert;
pub use logged_assert::LoggedAssert;

pub mod fuzzable;

mod nightly;
pub use nightly::is_nightly;

mod retry;
pub use crate::retry::*;

#[ctor::ctor(unsafe)]
fn init() {
    internal::dirs::IN_TEST.store(true, std::sync::atomic::Ordering::SeqCst);

    env_logger::init();
}
