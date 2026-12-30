// FFI Wrappers and raw interfaces to DTLN engine.
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::io::Result;
use std::sync::Mutex;

use crate::constants::DTLN_BLOCK_SHIFT;
use crate::dtln_engine::{dtln_create, dtln_denoise, DtlnEngine};

// One engine step, so that no more audio is buffered than needed.
const WASM_AUDIO_BLOCK_SIZE: usize = DTLN_BLOCK_SHIFT;

#[allow(non_camel_case_types)]
#[repr(C)]
struct audio_buffer {
    data: [f32; WASM_AUDIO_BLOCK_SIZE],
}

static ENGINE_MAP: Lazy<Mutex<HashMap<u32, DtlnEngine>>> = Lazy::new(|| Mutex::new(HashMap::new()));
static AUDIO_BUFFER_MAP: Lazy<Mutex<HashMap<u32, audio_buffer>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
// Ids start at 1 so that a handle is always truthy in JS.
static CURRENT_MAP_ID: Lazy<Mutex<u32>> = Lazy::new(|| Mutex::new(1));

/**
 * Create a new DtlnEngine and return a unique id for it.
 */
pub fn dtln_create_global() -> u32 {
    let mut engine_map = ENGINE_MAP.lock().unwrap();
    let mut memory_map = AUDIO_BUFFER_MAP.lock().unwrap();

    let engine = dtln_create();
    let id = *CURRENT_MAP_ID.lock().unwrap();
    *CURRENT_MAP_ID.lock().unwrap() += 1;

    let Some(engine) = engine else {
        panic!("Failed to create DtlnEngine");
    };

    engine_map.insert(id, engine);
    memory_map.insert(
        id,
        audio_buffer {
            data: [0.0; WASM_AUDIO_BLOCK_SIZE],
        },
    );
    id
}

pub fn dtln_destroy_global(id: u32) {
    let mut engine_map = ENGINE_MAP.lock().unwrap();
    let mut memory_map = AUDIO_BUFFER_MAP.lock().unwrap();

    engine_map.remove(&id);
    memory_map.remove(&id);
}

pub fn dtln_get_audio_buffer_raw_ptr(id: u32) -> *const f32 {
    let mut memory_map = AUDIO_BUFFER_MAP.lock().unwrap();
    let buffer = memory_map.get_mut(&id);
    if buffer.is_none() {
        panic!("Audio buffer not found for {}", id);
    }
    let buffer = buffer.unwrap();
    buffer.data.as_ptr()
}

/**
 * Denoise a block of samples.
 * @param id The unique id of the engine to use.
 */
pub fn dtln_denoise_global(id: u32) -> Result<()> {
    let mut engine_map = ENGINE_MAP.lock().unwrap();

    let engine = engine_map.get_mut(&id);
    if engine.is_none() {
        panic!("Engine not found for {}", id);
    }
    let engine = engine.unwrap();

    let mut memory_map = AUDIO_BUFFER_MAP.lock().unwrap();
    let audio_buffer = memory_map.get_mut(&id).unwrap();

    let mut out = [0.0; WASM_AUDIO_BLOCK_SIZE];
    if dtln_denoise(engine, &audio_buffer.data, &mut out).is_ok() {
        audio_buffer.data.copy_from_slice(&out);
        Ok(())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "Failed to denoise",
        ))
    }
}
