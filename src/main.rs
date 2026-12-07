#![forbid(unsafe_code)]
//! sigmaos-xdotool — CLI wrapper around xdotool for SigmaOS.
//!
//! Maps SigmaOS subcommands onto `xdotool` invocations via
//! [`xdotool::build_args`].

use std::env;
use std::process::{exit, Command};
use xdotool::{build_args, MouseButton, XdoCommand};

fn usage() -> ! {
    eprintln!("usage: sigmaos-xdotool <command> [args]");
    eprintln!("commands:");
    eprintln!("  search <pattern> [--class]");
    eprintln!("  geometry <window>          getwindowgeometry");
    eprintln!("  name <window>              getwindowname");
    eprintln!("  active                     getactivewindow");
    eprintln!("  activate <window>");
    eprintln!("  close <window>");
    eprintln!("  move <window> <x> <y>");
    eprintln!("  resize <window> <w> <h>");
    eprintln!("  moveresize <window> <x> <y> <w> <h>");
    eprintln!("  key <keysym>");
    eprintln!("  type <text>");
    eprintln!("  mousemove <x> <y>");
    eprintln!("  click <button> [repeat]    button: 1|2|3");
    eprintln!("  mousepos                   getmouselocation");
    eprintln!("  list                       list windows");
    eprintln!("  getdesktop");
    eprintln!("  setdesktop <num>");
    eprintln!("  getdisplay");
    exit(2);
}

fn parse_i32(s: &str) -> i32 {
    match s.parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("sigmaos-xdotool: invalid integer: {s}");
            exit(2);
        }
    }
}

fn parse_u32(s: &str) -> u32 {
    match s.parse() {
        Ok(v) => v,
        Err(_) => {
            eprintln!("sigmaos-xdotool: invalid integer: {s}");
            exit(2);
        }
    }
}

fn need(args: &[String], i: usize, what: &str) -> String {
    match args.get(i) {
        Some(s) => s.clone(),
        None => {
            eprintln!("sigmaos-xdotool: missing {what}");
            usage();
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let cmd = match args[0].as_str() {
        "search" => {
            let pattern = need(&args, 1, "pattern");
            let class_only = args.iter().any(|a| a == "--class");
            XdoCommand::Search {
                pattern,
                class_only,
            }
        }
        "geometry" => XdoCommand::GetGeometry {
            window: need(&args, 1, "window"),
        },
        "name" => XdoCommand::GetWindowName {
            window: need(&args, 1, "window"),
        },
        "active" => XdoCommand::GetActiveWindow,
        "activate" => XdoCommand::Activate {
            window: need(&args, 1, "window"),
        },
        "close" => XdoCommand::Close {
            window: need(&args, 1, "window"),
        },
        "move" => XdoCommand::MoveWindow {
            window: need(&args, 1, "window"),
            x: parse_i32(&need(&args, 2, "x")),
            y: parse_i32(&need(&args, 3, "y")),
        },
        "resize" => XdoCommand::ResizeWindow {
            window: need(&args, 1, "window"),
            width: parse_u32(&need(&args, 2, "width")),
            height: parse_u32(&need(&args, 3, "height")),
        },
        "moveresize" => XdoCommand::WindowMoveResize {
            window: need(&args, 1, "window"),
            x: parse_i32(&need(&args, 2, "x")),
            y: parse_i32(&need(&args, 3, "y")),
            width: parse_u32(&need(&args, 4, "width")),
            height: parse_u32(&need(&args, 5, "height")),
        },
        "key" => XdoCommand::Key {
            keysym: need(&args, 1, "keysym"),
        },
        "type" => XdoCommand::Type {
            text: need(&args, 1, "text"),
        },
        "mousemove" => XdoCommand::MouseMove {
            x: parse_i32(&need(&args, 1, "x")),
            y: parse_i32(&need(&args, 2, "y")),
        },
        "click" => {
            let b = match need(&args, 1, "button").as_str() {
                "1" => MouseButton::Left,
                "2" => MouseButton::Middle,
                "3" => MouseButton::Right,
                other => {
                    eprintln!("sigmaos-xdotool: unknown button: {other}");
                    exit(2);
                }
            };
            let repeat = args.get(2).map(|s| parse_u32(s)).unwrap_or(1);
            XdoCommand::Click { button: b, repeat }
        }
        "mousepos" => XdoCommand::GetMousePosition,
        "list" => XdoCommand::ListWindows,
        "getdesktop" => XdoCommand::GetDesktop,
        "setdesktop" => XdoCommand::SetDesktop {
            num: parse_u32(&need(&args, 1, "num")),
        },
        "getdisplay" => XdoCommand::GetDisplay,
        other => {
            eprintln!("sigmaos-xdotool: unknown command: {other}");
            usage();
        }
    };
    let argv = build_args(&cmd);
    match Command::new(&argv[0]).args(&argv[1..]).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("sigmaos-xdotool: failed to run xdotool: {e}");
            exit(1);
        }
    }
}
