# Builds dtln-processor.js, a self-contained AudioWorklet, into the current
# directory:
#
#   podman build -o . .
#   docker build -f Containerfile -o . .
#
# Add --build-arg FEATURES=full-model to embed the full-size models.

FROM docker.io/emscripten/emsdk:7.0.5 AS build
ENV PATH="/root/.cargo/bin:${PATH}"
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal \
      --default-toolchain 1.101.0 --target wasm32-unknown-emscripten
WORKDIR /src
COPY . .
ARG FEATURES=
RUN cargo build --release --locked --target wasm32-unknown-emscripten --features "$FEATURES"
RUN cat target/wasm32-unknown-emscripten/release/dtln-rs.js dtln_worklet.js > dtln-processor.js

FROM scratch
COPY --from=build /src/dtln-processor.js /
