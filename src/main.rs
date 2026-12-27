#![cfg_attr(windows, windows_subsystem = "windows")]

mod anim;
mod calc;
mod config;
mod date;
mod gfx;
mod icons;
mod json;
mod lyrics;
#[cfg(not(windows))]
mod preview;
mod remind;
mod sound;
mod state;
mod text;
mod theme;
mod timer;
mod ui;
mod weather;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::main();
}

#[cfg(not(windows))]
fn main() {
    preview::main();
}
