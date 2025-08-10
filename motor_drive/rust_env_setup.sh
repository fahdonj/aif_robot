#!/bin/bash

# Embedded Rust Environment Setup for Ubuntu
# TODO: Migrate to Dockerfile

sudo apt update && sudo apt upgrade -y
sudo apt install -y \
  build-essential \
  pkg-config \
  libudev-dev \
  avr-libc \
  gcc-avr \
  avrdude \
  curl \
  libssl-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
~/.cargo/bin/rustup toolchain install nightly
~/.cargo/bin/cargo +stable install ravedude
~/.cargo/bin/cargo install cargo-generate