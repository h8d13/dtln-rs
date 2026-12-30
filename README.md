# dtln-rs

dtln-rs provides near real-time noise suppression for audio in the browser.

It runs the [DTLN](https://github.com/breizhn/DTLN) (Dual-Signal Transformation LSTM Network) models with TensorFlow Lite, compiled from Rust to WebAssembly and packaged as a single self-contained AudioWorklet file. This is a fork of [DataDog/dtln-rs](https://github.com/DataDog/dtln-rs) without the native macOS/Node module.

## Building

The only requirement is podman or docker. This writes `dtln-processor.js` to the current directory:

```sh
podman build -o . .
# or
docker build -f Containerfile -o . .
```

The Emscripten and Rust versions are pinned in the [Containerfile](Containerfile).

### Models

Both sets are the pretrained models from the original DTLN repository (MIT License, Copyright (c) 2020 Nils L. Westhausen), under their original names.

| Files | Size | Build |
| --- | --- | --- |
| `model/model_quant_{1,2}.tflite` | 1.0 MB | default |
| `model/model_{1,2}.tflite` | 4.0 MB | `--build-arg FEATURES=full-model` |

The full models take about 5x more CPU. DTLN processes one 512-sample block every 32 ms, but the whole block runs inside a single 8 ms audio callback, so slower machines may drop audio with them.

## Usage

```js
const context = new AudioContext({ sampleRate: 16000 });
await context.audioWorklet.addModule("/dtln-processor.js");
const node = new AudioWorkletNode(context, "DtlnProcessor");
node.port.onmessage = ({ data }) => console.log(data); // "ready:16000:native"
```

The models run at 16 kHz mono. At any other context sample rate the worklet resamples internally. It outputs silence until it posts the `ready:` message.

## Layout

- `src/`: the DTLN engine, and the functions exported to JS (`wasm.rs`)
- `dtln_pre.js`, `dtln_post.js`: added around the Emscripten output, provide `DtlnPlugin`
- `dtln_worklet.js`: the `DtlnProcessor` AudioWorklet class
- `tflite/`: prebuilt TensorFlow Lite for wasm

## Contributing

We welcome contributions to the dtln-rs project! If you would like to contribute, please follow these steps:

1. Fork the repository.
2. Create a new branch for your feature or bugfix.
3. Make your changes and commit them with clear and concise messages.
4. Push your changes to your fork.
5. Submit a pull request to the main repository.

Please ensure that your code adheres to the project's coding standards and includes appropriate tests.

## Support

If you encounter any issues or have questions, please open an issue in the GitHub repository. We will do our best to assist you.

## Author

Jason Thomas

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
