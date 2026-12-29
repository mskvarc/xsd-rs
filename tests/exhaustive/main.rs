//! Checks over whole value spaces, which take minutes in a release build.
//!
//! A debug build is slow and runs with every other test, so it takes a sample of each value space.

mod canonical_map;
mod date_time_pairs;
mod date_time_sums;
#[path = "../properties/date_time_type.rs"]
mod date_time_type;
mod floating_point;
mod middle;
mod natural;
mod plus_duration;
mod random;
#[path = "../properties/seven_properties.rs"]
mod seven_properties;
#[path = "../../src/kernel/tests/shard.rs"]
mod shard;
mod share;
