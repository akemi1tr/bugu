#![cfg_attr(windows, windows_subsystem = "windows")]

mod anim;
mod art;
mod ask;
mod calc;
mod config;
mod date;
mod gallery;
#[cfg_attr(not(windows), allow(dead_code))]
mod genie;
mod gfx;
mod icons;
mod json;
mod lang;
mod lyrics;
#[cfg(any(test, not(windows)))]
#[cfg_attr(windows, allow(dead_code))]
mod preview;
#[cfg_attr(not(windows), allow(dead_code))]
mod plate;
mod pointer;
mod remind;
mod scene;
mod sound;
mod state;
mod svg;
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
