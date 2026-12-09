//! Ben Moritz, benmo@pdx.edu
//! Intro to Rust, Final Project, Unit Tests
//! Planet of the Rust Bots

use crate::Planet;
use crate::PlanetError;

#[test]
pub fn grid_handoff_test() -> Result<(), PlanetError> {
    let p = Planet::new(20, 100, 10)?;
    // Valid
    assert_eq!(p.grid_handoff(0, 0), 2);
    assert_eq!(p.grid_handoff(0, 1), 3);
    assert_eq!(p.grid_handoff(0, 2), 4);
    assert_eq!(p.grid_handoff(0, 3), 1);
    assert_eq!(p.grid_handoff(1, 0), 2);
    assert_eq!(p.grid_handoff(1, 1), 0);
    assert_eq!(p.grid_handoff(1, 2), 4);
    assert_eq!(p.grid_handoff(1, 3), 5);
    assert_eq!(p.grid_handoff(2, 0), 5);
    assert_eq!(p.grid_handoff(2, 1), 3);
    assert_eq!(p.grid_handoff(2, 2), 0);
    assert_eq!(p.grid_handoff(2, 3), 1);
    assert_eq!(p.grid_handoff(3, 0), 2);
    assert_eq!(p.grid_handoff(3, 1), 5);
    assert_eq!(p.grid_handoff(3, 2), 4);
    assert_eq!(p.grid_handoff(3, 3), 0);
    assert_eq!(p.grid_handoff(4, 0), 0);
    assert_eq!(p.grid_handoff(4, 1), 3);
    assert_eq!(p.grid_handoff(4, 2), 5);
    assert_eq!(p.grid_handoff(4, 3), 1);
    assert_eq!(p.grid_handoff(5, 0), 2);
    assert_eq!(p.grid_handoff(5, 1), 3);
    assert_eq!(p.grid_handoff(5, 2), 4);
    assert_eq!(p.grid_handoff(5, 3), 1);

    // Invalid
    assert_eq!(p.grid_handoff(8, 0), 6);
    assert_eq!(p.grid_handoff(3, 45), 6);
    assert_eq!(p.grid_handoff(19, 110), 6);

    Ok(())
}

#[test]
pub fn shift_test() -> Result<(), PlanetError> {
    let p = Planet::new(20, 100, 10)?;
    assert_eq!(p.shift(1, 1, 1, -1, -1), (0, 0, 1));
    assert_eq!(p.shift(5, 7, 5, 10, 5), (15, 12, 5));
    assert_eq!(p.shift(19, 19, 4, 1, 1), (0, 0, 3));
    assert_eq!(p.shift(0, 0, 0, -1, -1), (19, 19, 4));
    assert_eq!(p.shift(0, 0, 2, 20, 20), (0, 0, 0));
    assert_eq!(p.shift(1, 1, 1, 114, 0), (0, 1, 0));
    assert_eq!(p.shift(1, 1, 1, 0, 66), (0, 0, 0));

    Ok(())
}
