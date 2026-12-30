// C FFI bindings to tensorflowlite_c

// Copyright (C) 2020 Scott Lamb <slamb@slamb.org>
// SPDX-License-Identifier: Apache-2.0

use anyhow::Result;

#[repr(C)]
pub struct TfLiteInterpreter {
    _private: [u8; 0],
}
#[repr(C)]
pub struct TfLiteInterpreterOptions {
    _private: [u8; 0],
}
#[repr(C)]
pub struct TfLiteModel {
    _private: [u8; 0],
}
#[repr(C)]
pub struct TfLiteTensor {
    _private: [u8; 0],
}

#[derive(Copy, Clone)]
#[repr(transparent)]
pub struct TfLiteStatus(libc::c_int);

extern "C" {
    pub fn TfLiteModelCreate(model_data: *const u8, model_size: usize) -> *mut TfLiteModel;
    pub fn TfLiteModelDelete(model: *const TfLiteModel);

    pub fn TfLiteInterpreterOptionsSetNumThreads(
        options: *mut TfLiteInterpreterOptions,
        num_threads: i32,
    );

    pub fn TfLiteInterpreterOptionsCreate() -> *mut TfLiteInterpreterOptions;
    pub fn TfLiteInterpreterOptionsDelete(interpreter: *mut TfLiteInterpreterOptions);

    pub fn TfLiteInterpreterCreate(
        model: *const TfLiteModel,
        options: *const TfLiteInterpreterOptions,
    ) -> *mut TfLiteInterpreter;
    pub fn TfLiteInterpreterDelete(interpreter: *mut TfLiteInterpreter);
    pub fn TfLiteInterpreterAllocateTensors(interpreter: *mut TfLiteInterpreter) -> TfLiteStatus;
    pub fn TfLiteInterpreterGetInputTensor(
        interpreter: *const TfLiteInterpreter,
        input_index: i32,
    ) -> *mut TfLiteTensor;
    pub fn TfLiteInterpreterInvoke(interpreter: *mut TfLiteInterpreter) -> TfLiteStatus;
    pub fn TfLiteInterpreterGetOutputTensor(
        interpreter: *const TfLiteInterpreter,
        output_index: i32,
    ) -> *const TfLiteTensor;

    pub fn TfLiteTensorData(tensor: *const TfLiteTensor) -> *mut u8;
}

impl TfLiteStatus {
    pub fn to_result(self) -> Result<()> {
        match self.0 {
            0 => Ok(()),
            _ => Err(anyhow::anyhow!("TfLiteStatus {}", self.0)),
        }
    }
}
