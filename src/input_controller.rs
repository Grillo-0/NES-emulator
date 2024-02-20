use core::fmt::Debug;

use crate::asc::MemoryMapped;

#[derive(Debug)]
pub enum ControllerButtons {
    A = 0,
    B,
    Select,
    Start,
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
pub struct InputController {
    controller_latch: bool,
    buttons_states: [bool; 8],
    state_index: usize,
}

impl InputController {
    pub fn new() -> InputController {
        InputController {
            controller_latch: false,
            buttons_states: [false; 8],
            state_index: 0,
        }
    }

    pub fn get_input_state(&mut self, event: &sdl2::event::Event) {
        use sdl2::event::Event;
        use sdl2::keyboard::Keycode;
        use ControllerButtons::*;
        match event {
            Event::KeyDown {
                timestamp: _,
                window_id: _,
                keycode: Some(kc),
                scancode: _,
                keymod: _,
                repeat: _,
            } => match kc {
                Keycode::Return => self.buttons_states[Start as usize] = true,
                Keycode::S => self.buttons_states[Select as usize] = true,
                Keycode::D => self.buttons_states[B as usize] = true,
                Keycode::F => self.buttons_states[A as usize] = true,
                Keycode::Up => self.buttons_states[Up as usize] = true,
                Keycode::Down => self.buttons_states[Down as usize] = true,
                Keycode::Left => self.buttons_states[Left as usize] = true,
                Keycode::Right => self.buttons_states[Right as usize] = true,
                _ => (),
            },
            Event::KeyUp {
                timestamp: _,
                window_id: _,
                keycode: Some(kc),
                scancode: _,
                keymod: _,
                repeat: _,
            } => match kc {
                Keycode::Return => self.buttons_states[Start as usize] = false,
                Keycode::S => self.buttons_states[Select as usize] = false,
                Keycode::D => self.buttons_states[B as usize] = false,
                Keycode::F => self.buttons_states[A as usize] = false,
                Keycode::Up => self.buttons_states[Up as usize] = false,
                Keycode::Down => self.buttons_states[Down as usize] = false,
                Keycode::Left => self.buttons_states[Left as usize] = false,
                Keycode::Right => self.buttons_states[Right as usize] = false,
                _ => (),
            },
            _ => (),
        }
    }
}

impl MemoryMapped for InputController {
    fn write(&mut self, addr: u16, value: u8) {
        if addr != 0x4016 {
            return;
        }

        self.controller_latch = value & 0x1 != 0;
    }

    fn read(&mut self, addr: u16) -> u8 {
        if addr != 0x4016 {
            return 0;
        }

        let state = self.buttons_states[self.state_index];
        if !self.controller_latch {
            self.state_index = (self.state_index + 1) % 8;
        }

        state as u8
    }
}
