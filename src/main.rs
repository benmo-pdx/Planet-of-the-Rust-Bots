//! Ben Moritz, benmo@pdx.edu
//! Intro to Rust, Final Project
//! Planet of the Rust Bots

use rustbots::Face;
use rustbots::Planet;
use rustbots::PlanetError;

use std::env;
use std::process;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Default Planet values
const GRID_SIZE: usize = 12;
const INIT_RSRC: usize = 50;
const BOT_COST: usize = 150;
const LIFETIME: i32 = 1200;
const SIGHT_DIST: usize = 3;
const INIT_BOTS: usize = 1;

fn main() -> Result<(), PlanetError> {
    // Initialize exit handler
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .expect("Error setting Ctrl-C handler");

    // Set initial parameters to default values
    let mut grid_size = GRID_SIZE;
    let mut init_rsrc = INIT_RSRC;
    let mut bot_cost = BOT_COST;
    let mut lifetime = LIFETIME;
    let mut sight_dist = SIGHT_DIST;
    let mut init_bots = INIT_BOTS;

    let args: Vec<String> = env::args().skip(1).collect();
    let mut iter = args.iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-s" | "--size" => {
                let val_str = iter.next().unwrap_or_else(|| {
                    eprintln!("[ERROR] {} requires an integer value", arg);
                    process::exit(1);
                });

                grid_size = val_str.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("[ERROR] {} requires a positive integer value", arg);
                    process::exit(1);
                });
            }
            "-r" | "--richness" => {
                let val_str = iter.next().unwrap_or_else(|| {
                    eprintln!("[ERROR] {} requires an integer value", arg);
                    process::exit(1);
                });

                init_rsrc = val_str.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("[ERROR] {} requires a positive integer value", arg);
                    process::exit(1);
                });
            }
            "-c" | "--cost" => {
                let val_str = iter.next().unwrap_or_else(|| {
                    eprintln!("[ERROR] {} requires an integer value", arg);
                    process::exit(1);
                });

                bot_cost = val_str.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("[ERROR] {} requires a positive integer value", arg);
                    process::exit(1);
                });
            }
            "-l" | "--lifetime" => {
                let val_str = iter.next().unwrap_or_else(|| {
                    eprintln!("[ERROR] {} requires an integer value", arg);
                    process::exit(1);
                });

                lifetime = val_str.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("[ERROR] {} requires a positive integer value", arg);
                    process::exit(1);
                }) as i32;
            }
            "-b" | "--bots" => {
                let val_str = iter.next().unwrap_or_else(|| {
                    eprintln!("[ERROR] {} requires an integer value", arg);
                    process::exit(1);
                });

                init_bots = val_str.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("[ERROR] {} requires a positive integer value", arg);
                    process::exit(1);
                });
                if init_bots > 6 {
                    eprintln!("[ERROR] {} must be no greater than 6", arg);
                }
            }
            "-S" | "--sight" => {
                let val_str = iter.next().unwrap_or_else(|| {
                    eprintln!("[ERROR] {} requires an integer value", arg);
                    process::exit(1);
                });

                sight_dist = val_str.parse::<usize>().unwrap_or_else(|_| {
                    eprintln!("[ERROR] {} requires a positive integer value", arg);
                    process::exit(1);
                });
            }
            "-h" | "--help" => {
                display_help();
                process::exit(1);
            }
            _ => {
                eprintln!("[ERROR] Unrecognized command line argument: {}", arg);
                eprintln!("[ERROR] Run with -h or --help for list of command line arguments");
                process::exit(1);
            }
        }
    }

    // Creates the planet for the sim
    let mut planet = Planet::new(grid_size, init_rsrc, bot_cost, lifetime, sight_dist).unwrap();
    let mut faces: Vec<Face> = vec![
        Face::Right,
        Face::Left,
        Face::Bottom,
        Face::Top,
        Face::Back,
        Face::Front,
    ];
    for _ in 0..init_bots {
        planet.spawn_bot_simple(grid_size / 2, grid_size / 2, faces.pop().unwrap());
    }

    while running.load(Ordering::SeqCst) {
        planet.tick();
    }

    Ok(())
}

/// Displays the help menu.
fn display_help() {
    println!("Usage: Cargo run [CARGO OPTIONS] -- [OPTIONS]");
    println!("\nOptions:");
    println!("\t-s, --size\t\tSet size of planet faces");
    println!("\t-r, --richness\t\tSet amount of initial resources on each planet tile");
    println!("\t-c, --cost\t\tSet resource cost of new bot productions");
    println!("\t-b, --bots\t\tSet number of initial bots");
    println!("\t-l, --lifetime\t\tSet bot lifetime in ticks");
    println!("\t-S, --sight\t\tSet bot sight radius");
    println!("\t-h, --help\t\tDisplay this helpful menu");
}
