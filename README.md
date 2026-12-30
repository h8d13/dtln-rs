# dtln-rs

Near real-time noise suppression for the browser, in a single AudioWorklet file.
Written in Rust, compiled to WebAssembly.

Forked from [DataDog/dtln-rs](https://github.com/DataDog/dtln-rs).

## Building

The only requirement is `podman` or `docker`. 

Which writes `dtln-processor.js` to the current directory:

```sh
podman build -o . .
# or
docker build -f Containerfile -o . .
```

TensorFlow Lite is built from source. Versions are pinned in the [Containerfile](Containerfile).

## Usage

```js
const context = new AudioContext({ sampleRate: 16000 });
await context.audioWorklet.addModule("/dtln-processor.js");
const node = new AudioWorkletNode(context, "DtlnProcessor", {
  // Only the first channel is processed, so have the browser downmix to mono.
  channelCount: 1,
  channelCountMode: "explicit",
  outputChannelCount: [1],
});
node.port.onmessage = ({ data }) => console.log(data); // "ready:16000:native"
```

The models run at 16 kHz mono. At any other context sample rate the worklet resamples internally. 
It outputs silence until it posts the `ready:` message.

### Models

`model/` holds the quantized pretrained models from the [original DTLN repository](https://github.com/breizhn/DTLN/tree/master/pretrained_model) 

## Layout

- `src/`: the DTLN engine, and the functions exported to JS (`wasm.rs`)
- `dtln_pre.js`, `dtln_post.js`: added around the Emscripten output, provide `DtlnPlugin`
- `dtln_worklet.js`: the `DtlnProcessor` AudioWorklet class
- `tflite_ops.cc`: the TensorFlow Lite operators to include, update it if the models change

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
