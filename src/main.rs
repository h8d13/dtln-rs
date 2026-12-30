// The module is driven from JS through the extern "C" functions in wasm.rs, so
// main is empty (and dtln_pre.js sets noInitialRun).
mod constants;
mod dtln_engine;
mod dtln_utilities;
mod tflite;
mod wasm;

fn main() {}
