# dmxctl

`dmxctl` is a system-wide command line utility for controlling **DMX512**
lighting universes on Linux systems.

It is designed to work with simple USB–DMX adapters (e.g. Enttec Open DMX USB)
and follows Unix filesystem conventions by storing persistent universe state
on disk.

## Features

- System-wide DMX control via CLI
- Persistent DMX universe state stored on disk
- Per-adapter universes
- Read and modify individual DMX channels
- Replace or inspect full universes
- Simple, scriptable interface
- No daemon required

## DMX Model

DMX512 is a **frame-based protocol**.
Each update always transmits the **entire universe** (up to 512 channels).

`dmxctl` therefore maintains a persistent universe state:
- Every command loads the current universe from disk
- Modifies it
- Writes it back
- Optionally transmits it

This allows multiple CLI invocations to cooperate safely.

## Filesystem Layout

By default, `dmxctl` stores universes under: `/var/lib/dmx`

## License

dmxctl - System-wide DMX512 control utility with persistent universe state

Copyright (C) 2026  Julian Siebert

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

This program is distributed in the hope that it will be useful,
but **WITHOUT ANY WARRANTY**; without even the implied warranty of
**MERCHANTABILITY** or **FITNESS FOR A PARTICULAR PURPOSE**. See the
GNU General Public License for more details.

You should have received a copy of the GNU General Public License
along with this program. If not, see <https://www.gnu.org/licenses/>.
