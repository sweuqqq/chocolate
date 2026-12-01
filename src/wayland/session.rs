use wayland_client::{Connection, EventQueue, QueueHandle};
use wayland_protocols::ext::session_lock::v1::client::ext_session_lock_v1::ExtSessionLockV1;

use crate::wayland::protocol::State;

pub struct LockedSession {
    _connection: Connection,
    event_queue: EventQueue<State>,
    lock: ExtSessionLockV1,
    pub state: State,
}

pub fn lock() -> LockedSession {
    let connection = Connection::connect_to_env().unwrap();
    let mut event_queue = connection.new_event_queue();
    let qh: QueueHandle<State> = event_queue.handle();

    let mut state = State {
        lock_manager: None,
        compositor: None,
        shm: None,
        outputs: Vec::new(),
        lock_surfaces: Vec::new(),
        is_locked: false,
    };

    let _registry = connection.display().get_registry(&qh, ());
    event_queue.roundtrip(&mut state).unwrap();

    let manager = state
        .lock_manager
        .as_ref()
        .expect("Composer not support ext-session-lock-v1");

    let lock = manager.lock(&qh, ());
    state.create_lock_surfaces(&lock, &qh);

    while !state.is_locked {
        event_queue.blocking_dispatch(&mut state).unwrap();
    }

    LockedSession {
        _connection: connection,
        event_queue,
        lock,
        state,
    }
}

pub fn destroy(mut session: LockedSession) {
    session.lock.unlock_and_destroy();
    session.event_queue.roundtrip(&mut session.state).unwrap();
}
