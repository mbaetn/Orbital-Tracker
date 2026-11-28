# Orbital Tracker

![Demo](demo.gif)

Implementation of a Satellite Tracker fully made in Rust.

## Overview

Real-time terminal satellite tracker built with **Ratatui** and **Crossterm**, using **SGP4** orbital propagation over **Two-Line Elements (TLE)** fetched from the KeepTrack API (`api.keeptrack.space/v4/sats`), with local caching and error-safe propagation.

## Features

* **Real-Time SGP4 Propagation:** Computes satellite state vectors in real time from TLE sets, filtering out invalid/degenerate orbits safely without crashing the UI.
* **Coordinate Conversion:** Converts SGP4 **TEME** Cartesian coordinates into geodetic `(longitude, latitude)` coordinates (`LongLatCoordinates`) for a given timestamp.
* **2D Radar Map & Zoom View:**
  * Displays the world map background, historical ground track, and other tracked satellites (`+`).
  * Highlights the selected satellite (`🛰️`) with a rotating radar sweep ray.
  * Includes a zoomed map view centered on the active satellite alongside a paginated satellite selection table.
* **Live Filtering & Status Bar:** Press `/` to filter satellites live by name with instant feedback in the bottom status bar.

## Architecture

The project separates TLE ingestion, orbital propagation, coordinate conversion, application state, and terminal rendering into clear modules:


* **`main.rs`:** Initializes the application and runs it.
* **`app.rs`:** Loads environment variables, run the main loop, filtered indices, pagination state, ground track history, and radar sweep angle. It handles keyboard input via Crossterm (`/` search, `Esc`, arrows, `Ctrl+Q`) and updates state on each tick.
* **`api.rs` :** Calls the KeepTrack API, or load TLE data using `tle_cache.josn`
* **`physic.rs`:** Wraps SGP4 propagation from TLE sets to predict satellite positions at any timestamp without repeated API calls. It filters out invalid orbital elements safely and computes the geocentric footprint angle from altitude and minimum elevation.
* **`coordinates.rs`:** Converts SGP4 Cartesian vectors in the inertial TEME frame into spherical/geodetic `(longitude, latitude)` coordinates (`LongLatCoordinates`). It accounts for Earth's rotation over time (`DateTime<Utc>`) so orbital paths and radar beams map accurately onto the globe.
* **`interface.rs`:** Renders the Ratatui interface over Crossterm using a split layout with a 2D map canvas, zoomed view, satellite table, and status bar. It draws historical points, other satellites, the active satellite, and the rotating radar ray.

## Controls

| Key | Action |
| --- | --- |
| `/` | Enter live search mode |
| `Esc` | Clear active filter / exit search mode |
| `↑` / `↓` | Select satellite in the table |
| `←` / `→` | Change table page |
| `Ctrl + Q` | Quit application |

## Build & Run

```bash
cargo run --release
```