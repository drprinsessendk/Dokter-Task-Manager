#![cfg_attr(windows, windows_subsystem="windows")]
#[cfg(windows)] mod model;
#[cfg(windows)] mod backend;
#[cfg(windows)] mod ui;
#[cfg(windows)] fn main(){ui::run();}
#[cfg(not(windows))] fn main(){eprintln!("Dokter Task Manager kræver Windows 10/11 x64.");}
