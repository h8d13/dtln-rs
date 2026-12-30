# Builds dtln-processor.js, a self-contained AudioWorklet, into the current
# directory:
#
#   podman build -o . .
#   docker build -f Containerfile -o . .

FROM docker.io/emscripten/emsdk:7.0.5 AS emsdk

# TensorFlow Lite, as static wasm libraries. Its own sources pin the versions of
# all its dependencies, which are downloaded while configuring.
FROM emsdk AS tflite
RUN apt-get update && apt-get install -y --no-install-recommends cmake ninja-build
ADD --checksum=sha256:bab727610c4ba0b825d5d6d6b8c316fe18614dcaef3244394322f3a63968d607 \
      https://github.com/tensorflow/tensorflow/archive/refs/tags/v2.22.1.tar.gz /tensorflow.tar.gz
WORKDIR /build
COPY tflite_ops.cc /
RUN set -e; \
    mkdir tensorflow; \
    tar -xzf /tensorflow.tar.gz -C tensorflow --strip-components=1; \
    cp /tflite_ops.cc tensorflow/tensorflow/lite/core/create_op_resolver_with_builtin_ops.cc; \
    fetch="-DOVERRIDABLE_FETCH_CONTENT_GIT_REPOSITORY_AND_TAG_TO_URL=ON"; \
    # flatc runs during the build, so it is built for the host first.
    cmake -G Ninja -S tensorflow/tensorflow/lite/tools/cmake/native_tools/flatbuffers -B host \
      -DCMAKE_BUILD_TYPE=Release $fetch; \
    cmake --build host; \
    emcmake cmake -G Ninja -S tensorflow/tensorflow/lite/c -B wasm \
      -DCMAKE_BUILD_TYPE=Release $fetch \
      -DCMAKE_C_FLAGS="-msimd128" \
      -DCMAKE_CXX_FLAGS="-msimd128 -fno-exceptions -DFLATBUFFERS_LOCALE_INDEPENDENT=0" \
      -DTENSORFLOW_SOURCE_DIR=/build/tensorflow \
      -DTFLITE_HOST_TOOLS_DIR=/build/host \
      -DTFLITE_C_BUILD_SHARED_LIBS=OFF \
      -DTFLITE_ENABLE_EXTERNAL_DELEGATE=OFF \
      -DTFLITE_ENABLE_MMAP=OFF \
      -DTFLITE_ENABLE_NNAPI=OFF \
      -DTFLITE_ENABLE_XNNPACK=OFF; \
    cmake --build wasm --target tensorflowlite_c; \
    mkdir /tflite; \
    find wasm -name '*.a' -exec cp -t /tflite {} +; \
    rm -rf /build/*

FROM emsdk AS build
ENV PATH="/root/.cargo/bin:${PATH}"
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal \
      --default-toolchain 1.101.0 --target wasm32-unknown-emscripten
WORKDIR /src
COPY --from=tflite /tflite tflite
COPY . .
RUN cargo build --release --locked --target wasm32-unknown-emscripten
RUN cat target/wasm32-unknown-emscripten/release/dtln-rs.js dtln_worklet.js > dtln-processor.js

FROM scratch
COPY --from=build /src/dtln-processor.js /
