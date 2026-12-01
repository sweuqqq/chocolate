use std::{thread, time::Duration};

use chocolate::{pam::bridge, wayland};

fn main() {
    // match bridge::auth("chocolate") {
    //     Ok(()) => println!("!"),
    //     Err(e) => println!("Error: {:?}", e),
    // }

    let session = wayland::session::lock();

    if session.state.is_locked {
        thread::sleep(Duration::from_secs(1));

        wayland::session::destroy(session);
    }
}
