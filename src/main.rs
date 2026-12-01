use std::{thread, time::Duration};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop, protocol::wl_registry};
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_v1::{self, ExtSessionLockV1},
};

struct AppState {
    lock_manager: Option<ExtSessionLockManagerV1>,
    is_locked: bool,
    is_finished: bool,
}

impl Dispatch<wl_registry::WlRegistry, ()> for AppState {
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

impl Dispatch<ExtSessionLockV1, ()> for AppState {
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
                state.is_finished = true;
            }
            _ => {}
        }
    }
}

delegate_noop!(AppState: ignore ExtSessionLockManagerV1);

fn main() {
    println!("Hello, world!");

    let connection = Connection::connect_to_env().unwrap();
    let mut event_queue = connection.new_event_queue();
    let qh: QueueHandle<AppState> = event_queue.handle();

    let mut state = AppState {
        lock_manager: None,
        is_locked: false,
        is_finished: false,
    };

    // Запрашиваем список глобальных объектов и ждём ответа от композитора
    let _registry = connection.display().get_registry(&qh, ());
    event_queue.roundtrip(&mut state).unwrap();

    // Достаём полученный менеджер (&self) и вызываем lock(&qh, udata)
    let manager = state
        .lock_manager
        .as_ref()
        .expect("Композитор не поддерживает ext-session-lock-v1");

    let lock = manager.lock(&qh, ());

    // 3. Ждём подтверждения Locked (или отказа Finished) от композитора
    while !state.is_locked && !state.is_finished {
        event_queue.blocking_dispatch(&mut state).unwrap();
    }

    // 4. Если заблокировалось — ждём 5 секунд и разблокируем
    if state.is_locked {
        println!("Ждём 5 секунд...");
        thread::sleep(Duration::from_secs(5));

        println!("Разблокируем!");
        lock.unlock_and_destroy();

        // Обязательно отправляем команду композитору перед выходом из main()
        event_queue.roundtrip(&mut state).unwrap();
    }
}
