use std::path::{Path, PathBuf};

use clap::Parser;
use dmxctl::{DEFAULT_BASE_PATH, Universe, read_universe, write_universe};

/// dmxctl — a system-wide DMX512 control utility.
///
/// This CLI manages DMX universes persistently on disk and allows
/// reading and modifying individual channels or entire universes.
///
/// The universe state is stored as raw bytes and survives multiple
/// invocations of the tool.
#[derive(Debug, clap::Parser)]
#[command(version, about, long_about)]
struct Cli {
    /// Serial port of the DMX512 adapter (e.g. /dev/ttyUSB0)
    ///
    /// This identifies the adapter and is also used as part of the
    /// on-disk universe path.
    port: Option<String>,

    /// Enable CBMS mode (currently reserved / not implemented)
    #[arg(short, long, default_value_t = false)]
    cbms: bool,

    /// Base directory for persistent DMX universe state
    ///
    /// Defaults to `/var/lib/dmx`.
    #[arg(short, long)]
    state_path: Option<PathBuf>,

    /// Universe-level command
    #[command(subcommand)]
    command: Option<UniverseCli>,
}

/// Commands operating on a full DMX universe.
#[derive(Debug, clap::Subcommand)]
enum UniverseCli {
    /// Operate on a single DMX channel
    Channel {
        /// DMX channel number (1–512)
        #[arg(short, long)]
        channel: usize,

        /// Channel-level command
        #[command(subcommand)]
        command: ChannelCli,
    },

    /// Print the complete universe state
    ///
    /// The output format depends on the `Display` implementation
    /// of `Universe`.
    Get,

    /// Replace the complete universe with raw byte data
    ///
    /// Expects up to 512 bytes. Missing bytes are interpreted as 0.
    Set {
        /// Raw DMX channel data (0–255)
        data: Vec<u8>,
    },
}

/// Commands operating on a single DMX channel.
#[derive(Debug, clap::Subcommand)]
enum ChannelCli {
    /// Set a DMX channel to a specific value
    Set {
        /// Channel value (0–255)
        #[arg(short, long)]
        value: u8,
    },

    /// Get the current value of a DMX channel
    Get,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let base_path = cli.state_path.unwrap_or(PathBuf::from(DEFAULT_BASE_PATH));

    if cli.cbms {
        return;
    }

    let Some(port) = cli.port else {
        eprintln!("Missing serial port option");
        std::process::exit(64)
    };

    let Some(command) = cli.command else {
        eprintln!("Missing arguments");
        std::process::exit(64)
    };

    match command {
        UniverseCli::Channel { channel, command } => match command {
            ChannelCli::Set { value } => set_channel(port, channel, value, base_path),
            ChannelCli::Get => get_channel(port, channel, base_path),
        },
        UniverseCli::Get => {
            let universe = get_universe(&port, base_path);
            println!("{}", universe);
        }
        UniverseCli::Set { data } => {
            let mut arr = [0u8; 512];
            arr.copy_from_slice(&data[0..512]);
            if let Err(err) = write_universe(&base_path, &port, &Universe(arr)) {
                eprintln!("IOError while writing universe `{}`: {}", port, err);
                std::process::exit(74)
            }
        }
    };
}

fn set_channel<P: AsRef<Path>>(port: String, channel: usize, value: u8, base_path: P) {
    let mut universe = get_universe(&port, &base_path);
    universe.0[channel - 1] = value;
    if let Err(err) = write_universe(&base_path, &port, &universe) {
        eprintln!("IOError while writing universe `{}`: {}", port, err);
        std::process::exit(74)
    }
}

fn get_channel<P: AsRef<Path>>(port: String, channel: usize, base_path: P) {
    let universe = get_universe(&port, base_path);

    let value = universe.0[channel - 1];
    println!("{}", value);
}

fn get_universe<P: AsRef<Path>>(port: &str, base_path: P) -> Universe {
    let universe = match read_universe(&base_path, port) {
        Ok(universe) => universe,
        Err(err) => {
            eprintln!("IOError while reading universe `{}`: {}", port, err);
            std::process::exit(74)
        }
    };

    universe
}
