#[repr(C)]
pub struct OakModel {
    _priv: (),
}

unsafe extern "C" {
    pub fn oak_model_new() -> *mut OakModel;
    pub fn oak_model_free(model: *mut OakModel);
    pub fn oak_model_clock(model: *mut OakModel, value: u8);
    pub fn oak_model_reset(model: *mut OakModel, value: u8);
    pub fn oak_model_set_reset_address(model: *mut OakModel, address: u32);
    pub fn oak_model_pc(model: *const OakModel) -> u32;
    pub fn oak_model_instruction_valid(model: *const OakModel) -> u8;
    pub fn oak_model_instruction_pc(model: *const OakModel) -> u32;
    pub fn oak_model_instruction(model: *const OakModel) -> u32;
    pub fn oak_model_faulted(model: *const OakModel) -> u8;
    pub fn oak_model_fault_pc(model: *const OakModel) -> u32;
    pub fn oak_model_fault_instruction(model: *const OakModel) -> u32;
    pub fn oak_model_instruction_request_valid(model: *const OakModel) -> u8;
    pub fn oak_model_instruction_request_address(model: *const OakModel) -> u32;
    pub fn oak_model_set_instruction_response(model: *mut OakModel, valid: u8, data: u32);
    pub fn oak_model_data_request_valid(model: *const OakModel) -> u8;
    pub fn oak_model_data_request_read(model: *const OakModel) -> u8;
    pub fn oak_model_data_request_write(model: *const OakModel) -> u8;
    pub fn oak_model_data_request_byte(model: *const OakModel) -> u8;
    pub fn oak_model_data_request_address(model: *const OakModel) -> u32;
    pub fn oak_model_data_request_write_data(model: *const OakModel) -> u32;
    pub fn oak_model_set_data_response(model: *mut OakModel, valid: u8, data: u32);
    pub fn oak_model_trace_open(
        model: *mut OakModel,
        path: *const std::ffi::c_char,
        depth: std::ffi::c_int,
    ) -> u8;
    pub fn oak_model_trace_dump(model: *mut OakModel);
    pub fn oak_model_time_inc(model: *mut OakModel, amount: u64);
    pub fn oak_model_trace_close(model: *mut OakModel);
}
