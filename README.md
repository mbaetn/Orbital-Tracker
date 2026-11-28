# Orbital Tracker

![Demo](Demo.png)

Implementation of a Satellite Tracker fully made in Rust.

## Overview

Real-time terminal satellite tracker built with **Ratatui** and **Crossterm**, using **SGP4** orbital propagation over **Two-Line Elements (TLE)** fetched from the KeepTrack API (`api.keeptrack.space/v4/sats`), with local caching and error-safe propagation.

## Features

* **Real-Time SGP4 Propagation:** Computes satellite state vectors in real time from TLE sets, filtering out invalid/degenerate orbits safely without crashing the UI.
* **Coordinate Conversion:** Converts SGP4 **TEME** Cartesian coordinates into geodetic `(longitude, latitude)` coordinates for a given timestamp.
* **2D Radar Map & Zoom View:**
  * Displays the world map background, historical ground track, and other tracked satellites (`+`).
  * Highlights the selected satellite (`🛰️`), its visibility **footprint** contour (with antimeridian $\pm 180^\circ$ wrap handling), and a rotating radar sweep ray.
  * Includes a zoomed map view centered on the active satellite alongside a paginated satellite selection table.
* **Live Filtering & Status Bar:** Press `/` to filter satellites live by name with instant feedback in the bottom status bar.

## Physics Notes

* **Geocentric Footprint Angle ($\lambda$):** Computed from Earth radius $R_E$, satellite altitude $h = \|\mathbf{r}\| - R_E$, and a minimum local elevation angle $\varepsilon$:
  $$\lambda = \arccos\!\left(\frac{R_E}{R_E + h}\cos\varepsilon\right) - \varepsilon$$
* **Contour Sampling:** Samples azimuth angles around the satellite's current `(latitude, longitude)` using spherical trigonometry.

## Controls

| Key | Action |
| :--- | :--- |
| `/` | Enter live search mode |
| `Esc` | Clear active filter / exit search mode |
| `↑` / `↓` | Select satellite in the table |
| `←` / `→` | Change table page |
| `Ctrl + Q` | Quit application |

## Build & Run

```bash
cargo run --release