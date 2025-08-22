//! A responsive data visualization tracker

//! # Overview
//!
//! This project aims to create a responsive data visualization tracker using Rust. The tracker will display
//! real-time data on a dashboard, providing insights into various metrics such as website traffic, sales,
//! and user engagement.

extern crate piston2d_opengl_graphics;
extern crate pistoncore_event;
extern crate pistoncore_input;

use piston2d_opengl_graphics::{GlGraphics, OpenGL};
use pistoncore_event::{Event, PressEvent};
use pistoncore_input::{Button, Key};

struct Tracker {
    data: Vec<f64>,
    width: f64,
    height: f64,
}

impl Tracker {
    fn new(width: f64, height: f64) -> Tracker {
        Tracker {
            data: Vec::new(),
            width,
            height,
        }
    }

    fn add_data(&mut self, value: f64) {
        self.data.push(value);
    }

    fn render(&self, gl: &mut GlGraphics, _args: &pistoncore_event::UpdateArgs) {
        gl.draw([self.width, self.height], |c, gl| {
            clear([1.0; 4], gl);
            for (i, &value) in self.data.iter().enumerate() {
                let x = (i as f64) / self.data.len() as f64 * self.width;
                let y = self.height - value * self.height;
                ellipse([0.0, 0.0, 0.0, 1.0], [x, y, 2.0, 2.0], c.transform, gl);
            }
        });
    }
}

fn main() {
    let opengl = OpenGL::V3_2;
    let mut window: PistonWindow =
        WindowSettings::new("Data Tracker", [800, 600])
            .exit_on_esc(true)
            .build()
            .unwrap();
    let mut gl = GlGraphics::new(opengl);
    let mut tracker = Tracker::new(800.0, 600.0);

    let mut events = Events::new(EventSettings::new());
    while let Some(e) = events.next(&mut window) {
        if let Some Args { update_args, .. } = e {
            tracker.render(&mut gl, update_args);
        }

        if let Some(Button::Keyboard(key)) = e.press_args() {
            match key {
                Key::Q => window.set_should_close(true),
                _ => {}
            }
        }

        if let Some(value) = e.update_args().unwrap().user_update_args() {
            tracker.add_data(value);
        }
    }
}