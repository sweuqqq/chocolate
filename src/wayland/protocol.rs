use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop, protocol::wl_registry};
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_v1::{self, ExtSessionLockV1},
};

pub struct State {
    pub lock_manager: Option<ExtSessionLockManagerV1>,
    pub is_locked: bool,
}

impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            if interface == "ext_session_lock_manager_v1" {
                let manager =
                    registry.bind::<ExtSessionLockManagerV1, _, _>(name, version.min(1), qh, ());
                state.lock_manager = Some(manager);
            }
        }
    }
}

impl Dispatch<ExtSessionLockV1, ()> for State {
    fn event(
        state: &mut Self,
        lock: &ExtSessionLockV1,
        event: ext_session_lock_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_session_lock_v1::Event::Locked => {
                println!("Сессия заблокирована!");
                state.is_locked = true;
            }
            ext_session_lock_v1::Event::Finished => {
                println!("Композитор отклонил или завершил блокировку.");
                lock.destroy();
                state.is_locked = false;
            }
            _ => {}
        }
    }
}

delegate_noop!(State: ignore ExtSessionLockManagerV1);
