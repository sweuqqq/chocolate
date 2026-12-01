use chocolate::{pam::bridge, wayland};

fn main() {
    let mut session = wayland::session::lock();

    if session.state.is_locked {
        loop {
            let password = session.wait_for_password();

            match bridge::auth(&password) {
                Ok(()) => {
                    wayland::session::destroy(session);
                    break;
                }
                Err(e) => {
                    eprintln!("Error: {:?}", e);
                }
            }
        }
    }
}
