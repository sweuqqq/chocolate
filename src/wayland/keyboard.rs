use wayland_client::{
    WEnum,
    protocol::wl_keyboard::{self, KeyState, KeymapFormat},
};
use xkbcommon::xkb;

#[derive(Default)]
pub struct KeyboardState {
    xkb_state: Option<xkb::State>,
    pub buffer: String,
    pub submitted: bool,
}

impl KeyboardState {
    pub fn handle_event(&mut self, event: wl_keyboard::Event) {
        match event {
            wl_keyboard::Event::Keymap {
                format: WEnum::Value(KeymapFormat::XkbV1),
                fd,
                size,
            } => {
                let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
                let keymap = unsafe {
                    xkb::Keymap::new_from_fd(
                        &context,
                        fd,
                        size as usize,
                        xkb::KEYMAP_FORMAT_TEXT_V1,
                        xkb::KEYMAP_COMPILE_NO_FLAGS,
                    )
                    .unwrap()
                    .unwrap()
                };
                self.xkb_state = Some(xkb::State::new(&keymap));
            }

            wl_keyboard::Event::Modifiers {
                mods_depressed,
                mods_latched,
                mods_locked,
                group,
                ..
            } => {
                if let Some(state) = &mut self.xkb_state {
                    state.update_mask(mods_depressed, mods_latched, mods_locked, 0, 0, group);
                }
            }

            wl_keyboard::Event::Key {
                key,
                state: WEnum::Value(KeyState::Pressed),
                ..
            } => {
                let Some(state) = &self.xkb_state else { return };
                let keycode = xkb::Keycode::new(key + 8);
                let keysym = state.key_get_one_sym(keycode);

                match keysym {
                    xkb::Keysym::Return | xkb::Keysym::KP_Enter => {
                        self.submitted = true;
                    }
                    xkb::Keysym::BackSpace => {
                        self.buffer.pop();
                    }
                    xkb::Keysym::Escape => {
                        self.buffer.clear();
                    }
                    _ => {
                        let utf8 = state.key_get_utf8(keycode);
                        if !utf8.is_empty() && !utf8.chars().all(|c| c.is_control()) {
                            self.buffer.push_str(&utf8);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
