# Checks and builds the bridge without installing Rust. The result goes to a folder with docker build --output:
#   docker build --target linux --output artifacts .      formats, lints, tests and builds for Linux
#   docker build --target windows --output artifacts .    builds for Windows
FROM rust:1.95-bookworm AS toolchain
RUN apt-get update && apt-get install -y --no-install-recommends cmake gcc-mingw-w64-x86-64-posix \
    && rm -rf /var/lib/apt/lists/* && rustup target add x86_64-pc-windows-gnu && rustup component add clippy rustfmt
# The voice library of the calls is compiled with stack checks, which MinGW keeps in a library of its own (inside the executable).
ENV CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc-posix CARGO_TARGET_DIR=/target \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-arg=-l:libssp.a -C link-arg=-lmsvcrt -C link-arg=-ladvapi32 -C link-arg=-lkernel32"
WORKDIR /src

FROM toolchain AS sources
COPY . .

FROM sources AS linux-build
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/target,id=whatsapp-bridge-linux \
    cargo fmt --check && cargo clippy --release --locked --all-targets -- -D warnings \
    && cargo test --release --locked && cargo build --release --locked \
    && install -D /target/release/whatsapp-bridge /out/whatsapp-bridge

FROM sources AS windows-build
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/target,id=whatsapp-bridge-windows \
    cargo build --release --locked --target x86_64-pc-windows-gnu \
    && install -D /target/x86_64-pc-windows-gnu/release/whatsapp-bridge.exe /out/whatsapp-bridge.exe

FROM scratch AS linux
COPY --from=linux-build /out/ /

FROM scratch AS windows
COPY --from=windows-build /out/ /
