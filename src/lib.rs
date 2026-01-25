//! # dmxctl
//!
//! `dmxctl` is a system-level DMX512 control library with a persistent
//! universe state stored on disk.
//!
//! The library is designed to be used by a CLI frontend as well as by other
//! applications that need reliable, system-wide DMX state handling.
//!
//! ## Design
//!
//! - **Persistent universe state**
//!   Each DMX universe is stored as a raw 512-byte file on disk, allowing
//!   multiple tools or invocations to share state.
//!
//! - **Filesystem-backed**
//!   Universes are stored under a configurable base path (by default
//!   `/var/lib/dmx`), following Linux filesystem conventions.
//!
//! - **Stateless transmission**
//!   Writing a universe both updates the on-disk state and immediately
//!   transmits the full universe via a DMX512-compatible serial adapter.
//!
//! ## Safety and correctness
//!
//! DMX512 requires that the full universe is transmitted on every frame.
//! This library therefore always sends all 512 channels, even if only a
//! single channel has changed.
//!
//! ## Platform support
//!
//! This implementation targets Unix-like systems with serial device support
//! (e.g. Linux) and assumes a DMX512 adapter compatible with standard serial
//! interfaces.
//!
//! ## Example
//!
//! ```no_run
//! use dmxctl::{Universe, write_universe, DEFAULT_BASE_PATH};
//!
//! let mut data = [0u8; 512];
//! data[0] = 255; // channel 1 at full brightness
//!
//! let universe = Universe(data);
//! write_universe(DEFAULT_BASE_PATH, "/dev/ttyUSB0", &universe).unwrap();
//! ```
use std::{
    ffi::OsStr,
    fmt::Display,
    fs,
    path::{Path, PathBuf},
};

use dmx::DmxTransmitter;

#[cfg(feature = "cbms")]
pub mod cbms;

/// Default base path used to store persistent DMX universe state.
///
/// Each DMX adapter gets its own directory under this path, named after
/// the serial device (e.g. `/dev/ttyUSB0`), containing a `universe` file with
/// exactly 512 bytes.
pub const DEFAULT_BASE_PATH: &str = "/var/lib/dmx";

/// A full DMX512 universe.
///
/// A universe consists of exactly 512 channels, each represented as a
/// single byte (`0..=255`).
///
/// The universe is always treated as a complete snapshot; partial updates
/// are not supported at the protocol level.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Universe(pub [u8; 512]);

impl Display for Universe {
    /// Formats the universe as a human-readable hexadecimal dump.
    ///
    /// Bytes are printed as two-digit uppercase hex values, grouped in
    /// rows of 16 bytes.
    ///
    /// This format is intended for debugging and inspection.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, byte) in self.0.iter().enumerate() {
            write!(f, "{:02X} ", byte)?;
            if (i + 1) % 16 == 0 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// Writes a DMX universe to disk and transmits it via the specified DMX adapter.
///
/// This function performs the following steps:
///
/// 1. Resolves the universe path for the given adapter
/// 2. Persists the universe as a 512-byte file
/// 3. Opens the DMX serial port
/// 4. Transmits the full universe as a DMX512 packet
///
/// # Errors
///
/// Returns an `std::io::Error` if:
/// - The universe directory cannot be created
/// - The universe file cannot be written
/// - The serial port cannot be opened
/// - The DMX packet transmission fails
pub fn write_universe<P: AsRef<Path>, D: AsRef<OsStr> + ?Sized>(
    base_path: P,
    port: &D,
    universe: &Universe,
) -> std::io::Result<()> {
    let path = universe_path(base_path, port)?;
    write_universe_file(path, universe)?;
    let mut port = dmx::open_serial(port)?;
    port.send_dmx_packet(&universe.0)?;
    Ok(())
}

/// Resolves the filesystem path for a universe associated with a DMX adapter.
///
/// The resulting directory structure is:
///
/// ```text
/// <base_path>/<port>/universe
/// ```
///
/// The directory is created if it does not already exist.
pub fn read_universe<P: AsRef<Path>, D: AsRef<OsStr> + ?Sized>(
    base_path: P,
    port: &D,
) -> std::io::Result<Universe> {
    let path = universe_path(base_path, port)?;
    read_universe_file(path)
}

fn universe_path<P: AsRef<Path>, D: AsRef<OsStr> + ?Sized>(
    base_path: P,
    port: &D,
) -> std::io::Result<PathBuf> {
    let base = &base_path.as_ref().join(Path::new(port.into()));
    fs::create_dir_all(base)?;
    Ok(base.join("universe"))
}

fn read_universe_file<P: AsRef<Path>>(path: P) -> std::io::Result<Universe> {
    let data = fs::read(path)?;
    let mut universe = [0u8; 512];
    let len = std::cmp::min(data.len(), 512);
    universe[..len].copy_from_slice(&data[..len]);
    Ok(Universe(universe))
}

fn write_universe_file<P: AsRef<Path>>(path: P, universe: &Universe) -> std::io::Result<()> {
    fs::write(path, universe.0)
}
