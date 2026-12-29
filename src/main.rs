#![cfg_attr(windows, windows_subsystem = "windows")]

mod anim;
mod ask;
mod calc;
mod config;
mod date;
mod gallery;
mod gfx;
mod icons;
mod json;
mod lyrics;
#[cfg(not(windows))]
mod preview;
mod pointer;
mod remind;
mod scene;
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
