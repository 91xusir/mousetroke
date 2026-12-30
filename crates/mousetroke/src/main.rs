//! Mousetroke 入口（Windows 专用构建）。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod windows;

fn main() {
    windows::main();
}
