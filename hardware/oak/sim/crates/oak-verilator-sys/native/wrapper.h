#pragma once

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct OakModel OakModel;

OakModel* oak_model_new(void);
void oak_model_free(OakModel* model);

void oak_model_clock(OakModel* model, uint8_t value);
void oak_model_reset(OakModel* model, uint8_t value);
void oak_model_set_reset_address(OakModel* model, uint32_t address);
uint32_t oak_model_pc(const OakModel* model);
uint8_t oak_model_instruction_valid(const OakModel* model);
uint32_t oak_model_instruction_pc(const OakModel* model);
uint32_t oak_model_instruction(const OakModel* model);
uint8_t oak_model_faulted(const OakModel* model);
uint32_t oak_model_fault_pc(const OakModel* model);
uint32_t oak_model_fault_instruction(const OakModel* model);
uint8_t oak_model_instruction_request_valid(const OakModel* model);
uint32_t oak_model_instruction_request_address(const OakModel* model);
void oak_model_set_instruction_response(OakModel* model, uint8_t valid, uint32_t data);
uint8_t oak_model_data_request_valid(const OakModel* model);
uint8_t oak_model_data_request_read(const OakModel* model);
uint8_t oak_model_data_request_write(const OakModel* model);
uint8_t oak_model_data_request_byte(const OakModel* model);
uint32_t oak_model_data_request_address(const OakModel* model);
uint32_t oak_model_data_request_write_data(const OakModel* model);
void oak_model_set_data_response(OakModel* model, uint8_t valid, uint32_t data);

// VCD tracing
uint8_t oak_model_trace_open(OakModel* model, const char* path, int32_t depth);
void oak_model_trace_dump(OakModel* model);
void oak_model_time_inc(OakModel* model, uint64_t amount);
void oak_model_trace_close(OakModel* model);

#ifdef __cplusplus
}
#endif
