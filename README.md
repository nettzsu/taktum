# taktum

<p align="left">
  <img src="https://img.shields.io/badge/Rust-black?style=plastic&logo=rust&logoColor=white" width=67 alt="Rust">
  <img src="https://img.shields.io/badge/DSP-metronome-orange?style=plastic" alt="DSP">
  <img src="https://img.shields.io/badge/Nix-flake-white?style=plastic&logo=nixos&logoColor=white" alt="Nix">
  <img src="https://img.shields.io/badge/license-MIT-green?style=plastic" alt="MIT">
</p>

> A simple, lightweight, and _blazingly fast_ terminal metronome.

Built as a personal project to explore Rust, digital signal processing (DSP), and audio programming.

Currently in development.

## Features

Taktum provides configurable tempo and beats per measure with an accented downbeat. It uses custom sine wave synthesis with an amplitude envelope and sample-based timing for consistent playback. The project also includes native Nix flake support.

## Installation

### Nix

Run directly:

```sh
nix run github:nettzsu/taktum
```

Install into your profile:

```sh
nix profile install github:nettzsu/taktum
```

### Cargo

On Linux, ALSA development libraries and `pkg-config` are required.

```sh
cargo install --git https://github.com/nettzsu/taktum
```

## Usage

```sh
taktum --tempo 120 --beats 4
```

Or use short options:

```sh
taktum -t 120 -b 4
```

Run `taktum --help` for available options.
