# Linux development and validation image: Rust toolchain (+ Windows GNU cross target),
# the shells exercised by the shell integration, and the original Python thefuck
# (the porting reference) for differential checks.
#
#   docker build -t thefuck-rs-dev dev
#   docker run --rm -v "$PWD:/work" thefuck-rs-dev cargo test
FROM rust:1-bookworm
RUN apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
      gcc-mingw-w64-x86-64 python3 python3-pip python3-venv bash zsh fish tcsh git procps bsdextrautils \
    && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-pc-windows-gnu && rustup component add clippy rustfmt
ARG THEFUCK_COMMIT=c7e7e1d884d3bb241ea6448f72a989434c2a35ec
RUN git clone -q https://github.com/nvbn/thefuck /ref/thefuck && git -C /ref/thefuck checkout -q "$THEFUCK_COMMIT" \
    && python3 -m venv /ref/venv \
    && /ref/venv/bin/pip install -q -e /ref/thefuck "pytest==7.4.4" "pytest-mock==3.12.0" mock "pexpect==4.9.0"
ENV CARGO_TARGET_DIR=/target
WORKDIR /work
