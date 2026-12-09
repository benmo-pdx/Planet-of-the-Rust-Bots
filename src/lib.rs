//! Ben Moritz, benmo@pdx.edu
//! Intro to Rust, Final Project
//! Planet of the Rust Bots

use colored::Colorize;
use rand::RngExt;
use rand::prelude::IndexedRandom;
use std::cmp;
use std::fmt;
use std::io;
use std::io::Write;
use std::thread;
use std::time::Duration;

/// Maximum values for simulation parameters.
const MAX_SIZE: usize = 15;
const MAX_RSRC: usize = 1000000;
const MAX_COST: usize = 1000000;
const MAX_SIGHT: usize = 10;

/// Tick frequency/duration settings.
const TICK_DUR: u64 = 150; // Time between ticks as milliseconds
const DEATH_DUR: i32 = 1000; // Duration of robot deaths in milliseconds
const DEATH_TICKS: i32 = -(DEATH_DUR / TICK_DUR as i32); // DO NOT CHANGE

/// How tiles will be displayed visually.
const BOT_ICON: &str = "I ";
const DEATH_ICON: &str = "X ";
const TILE_ICON: &str = "o ";
const EMPTY_ICON: &str = "- ";

/// Odds out of 100 that an action will be added to the list if possible.
const MOVE_PROPENSITY: usize = 75;
const MAKE_PROPENSITY: usize = 50;
const MINE_PROPENSITY: usize = 100;
const MAUL_PROPENSITY: usize = 1;

/// Face of the cube which represents the planet
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Front = 0,
    Left = 1,
    Back = 2,
    Right = 3,
    Top = 4,
    Bottom = 5,
}

impl TryFrom<usize> for Face {
    type Error = &'static str;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Face::Front),
            1 => Ok(Face::Left),
            2 => Ok(Face::Back),
            3 => Ok(Face::Right),
            4 => Ok(Face::Top),
            5 => Ok(Face::Bottom),
            _ => Err("Invalid face value"),
        }
    }
}

/// Which edge is crossed when leaving a grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Direction {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
    Undetermined = 4,
}

/// Coordinate represented as x and y location on the current planet face, 'f'
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coord {
    x: usize,
    y: usize,
    f: Face,
}

/// Formatted display for Coord structs.
impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let face = match self.f {
            Face::Front => "Front".to_string(),
            Face::Left => "Left".to_string(),
            Face::Back => "Back".to_string(),
            Face::Right => "Right".to_string(),
            Face::Top => "Top".to_string(),
            Face::Bottom => "Bottom".to_string(),
        };
        write!(f, "({}, {}, {})", self.x, self.y, face)
    }
}

/// Location on the new face and which coordinate is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeMapping {
    BottomX,
    BottomInvX,
    BottomInvYasX,
    BottomYasX,
    TopX,
    TopInvX,
    TopYasX,
    TopInvYasX,
    LeftY,
    LeftInvXasY,
    LeftXasY,
    RightY,
    RightXasY,
    RightInvXasY,
}

/// Variable indicating a robot's desired action:
///     Move: Relocate to an unoccupied adjacent tile. Diagonal movement is permitted.
///     Mine: Gather resources from the currently occupied tile.
///     Make: Self replicate by expending resources to create a copy of itself.
///     Maul: Fight a robot occuping an adjacent space.
///     Mind: A robot minds its business, takes no action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intention {
    Move = 0,
    Mine = 1,
    Make = 2,
    Maul = 3,
    Mind = 4,
    Undetermined = 5,
}

/// Look-Up table for new face, new direction, and edge position when moving from
/// one planet face to another indexed as [Direction of Travel][Current Face]
const TRANSITIONS: [[(Direction, Face, EdgeMapping); 4]; 6] = {
    [
        // Movement from Face Front or 0
        [
            (Direction::Up, Face::Top, EdgeMapping::BottomX),
            (Direction::Right, Face::Right, EdgeMapping::LeftY),
            (Direction::Down, Face::Bottom, EdgeMapping::TopX),
            (Direction::Left, Face::Left, EdgeMapping::RightY),
        ],
        // Movement from Face Left or 1
        [
            (Direction::Right, Face::Top, EdgeMapping::LeftInvXasY),
            (Direction::Right, Face::Front, EdgeMapping::LeftY),
            (Direction::Right, Face::Bottom, EdgeMapping::LeftXasY),
            (Direction::Left, Face::Back, EdgeMapping::RightY),
        ],
        // Movement from Face Back or 2
        [
            (Direction::Down, Face::Top, EdgeMapping::TopInvX),
            (Direction::Right, Face::Left, EdgeMapping::LeftY),
            (Direction::Up, Face::Bottom, EdgeMapping::BottomInvX),
            (Direction::Left, Face::Right, EdgeMapping::RightY),
        ],
        // Movement from Face Right or 3
        [
            (Direction::Left, Face::Top, EdgeMapping::RightXasY),
            (Direction::Right, Face::Back, EdgeMapping::LeftY),
            (Direction::Left, Face::Bottom, EdgeMapping::RightInvXasY),
            (Direction::Left, Face::Front, EdgeMapping::RightY),
        ],
        // Movement from Face Top or 4
        [
            (Direction::Down, Face::Back, EdgeMapping::TopInvX),
            (Direction::Down, Face::Right, EdgeMapping::TopYasX),
            (Direction::Down, Face::Front, EdgeMapping::TopX),
            (Direction::Down, Face::Left, EdgeMapping::TopInvYasX),
        ],
        // Movement from Face Bottom or 5
        [
            (Direction::Up, Face::Front, EdgeMapping::BottomX),
            (Direction::Up, Face::Right, EdgeMapping::BottomInvYasX),
            (Direction::Up, Face::Back, EdgeMapping::BottomInvX),
            (Direction::Up, Face::Left, EdgeMapping::BottomYasX),
        ],
    ]
};

/// Errors thrown for invalid planet parameters
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanetError {
    // Planet face dimensions are zero or exceed the supported limits.
    InvalidSize {
        // The height and width of each planet face.
        size: usize,
    },
    InvalidID {
        // ID for the planet face. 0-5
        id: usize,
    },
    InvalidResource {
        // Resources contained in a tile currently.
        resource: usize,
    },
    InvalidCost {
        // Cost to create one bot.
        cost: usize,
    },
    InvalidLifetime {
        // Lifetime of bots
        lifetime: i32,
    },
    InvalidSight {
        // Distance that bots can see when searching for resources
        sight_dist: usize,
    },
}

/// Error messages for possible errors.
impl std::fmt::Display for PlanetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSize { size } => {
                write!(f, "[ERROR] Invalid planet face dimensions: {size}")
            }
            Self::InvalidID { id } => {
                write!(f, "[ERROR] Invalid planet face id: {id}")
            }
            Self::InvalidResource { resource } => {
                write!(
                    f,
                    "[ERROR] Invalid planet face initial resources: {resource}"
                )
            }
            Self::InvalidCost { cost } => {
                write!(f, "[ERROR] Invalid bot creation cost: {cost}")
            }
            Self::InvalidLifetime { lifetime } => {
                write!(f, "[ERROR] Invalid initial lifetime: {lifetime}")
            }
            Self::InvalidSight { sight_dist } => {
                write!(
                    f,
                    "[ERROR] Sight radius ({sight_dist}) beyond maximum: {MAX_SIGHT}"
                )
            }
        }
    }
}

impl std::error::Error for PlanetError {}

#[derive(Debug, Clone)]
pub struct Planet {
    size: usize,
    tiles: Box<[(usize, i32)]>, // Each tile contains (resources, bot index)
    robots: Vec<Robot>,
    cost: usize,
    lifetime: i32,
    sight_dist: usize,
    init_rsrc: usize,
}

impl Planet {
    /// Make a new planet with given dimensions and initial resources at each tile.
    ///
    /// # Errors
    /// Returns [`PlanetError::InvalidSize`] unless 'size' is in `1..=20`
    /// Returns [`PlanetError::InvalidResource`] unless 'i_resource' is in `0..=u32::MAX`
    pub fn new(
        size: usize,
        resource: usize,
        cost: usize,
        lifetime: i32,
        sight_dist: usize,
    ) -> Result<Self, PlanetError> {
        if !(2..MAX_SIZE).contains(&size) {
            return Err(PlanetError::InvalidSize { size });
        }
        if resource > MAX_RSRC {
            return Err(PlanetError::InvalidResource { resource });
        }
        if cost > MAX_COST {
            return Err(PlanetError::InvalidCost { cost });
        }
        if lifetime < 0 {
            return Err(PlanetError::InvalidLifetime { lifetime });
        }
        if sight_dist > MAX_SIGHT {
            return Err(PlanetError::InvalidSight { sight_dist });
        }

        // Janky screen clear
        println!(
            "\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n"
        );

        Ok(Self {
            size,
            tiles: vec![(resource, -1); size * size * 6].into_boxed_slice(),
            robots: vec![],
            cost,
            lifetime,
            sight_dist,
            init_rsrc: resource,
        })
    }

    /// Performs one tick of the simulation.
    /// Asks each existing bot to select a move and then calculates that move.
    ///
    /// If a robot chooses Maul, the targeted robot will also have it's action set to maul. A
    /// winner is chosen as a coin flip.
    ///
    /// If a robot chooses Move, the movement direction is calculated in the execution loop to
    /// avoid robots moving into the same tile.
    ///
    /// TODO: Optomize the decision and execution loop to clean up some inefficiencies.
    pub fn tick(&mut self) {
        let mut rng = rand::rng();

        // Destroy dead bots
        let mut offset = 0;
        for i in 0..self.robots.len() {
            if self.robots[i - offset].lifetime <= DEATH_TICKS {
                self.destroy_bot(i - offset);
                offset += 1;
            }
        }

        let mut action_list: Vec<(Intention, Direction)> =
            vec![(Intention::Undetermined, Direction::Undetermined); self.robots.len()];

        // Determine actions prior to evaluation.
        for i in 0..self.robots.len() {
            self.robots[i].lifetime -= 1;
            if self.robots[i].lifetime > 0 && action_list[i].0 == Intention::Undetermined {
                let location: usize = self.coor_to_index(self.robots[i].coord);
                let clear_directions: Vec<Direction> = self.clear_directions(self.robots[i].coord);
                let living_neighbors: Vec<Direction> = self.living_neighbors(self.robots[i].coord);
                let decision: Intention = self.robots[i].choose_action(
                    self.tiles[location].0,
                    4 - clear_directions.len(),
                    living_neighbors.len(),
                    self.cost,
                );

                if decision == Intention::Move {
                    action_list[i].0 = Intention::Move;
                } else if decision == Intention::Mine {
                    action_list[i].0 = Intention::Mine;
                    action_list[i].1 = Direction::Undetermined;
                } else if decision == Intention::Make {
                    action_list[i].0 = Intention::Make;
                } else if decision == Intention::Maul {
                    action_list[i].0 = Intention::Maul;
                    action_list[i].1 = *living_neighbors.choose(&mut rng).unwrap();
                    let target_tile =
                        self.coor_to_index(self.step(action_list[i].1, self.robots[i].coord).1);
                    let target_index = self.tiles[target_tile].1 as usize;
                    action_list[target_index].0 = Intention::Maul;
                    action_list[target_index].1 = Direction::Undetermined;
                } else {
                    action_list[i].0 = Intention::Mind;
                    action_list[i].1 = Direction::Undetermined;
                }
            }
        }

        // Evaluate actions
        for i in 0..self.robots.len() {
            let decision = action_list[i].0;
            if decision == Intention::Move {
                action_list[i].1 = self.search(i, self.clear_directions(self.robots[i].coord));
                if action_list[i].1 != Direction::Undetermined {
                    self.move_bot(i, action_list[i].1);
                }
            } else if decision == Intention::Mine {
                self.mine(i);
            } else if decision == Intention::Make {
                let clear_dirs: Vec<Direction> = self.clear_directions(self.robots[i].coord);
                if !clear_dirs.is_empty() {
                    action_list[i].1 = *clear_dirs.choose(&mut rng).unwrap();
                    self.spawn_bot(self.step(action_list[i].1, self.robots[i].coord).1);
                    self.robots[i].contained_resources -= self.cost;
                }
            } else if decision == Intention::Maul && action_list[i].1 != Direction::Undetermined {
                let target_tile =
                    self.coor_to_index(self.step(action_list[i].1, self.robots[i].coord).1);
                let target_index = self.tiles[target_tile].1 as usize;
                if self.robots[target_index].lifetime > 0 {
                    action_list[target_index].0 = Intention::Undetermined;
                    let bots = [i, target_index];
                    let loser_index = *bots.choose(&mut rng).unwrap();
                    self.robots[loser_index].lifetime = 0;
                }
            }
        }

        self.display();
        thread::sleep(Duration::from_millis(TICK_DUR));
    }

    /// Removes a robot from the list of robots. Updates tiles accordingly. Some of the robot's
    /// cost and contained resources will be added to the tile where it dies.
    ///
    /// Returns true if robot is successfully destroyed, false if robot destruction is not possible
    /// due to the index being out-of-bounds or the robot already being destroyed.
    pub fn destroy_bot(&mut self, i: usize) -> bool {
        if self.robots.len() <= i {
            return false;
        }

        // Set destroyed bots tile to no bot value, remove bot from vector.
        if i == self.robots.len() - 1 {
            let tile_index = self.coor_to_index(self.robots[i].coord);
            self.tiles[tile_index].1 = -1;
            self.tiles[tile_index].0 += (self.robots[i].contained_resources / 2) + (self.cost / 2);
            self.robots.remove(i);
        } else {
            let tile_index = self.coor_to_index(self.robots[i].coord);
            self.tiles[tile_index].1 = -1;
            self.tiles[tile_index].0 += (self.robots[i].contained_resources / 2) + (self.cost / 2);
            self.robots.swap_remove(i);
            // If a bot gets swapped, update its tile's bot index value.
            self.tiles[self.coor_to_index(self.robots[i].coord)].1 = i as i32;
        }

        true
    }

    /// Returns unobstructed directions from coordinate Coord. Directions can be obstructed by a
    /// living or dying robot.
    pub fn clear_directions(&self, coord: Coord) -> Vec<Direction> {
        let mut result: Vec<Direction> = Vec::new();
        for dir in [
            Direction::Up,
            Direction::Right,
            Direction::Down,
            Direction::Left,
        ] {
            if self.tiles[self.coor_to_index(self.step(dir, coord).1)].1 == -1 {
                result.push(dir);
            }
        }

        result
    }

    /// Returns the directions of living neighbors of coordinate Coord.
    pub fn living_neighbors(&self, coord: Coord) -> Vec<Direction> {
        let mut result: Vec<Direction> = Vec::new();
        for dir in [
            Direction::Up,
            Direction::Right,
            Direction::Down,
            Direction::Left,
        ] {
            let robot_index = self.tiles[self.coor_to_index(self.step(dir, coord).1)].1;
            if robot_index != -1 && self.robots[robot_index as usize].lifetime > 0 {
                result.push(dir);
            }
        }

        result
    }

    /// Searches for tiles containing resources within simulation sight distance.
    ///
    /// Returns direction of nearest resource node. If multiple resource nodes are equidistant, one
    /// direction from all possible directions is returned, favoring the last direction that the
    /// bot moved in.
    ///
    /// Returns a random direction if no nodes are visible, favoring a direction that does not move
    /// the bot backwards.
    ///
    /// Returns `Direction::Undetermined` if passed a non-existant bot.
    pub fn search(&self, bot_index: usize, clear_dirs: Vec<Direction>) -> Direction {
        // Return Direction::Undetermined for invalid index
        if bot_index >= self.robots.len() {
            return Direction::Undetermined;
        }

        // Helper variables for search
        let mut width: usize = 1;
        let c_coord: Coord = self.robots[bot_index].coord;
        let mut possible_moves: Vec<Direction> = Vec::new();

        // Search each ring around target coord
        for x in 1..=self.sight_dist {
            // Search in each clear direction for resources.
            for dir in &clear_dirs {
                let mut s_coord: (Direction, Coord) = (*dir, c_coord);
                // Step the appropriate distance in dir
                for _ in 0..x {
                    s_coord = self.step(s_coord.0, s_coord.1);
                }
                // Step to the start of the search line
                s_coord.0 = self.counter_clockwise(s_coord.0);
                for _ in 0..x - 1 {
                    s_coord = self.step(s_coord.0, s_coord.1);
                }
                // Search along line
                s_coord.0 = self.flip(s_coord.0);
                for _ in 0..width {
                    let i: usize = self.coor_to_index(s_coord.1);
                    // If tile is unoccupied and has resources, push direction to list, break loop
                    if self.tiles[i].1 != -1 && self.tiles[i].0 > 0 {
                        possible_moves.push(*dir);
                        break;
                    }
                    s_coord = self.step(s_coord.0, s_coord.1);
                }
            }
            if !possible_moves.is_empty() {
                break;
            }
            width += 2;
        }

        // Populate possible moves with all clear directions if no tile is found.
        if possible_moves.is_empty() {
            for dir in &clear_dirs {
                possible_moves.push(*dir);
            }
        }

        // Return direction for move, favoring previous direction if resource is found,
        // non-backwards direction if no resource is found.
        let mut rng = rand::rng();
        let last_dir: Direction = self.robots[bot_index].last_dir;
        if clear_dirs.is_empty() {
            Direction::Undetermined
        } else if possible_moves.contains(&last_dir) {
            self.robots[bot_index].last_dir
        } else if possible_moves.is_empty() && last_dir != Direction::Undetermined {
            if clear_dirs.contains(&self.counter_clockwise(last_dir)) {
                possible_moves.push(self.counter_clockwise(last_dir));
            }
            if clear_dirs.contains(&self.clockwise(last_dir)) {
                possible_moves.push(self.clockwise(last_dir));
            }
            if clear_dirs.contains(&last_dir) {
                possible_moves.push(last_dir);
            }
            *possible_moves.choose(&mut rng).unwrap()
        } else if possible_moves.is_empty() {
            for dir in clear_dirs {
                possible_moves.push(dir);
            }
            *possible_moves.choose(&mut rng).unwrap()
        } else {
            *possible_moves.choose(&mut rng).unwrap()
        }
    }

    /// Returns direction resulting from a 90 degree clockwise turn from the passed direction.
    pub fn clockwise(&self, dir: Direction) -> Direction {
        match dir {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
            Direction::Undetermined => Direction::Undetermined,
        }
    }

    /// Returns direction resulting from a 90 degree counter-clockwise turn from the passed direction.
    pub fn counter_clockwise(&self, dir: Direction) -> Direction {
        match dir {
            Direction::Up => Direction::Left,
            Direction::Right => Direction::Up,
            Direction::Down => Direction::Right,
            Direction::Left => Direction::Down,
            Direction::Undetermined => Direction::Undetermined,
        }
    }

    /// Returns the direction 180 degrees from passed direction.
    pub fn flip(&self, dir: Direction) -> Direction {
        match dir {
            Direction::Up => Direction::Down,
            Direction::Right => Direction::Left,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Undetermined => Direction::Undetermined,
        }
    }

    /// Steps a coordinate in one unit in one direction.
    ///
    /// When stepping off a face, returns updated direction and coordinates relative to the new face
    /// When remaining on one face, returns the input direction and updated coordinate
    pub fn step(&self, dir: Direction, coord: Coord) -> (Direction, Coord) {
        match (dir, coord.x, coord.y) {
            (Direction::Up, _, y) if y == (self.size - 1) => self.traverse_edge(dir, coord),
            (Direction::Right, x, _) if x == (self.size - 1) => self.traverse_edge(dir, coord),
            (Direction::Down, _, 0) | (Direction::Left, 0, _) => self.traverse_edge(dir, coord),
            (Direction::Up, _, _) => (
                dir,
                Coord {
                    y: coord.y + 1,
                    ..coord
                },
            ),
            (Direction::Right, _, _) => (
                dir,
                Coord {
                    x: coord.x + 1,
                    ..coord
                },
            ),
            (Direction::Down, _, _) => (
                dir,
                Coord {
                    y: coord.y - 1,
                    ..coord
                },
            ),
            (Direction::Left, _, _) => (
                dir,
                Coord {
                    x: coord.x - 1,
                    ..coord
                },
            ),
            (_, _, _) => (Direction::Undetermined, coord),
        }
    }

    /// Takes a location and direction and returns the new location and relative direction
    /// when stepping off the current face in the specified direction.
    ///
    /// Returns the new relative direction and a Coord struct with the new (x, y, f) value.
    pub fn traverse_edge(&self, dir: Direction, coord: Coord) -> (Direction, Coord) {
        let mapping: (Direction, Face, EdgeMapping) = TRANSITIONS[coord.f as usize][dir as usize];
        let max = self.size - 1;

        match mapping.2 {
            EdgeMapping::BottomX => (
                mapping.0,
                Coord {
                    x: coord.x,
                    y: 0,
                    f: mapping.1,
                },
            ),
            EdgeMapping::BottomInvX => (
                mapping.0,
                Coord {
                    x: max - coord.x,
                    y: 0,
                    f: mapping.1,
                },
            ),
            EdgeMapping::BottomInvYasX => (
                mapping.0,
                Coord {
                    x: max - coord.y,
                    y: 0,
                    f: mapping.1,
                },
            ),
            EdgeMapping::BottomYasX => (
                mapping.0,
                Coord {
                    x: coord.y,
                    y: 0,
                    f: mapping.1,
                },
            ),
            EdgeMapping::TopX => (
                mapping.0,
                Coord {
                    x: coord.x,
                    y: max,
                    f: mapping.1,
                },
            ),
            EdgeMapping::TopInvX => (
                mapping.0,
                Coord {
                    x: max - coord.x,
                    y: max,
                    f: mapping.1,
                },
            ),
            EdgeMapping::TopYasX => (
                mapping.0,
                Coord {
                    x: coord.y,
                    y: max,
                    f: mapping.1,
                },
            ),
            EdgeMapping::TopInvYasX => (
                mapping.0,
                Coord {
                    x: max - coord.y,
                    y: max,
                    f: mapping.1,
                },
            ),
            EdgeMapping::LeftY => (
                mapping.0,
                Coord {
                    x: 0,
                    y: coord.y,
                    f: mapping.1,
                },
            ),
            EdgeMapping::LeftInvXasY => (
                mapping.0,
                Coord {
                    x: 0,
                    y: max - coord.x,
                    f: mapping.1,
                },
            ),
            EdgeMapping::LeftXasY => (
                mapping.0,
                Coord {
                    x: 0,
                    y: coord.x,
                    f: mapping.1,
                },
            ),
            EdgeMapping::RightY => (
                mapping.0,
                Coord {
                    x: max,
                    y: coord.y,
                    f: mapping.1,
                },
            ),
            EdgeMapping::RightXasY => (
                mapping.0,
                Coord {
                    x: max,
                    y: coord.x,
                    f: mapping.1,
                },
            ),
            EdgeMapping::RightInvXasY => (
                mapping.0,
                Coord {
                    x: max,
                    y: max - coord.x,
                    f: mapping.1,
                },
            ),
        }
    }

    /// Converts a coordinate value into the actual index where that tile is stored in the list.
    /// If the coordinates fall outside the existing 3D grid, a usize value will be returned
    /// as if the grid was large enough to contain the passed value.
    ///
    /// Returns a usize value of the desired index.
    pub fn coor_to_index(&self, coord: Coord) -> usize {
        (coord.f as usize * self.size * self.size) + (coord.y * self.size) + coord.x
    }

    /// Converts an index in the tile list to its 3D coordinate representations
    pub fn index_to_coor(&self, i: usize) -> Coord {
        let f: usize = i / (self.size * self.size);
        let y: usize = (i % (self.size * self.size)) / self.size;
        let x: usize = (i % (self.size * self.size)) % self.size;

        Coord {
            x,
            y,
            f: Face::try_from(f).expect("Non-Existant Face"),
        }
    }

    /// Converts a raw set of coordinates to an index in tiles
    pub fn raw_coor_to_index(&self, x: usize, y: usize, f: Face) -> usize {
        (f as usize * self.size * self.size) + (y * self.size) + x
    }

    /// Returns true if the requested grid location is occupied by a bot or location is invalid.
    /// Returns false if unoccupied.
    pub fn is_occupied(&self, coord: Coord) -> bool {
        // Index out of bounds
        if coord.x >= self.size || coord.y >= self.size || coord.f as usize >= 6 {
            return true;
        }

        self.tiles[self.coor_to_index(coord)].1 != -1
    }

    pub fn spawn_bot_simple(&mut self, x: usize, y: usize, f: Face) -> bool {
        self.spawn_bot(Coord { x, y, f })
    }

    /// Attempts to place a robot at the specified location on the planet.
    ///
    /// If the requested coordinates do not exist, returns false.
    /// Returns true if placement succeeds, otherwise returns false.
    pub fn spawn_bot(&mut self, coord: Coord) -> bool {
        if self.is_occupied(coord) {
            return false;
        }

        self.robots
            .push(Robot::new(coord.x, coord.y, coord.f, self.lifetime));
        self.tiles[self.coor_to_index(coord)].1 = (self.robots.len() - 1) as i32;

        true
    }

    /// Attempts to move robot at index i in robots one unit in the specified direction.
    ///
    /// Returns true on success, false if move is not possible.
    pub fn move_bot(&mut self, i: usize, dir: Direction) -> bool {
        let origin: Coord = self.robots[i].coord;
        let target: (Direction, Coord) = self.step(dir, origin);

        if self.is_occupied(target.1) {
            return false;
        }

        // Update origin tile to be empty, update target to hold robot.
        self.tiles[self.coor_to_index(origin)].1 = -1;
        self.tiles[self.coor_to_index(target.1)].1 = i as i32;

        // Update robot's internal coordinates
        self.robots[i].coord = target.1;

        true
    }

    /// Removes 10 units of resource from the tile occupied by the passed robot. If less than 10
    /// units are available, it will remove however many are left and add that to the resources
    /// contained by the robot.
    pub fn mine(&mut self, i: usize) {
        let index: usize = self.coor_to_index(self.robots[i].coord);
        if self.tiles[index].0 < 10 {
            self.robots[i].contained_resources += self.tiles[index].0;
            self.tiles[index].0 = 0;
        } else {
            self.robots[i].contained_resources += 10;
            self.tiles[index].0 -= 10;
        }
    }

    /// Returns the actual count of bots contained within the tiles array
    pub fn bot_count(&self) -> usize {
        let mut count: usize = 0;
        for i in 0..self.tiles.len() {
            if self.tiles[i].1 != -1 {
                count += 1;
            }
        }

        count
    }

    /// Displays the current state of the planet.
    ///
    /// First row displays the "top, id:5" and "back, id:2" face of the planet.
    /// Second row displays the "left, id:1", "bottom, id:0", and "right, id:3" face of the planet.
    /// Third row displays the "front, id:4" face of the planet.
    pub fn display(&mut self) {
        // Clear terminal, hide cursor
        print!("\x1B[H\x1B[?25l");

        // print grid labels
        print!("Back  ");
        for _ in 0..((self.size * 2) - 3) {
            print!(" ");
        }
        println!("Top   ");

        // First row display loop
        for i in 0..self.size {
            // print row from face 5
            for j in 0..self.size {
                if self.is_occupied(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Back,
                }) {
                    let bot_index: usize = self.tiles
                        [self.raw_coor_to_index(j, self.size - 1 - i, Face::Back)]
                    .1 as usize;
                    if self.robots[bot_index].lifetime > 0 {
                        let lifetime = cmp::min(self.robots[bot_index].lifetime, 255) as u8;
                        print!("{}", BOT_ICON.truecolor(255, lifetime, lifetime));
                    } else {
                        print!("{}", DEATH_ICON.red());
                    }
                } else if self.tiles[self.raw_coor_to_index(j, self.size - 1 - i, Face::Back)].0
                    == 0
                {
                    print!("{}", EMPTY_ICON);
                } else {
                    let mut rsrc = self.tiles[self.coor_to_index(Coord {
                        x: j,
                        y: self.size - 1 - i,
                        f: Face::Back,
                    })]
                    .0 as f32;
                    rsrc /= self.init_rsrc as f32;
                    rsrc *= 255.0;
                    let rsrc_i = rsrc.clamp(0.0, 255.0) as u8;
                    print!("{}", TILE_ICON.truecolor(255 - rsrc_i, 255, 255 - rsrc_i));
                }
            }

            // print spacer
            print!("   ");

            // print row from face 2
            for j in 0..self.size {
                if self.is_occupied(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Top,
                }) {
                    let bot_index: usize = self.tiles
                        [self.raw_coor_to_index(j, self.size - 1 - i, Face::Top)]
                    .1 as usize;
                    if self.robots[bot_index].lifetime > 0 {
                        let lifetime = cmp::min(self.robots[bot_index].lifetime, 255) as u8;
                        print!("{}", BOT_ICON.truecolor(255, lifetime, lifetime));
                    } else {
                        print!("{}", DEATH_ICON.red());
                    }
                } else if self.tiles[self.coor_to_index(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Top,
                })]
                .0 == 0
                {
                    print!("{}", EMPTY_ICON);
                } else {
                    let mut rsrc = self.tiles[self.coor_to_index(Coord {
                        x: j,
                        y: self.size - 1 - i,
                        f: Face::Top,
                    })]
                    .0 as f32;
                    rsrc /= self.init_rsrc as f32;
                    rsrc *= 255.0;
                    let rsrc_i = rsrc.clamp(0.0, 255.0) as u8;
                    print!("{}", TILE_ICON.truecolor(255 - rsrc_i, 255, 255 - rsrc_i));
                }
            }

            // Next line
            println!();
        }

        // print row spacer
        print!("\n\n");

        // print grid labels
        print!("Left  ");
        for _ in 0..((self.size * 2) - 3) {
            print!(" ");
        }
        print!("Front ");
        for _ in 0..((self.size * 2) - 3) {
            print!(" ");
        }
        println!("Right ");

        // Second row display loop
        for i in 0..self.size {
            // print row from face 1
            for j in 0..self.size {
                if self.is_occupied(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Left,
                }) {
                    let bot_index: usize = self.tiles
                        [self.raw_coor_to_index(j, self.size - 1 - i, Face::Left)]
                    .1 as usize;
                    if self.robots[bot_index].lifetime > 0 {
                        let lifetime = cmp::min(self.robots[bot_index].lifetime, 255) as u8;
                        print!("{}", BOT_ICON.truecolor(255, lifetime, lifetime));
                    } else {
                        print!("{}", DEATH_ICON.red());
                    }
                } else if self.tiles[self.coor_to_index(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Left,
                })]
                .0 == 0
                {
                    print!("{}", EMPTY_ICON);
                } else {
                    let mut rsrc = self.tiles[self.coor_to_index(Coord {
                        x: j,
                        y: self.size - 1 - i,
                        f: Face::Left,
                    })]
                    .0 as f32;
                    rsrc /= self.init_rsrc as f32;
                    rsrc *= 255.0;
                    let rsrc_i = rsrc.clamp(0.0, 255.0) as u8;
                    print!("{}", TILE_ICON.truecolor(255 - rsrc_i, 255, 255 - rsrc_i));
                }
            }

            // print spacer
            print!("   ");

            // print row from face 0
            for j in 0..self.size {
                if self.is_occupied(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Front,
                }) {
                    let bot_index: usize = self.tiles
                        [self.raw_coor_to_index(j, self.size - 1 - i, Face::Front)]
                    .1 as usize;
                    if self.robots[bot_index].lifetime > 0 {
                        let lifetime = cmp::min(self.robots[bot_index].lifetime, 255) as u8;
                        print!("{}", BOT_ICON.truecolor(255, lifetime, lifetime));
                    } else {
                        print!("{}", DEATH_ICON.red());
                    }
                } else if self.tiles[self.coor_to_index(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Front,
                })]
                .0 == 0
                {
                    print!("{}", EMPTY_ICON);
                } else {
                    let mut rsrc = self.tiles[self.coor_to_index(Coord {
                        x: j,
                        y: self.size - 1 - i,
                        f: Face::Front,
                    })]
                    .0 as f32;
                    rsrc /= self.init_rsrc as f32;
                    rsrc *= 255.0;
                    let rsrc_i = rsrc.clamp(0.0, 255.0) as u8;
                    print!("{}", TILE_ICON.truecolor(255 - rsrc_i, 255, 255 - rsrc_i));
                }
            }

            // print spacer
            print!("   ");

            // print row from face 3
            for j in 0..self.size {
                if self.is_occupied(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Right,
                }) {
                    let bot_index: usize = self.tiles
                        [self.raw_coor_to_index(j, self.size - 1 - i, Face::Right)]
                    .1 as usize;
                    if self.robots[bot_index].lifetime > 0 {
                        let lifetime = cmp::min(self.robots[bot_index].lifetime, 255) as u8;
                        print!("{}", BOT_ICON.truecolor(255, lifetime, lifetime));
                    } else {
                        print!("{}", DEATH_ICON.red());
                    }
                } else if self.tiles[self.coor_to_index(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Right,
                })]
                .0 == 0
                {
                    print!("{}", EMPTY_ICON);
                } else {
                    let mut rsrc = self.tiles[self.coor_to_index(Coord {
                        x: j,
                        y: self.size - 1 - i,
                        f: Face::Right,
                    })]
                    .0 as f32;
                    rsrc /= self.init_rsrc as f32;
                    rsrc *= 255.0;
                    let rsrc_i = rsrc.clamp(0.0, 255.0) as u8;
                    print!("{}", TILE_ICON.truecolor(255 - rsrc_i, 255, 255 - rsrc_i));
                }
            }

            // Next line
            println!();
        }

        // print row spacer
        print!("\n\n");

        // print grid label
        for _ in 0..((self.size * 2) + 3) {
            print!(" ");
        }
        println!("Bottom");

        // Third row display loop
        for i in 0..self.size {
            // print spaces for alignment with center grid.
            for _ in 0..self.size {
                print!("  ");
            }

            // print spacer
            print!("   ");

            // print row from face 4
            for j in 0..self.size {
                if self.is_occupied(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Bottom,
                }) {
                    let bot_index: usize = self.tiles
                        [self.raw_coor_to_index(j, self.size - 1 - i, Face::Bottom)]
                    .1 as usize;
                    if self.robots[bot_index].lifetime > 0 {
                        let lifetime = cmp::min(self.robots[bot_index].lifetime, 255) as u8;
                        print!("{}", BOT_ICON.truecolor(255, lifetime, lifetime));
                    } else {
                        print!("{}", DEATH_ICON.red());
                    }
                } else if self.tiles[self.coor_to_index(Coord {
                    x: j,
                    y: self.size - 1 - i,
                    f: Face::Bottom,
                })]
                .0 == 0
                {
                    print!("{}", EMPTY_ICON);
                } else {
                    let mut rsrc = self.tiles[self.coor_to_index(Coord {
                        x: j,
                        y: self.size - 1 - i,
                        f: Face::Bottom,
                    })]
                    .0 as f32;
                    rsrc /= self.init_rsrc as f32;
                    rsrc *= 255.0;
                    let rsrc_i = rsrc.clamp(0.0, 255.0) as u8;
                    print!("{}", TILE_ICON.truecolor(255 - rsrc_i, 255, 255 - rsrc_i));
                }
            }

            // Next line
            println!();
        }

        let real_count: usize = self.bot_count();
        println!(
            "\nBot Count: {:4}, Lifetime: {:4}, Cost: {:4}, Richness: {:4}, Vision Radius: {:2}",
            real_count, self.lifetime, self.cost, self.init_rsrc, self.sight_dist
        );
        println!("Use CTRL + C to Exit");
    }
}

/// Restores console upon exiting program
impl Drop for Planet {
    fn drop(&mut self) {
        print!("\x1B[?25h");
        io::stdout().flush().unwrap();
    }
}

/// A Robot structure which can inhabit the planet.
#[derive(Debug, Clone)]
pub struct Robot {
    coord: Coord,
    contained_resources: usize,
    lifetime: i32,
    last_dir: Direction,
}

impl Robot {
    pub fn new(x: usize, y: usize, f: Face, lifetime: i32) -> Self {
        Self {
            coord: Coord { x, y, f },
            contained_resources: 0,
            lifetime,
            last_dir: Direction::Undetermined,
        }
    }

    /// Determines an action to take from information passed to the struct and configurable odds.
    ///
    /// Returns an action to be taken. Will return Intention::Mind when no other option is
    /// available.
    pub fn choose_action(
        &self,
        tile_rsrc: usize,
        enclosed_sides: usize,
        living_neighbors: usize,
        cost: usize,
    ) -> Intention {
        let mut actions = Vec::new();
        let mut rng = rand::rng();

        if enclosed_sides < 4 && rng.random_range(1..=100) <= MOVE_PROPENSITY {
            actions.push(Intention::Move);
        }

        if self.contained_resources >= cost && rng.random_range(1..=100) <= MAKE_PROPENSITY {
            actions.push(Intention::Make);
        }

        if tile_rsrc > 0 && rng.random_range(1..=100) <= MINE_PROPENSITY {
            actions.push(Intention::Mine);
        }

        if living_neighbors > 0 && rng.random_range(1..=100) <= MAUL_PROPENSITY {
            actions.push(Intention::Maul);
        }

        if actions.is_empty() {
            actions.push(Intention::Mind);
        }

        *actions.choose(&mut rng).unwrap()
    }
}
