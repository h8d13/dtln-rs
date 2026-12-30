// Replaces TFLite's default resolver, which links the kernels of every operator.
// These are the ones used by the models in model/.
#include <memory>

#include "tensorflow/lite/core/create_op_resolver.h"
#include "tensorflow/lite/kernels/builtin_op_kernels.h"
#include "tensorflow/lite/mutable_op_resolver.h"

namespace tflite {
namespace {

struct DtlnOpResolver : MutableOpResolver {
  DtlnOpResolver() {
    using namespace ops::builtin;
    AddBuiltin(BuiltinOperator_ADD, Register_ADD());
    AddBuiltin(BuiltinOperator_CONV_2D, Register_CONV_2D(), 1, 2);
    AddBuiltin(BuiltinOperator_FULLY_CONNECTED, Register_FULLY_CONNECTED(), 1, 3);
    AddBuiltin(BuiltinOperator_LOGISTIC, Register_LOGISTIC());
    AddBuiltin(BuiltinOperator_MEAN, Register_MEAN());
    AddBuiltin(BuiltinOperator_MUL, Register_MUL());
    AddBuiltin(BuiltinOperator_PACK, Register_PACK());
    AddBuiltin(BuiltinOperator_PAD, Register_PAD());
    AddBuiltin(BuiltinOperator_RESHAPE, Register_RESHAPE());
    AddBuiltin(BuiltinOperator_RSQRT, Register_RSQRT());
    AddBuiltin(BuiltinOperator_SPLIT, Register_SPLIT());
    AddBuiltin(BuiltinOperator_SQUARED_DIFFERENCE, Register_SQUARED_DIFFERENCE());
    AddBuiltin(BuiltinOperator_STRIDED_SLICE, Register_STRIDED_SLICE());
    AddBuiltin(BuiltinOperator_SUB, Register_SUB());
    AddBuiltin(BuiltinOperator_TANH, Register_TANH());
    AddBuiltin(BuiltinOperator_UNPACK, Register_UNPACK());
  }
};

}  // namespace

std::unique_ptr<MutableOpResolver> CreateOpResolver() {
  return std::make_unique<DtlnOpResolver>();
}

}  // namespace tflite
