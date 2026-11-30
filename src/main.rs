#![windows_subsystem = "windows"]

mod json;
mod settings;
mod spotlight;
mod theme;
mod ui;
mod win32;

fn main() {
  let code = ui::run_app();
  if code != 0 {
    std::process::exit(code);
  }
}
