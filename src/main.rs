use std::{thread, time::Duration};

use chocolate::wayland;

fn main() {
    let session = wayland::client::lock_session();

    if session.state.is_locked {
        thread::sleep(Duration::from_secs(5));

        wayland::client::destroy_session(session);
    }
}
