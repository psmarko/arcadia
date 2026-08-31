#include "wrapper.h"
#include "VOak.h"
#include "verilated.h"

#ifdef OAK_VCD_TRACE
#include "verilated_vcd_c.h"
#include <optional>
#endif

struct OakModel {
    VerilatedContext context;
    VOak model;
#ifdef OAK_VCD_TRACE
    std::optional<VerilatedVcdC> trace;
#endif

    OakModel() : context(), model(&context, "oak") {
        model.reset_address = 0;
    }

    ~OakModel() {
#ifdef OAK_VCD_TRACE
        if (trace) {
            trace->close();
        }
#endif
        model.final();
    }
};

OakModel* oak_model_new(void) {
    try {
        return new OakModel();
    } catch (...) {
        return nullptr;
    }
}

void oak_model_free(OakModel* model) {
    delete model;
}

void oak_model_clock(OakModel* model, uint8_t value) {
    if (model == nullptr) {
        return;
    }

    model->model.clock = value != 0;
    model->model.eval();
#ifdef OAK_VCD_TRACE
    if (model->trace) {
        model->trace->dump(model->context.time());
        model->context.timeInc(1);
    }
#endif
}

void oak_model_reset(OakModel* model, uint8_t value) {
    if (model != nullptr) {
        model->model.reset = value != 0;
    }
}

void oak_model_set_reset_address(OakModel* model, uint32_t address) {
    if (model != nullptr) {
        model->model.reset_address = address;
    }
}

uint32_t oak_model_pc(const OakModel* model) {
    return model != nullptr ? model->model.pc : 0;
}

uint8_t oak_model_instruction_valid(const OakModel* model) {
    return model != nullptr && model->model.instruction_valid != 0;
}

uint32_t oak_model_instruction_pc(const OakModel* model) {
    return model != nullptr ? model->model.instruction_pc : 0;
}

uint32_t oak_model_instruction(const OakModel* model) {
    return model != nullptr ? model->model.instruction : 0;
}

uint8_t oak_model_faulted(const OakModel* model) {
    return model != nullptr && model->model.faulted != 0;
}

uint32_t oak_model_fault_pc(const OakModel* model) {
    return model != nullptr ? model->model.instruction_pc : 0;
}

uint32_t oak_model_fault_instruction(const OakModel* model) {
    return model != nullptr ? model->model.instruction : 0;
}

uint8_t oak_model_instruction_request_valid(const OakModel* model) {
    return model != nullptr && model->model.imem_request_valid != 0;
}

uint32_t oak_model_instruction_request_address(const OakModel* model) {
    return model != nullptr ? model->model.imem_request_address : 0;
}

void oak_model_set_instruction_response(OakModel* model, uint8_t valid, uint32_t data) {
    if (model != nullptr) {
        model->model.imem_response_valid = valid != 0;
        model->model.imem_response_data = data;
    }
}

uint8_t oak_model_data_request_valid(const OakModel* model) {
    return model != nullptr && model->model.dmem_request_valid != 0;
}

uint8_t oak_model_data_request_read(const OakModel* model) {
    return model != nullptr && model->model.dmem_request_read != 0;
}

uint8_t oak_model_data_request_write(const OakModel* model) {
    return model != nullptr && model->model.dmem_request_write != 0;
}

uint8_t oak_model_data_request_byte(const OakModel* model) {
    return model != nullptr && model->model.dmem_request_byte != 0;
}

uint8_t oak_model_data_request_half(const OakModel* model) {
    return model != nullptr && model->model.dmem_request_half != 0;
}

uint8_t oak_model_data_request_unsigned(const OakModel* model) {
    return model != nullptr && model->model.dmem_request_unsigned != 0;
}

uint32_t oak_model_data_request_address(const OakModel* model) {
    return model != nullptr ? model->model.dmem_request_address : 0;
}

uint32_t oak_model_data_request_write_data(const OakModel* model) {
    return model != nullptr ? model->model.dmem_request_write_data : 0;
}

void oak_model_set_data_response(OakModel* model, uint8_t valid, uint32_t data) {
    if (model != nullptr) {
        model->model.dmem_response_valid = valid != 0;
        model->model.dmem_response_data = data;
    }
}

uint8_t oak_model_trace_open(OakModel* model, const char* path) {
#ifdef OAK_VCD_TRACE
    if (model == nullptr || path == nullptr || model->trace) {
        return 0;
    }

    model->context.traceEverOn(true);
    model->trace.emplace();
    model->model.trace(&*model->trace, 1);
    model->trace->open(path);

    if (!model->trace->isOpen()) {
        model->trace.reset();
        return 0;
    }

    return 1;
#else
    return 0;
#endif
}

void oak_model_trace_close(OakModel* model) {
#ifdef OAK_VCD_TRACE
    if (model != nullptr && model->trace) {
        model->trace->close();
        model->trace.reset();
    }
#endif
}
