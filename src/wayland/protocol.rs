use std::any::Any;
use wayland_client::{
    Connection, Dispatch, QueueHandle, WEnum, delegate_noop,
    protocol::{
        wl_buffer::{self, WlBuffer},
        wl_compositor::WlCompositor,
        wl_keyboard::{self, WlKeyboard},
        wl_output::WlOutput,
        wl_registry,
        wl_seat::{self, Capability, WlSeat},
        wl_shm::WlShm,
        wl_shm_pool::WlShmPool,
        wl_surface::WlSurface,
    },
};
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1::ExtSessionLockManagerV1,
    ext_session_lock_surface_v1::{self, ExtSessionLockSurfaceV1},
    ext_session_lock_v1::{self, ExtSessionLockV1},
};

use crate::wayland::{keyboard::KeyboardState, render::draw};

#[derive(Default)]
pub struct State {
    pub lock_manager: Option<ExtSessionLockManagerV1>,
    pub compositor: Option<WlCompositor>,
    pub shm: Option<WlShm>,
    pub outputs: Vec<WlOutput>,
    pub lock_surfaces: Vec<(WlSurface, ExtSessionLockSurfaceV1)>,
    pub keyboard: KeyboardState,
    pub is_locked: bool,
    proxies: Vec<Box<dyn Any>>, // Держит живыми WlSeat и WlKeyboard, не раздувая State
}

impl State {
    pub fn create_lock_surfaces(&mut self, lock: &ExtSessionLockV1, qh: &QueueHandle<Self>) {
        let compositor = self.compositor.as_ref().expect("wl_compositor not found");
        for output in &self.outputs {
            let wl_surface = compositor.create_surface(qh, ());
            let lock_surface = lock.get_lock_surface(&wl_surface, output, qh, ());
            self.lock_surfaces.push((wl_surface, lock_surface));
        }
    }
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
            match interface.as_str() {
                "ext_session_lock_manager_v1" => {
                    state.lock_manager = Some(registry.bind(name, version.min(1), qh, ()))
                }
                "wl_compositor" => {
                    state.compositor = Some(registry.bind(name, version.min(5), qh, ()))
                }
                "wl_shm" => state.shm = Some(registry.bind(name, version.min(1), qh, ())),
                "wl_output" => state
                    .outputs
                    .push(registry.bind(name, version.min(4), qh, ())),
                "wl_seat" => state.proxies.push(Box::new(registry.bind::<WlSeat, _, _>(
                    name,
                    version.min(7),
                    qh,
                    (),
                ))),
                _ => {}
            }
        }
    }
}

impl Dispatch<WlSeat, ()> for State {
    fn event(
        state: &mut Self,
        seat: &WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(caps),
        } = event
        {
            if caps.contains(Capability::Keyboard) {
                state.proxies.push(Box::new(seat.get_keyboard(qh, ())));
            }
        }
    }
}

impl Dispatch<WlKeyboard, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlKeyboard,
        event: wl_keyboard::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        state.keyboard.handle_event(event);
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
            ext_session_lock_v1::Event::Locked => state.is_locked = true,
            ext_session_lock_v1::Event::Finished => {
                lock.destroy();
                state.is_locked = false;
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtSessionLockSurfaceV1, ()> for State {
    fn event(
        state: &mut Self,
        lock_surface: &ExtSessionLockSurfaceV1,
        event: ext_session_lock_surface_v1::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let ext_session_lock_surface_v1::Event::Configure {
            serial,
            width,
            height,
        } = event
        {
            lock_surface.ack_configure(serial);
            if let (Some(shm), Some((surface, _))) = (
                &state.shm,
                state
                    .lock_surfaces
                    .iter()
                    .find(|(_, ls)| ls == lock_surface),
            ) {
                draw::render(shm, surface, width, height, qh);
            }
        }
    }
}

impl Dispatch<WlBuffer, ()> for State {
    fn event(
        _: &mut Self,
        buffer: &WlBuffer,
        event: wl_buffer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_buffer::Event::Release = event {
            buffer.destroy();
        }
    }
}

delegate_noop!(State: ignore ExtSessionLockManagerV1);
delegate_noop!(State: ignore WlCompositor);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlOutput);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlShmPool);
