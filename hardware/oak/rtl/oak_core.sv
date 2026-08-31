module oak_core (
    input logic clock,
    input logic reset,

    input oak::word_t reset_address,

    // instruction memory bus
    // request
    output logic imem_request_valid,
    output oak::word_t imem_request_address,
    // response
    input logic imem_response_valid,
    input oak::word_t imem_response_data,

    // data memory bus
    // request
    output logic dmem_request_valid,
    output logic dmem_request_read,
    output logic dmem_request_write,
    output logic dmem_request_byte,
    output logic dmem_request_half,
    output logic dmem_request_unsigned,
    output oak::word_t dmem_request_address,
    output oak::word_t dmem_request_write_data,
    // response
    input logic dmem_response_valid,
    input oak::word_t dmem_response_data,

    // sim probes
    output oak::word_t pc,
    output logic instruction_valid,
    output oak::word_t instruction_pc,
    output oak::word_t instruction,
    output logic faulted
);

    //
    assign faulted = !reset && control.illegal_instruction;
    logic instruction_ready;
    assign instruction_ready = !instruction_valid || !control.data_access || data_response.valid;
    logic instruction_enable;
    assign instruction_enable = !reset && !faulted && instruction_ready;
    oak::control_t control;

    // instruction driven
    oak::register_index_t rs1;
    assign rs1 = instruction[19:15];
    oak::word_t rs1_data;

    oak::register_index_t rs2;
    assign rs2 = instruction[24:20];
    oak::word_t rs2_data;

    oak::register_index_t rd;
    assign rd = instruction[11:7];
    oak::word_t rd_data;
    always_comb begin
        unique case (control.writeback_source)
            oak::WRITEBACK_PC_NEXT: rd_data = return_address;
            oak::WRITEBACK_DATA: rd_data = data_response.data;
            default: rd_data = alu_result;
        endcase
    end

    oak::word_t immediate;

    oak::word_t alu_operand1;
    oak::word_t alu_operand2;
    oak::word_t alu_result;

    logic pc_redirect;
    oak::word_t return_address;
    assign return_address = instruction_pc + oak::INSTRUCTION_BYTES;

    oak::data_request_t data_request;
    oak::data_response_t data_response;

    logic branch_taken;

    //
    program_counter pc_unit (
        .clock,
        .reset,
        .enable(instruction_enable),
        .reset_address,
        .mode(control.pc_mode),
        .branch_taken,
        .instruction_pc,
        .rs1(rs1_data),
        .imm(immediate),
        .pc,
        .redirect(pc_redirect)
    );

    instruction_memory imem (
        .clock,
        .reset,
        .enable(instruction_enable),
        .flush(pc_redirect),
        .pc,
        .bus_request_valid(imem_request_valid),
        .bus_request_address(imem_request_address),
        .bus_response_valid(imem_response_valid),
        .bus_response_data(imem_response_data),
        .instruction_valid,
        .instruction_pc,
        .instruction
    );

    // data memory
    always_comb begin
        data_request = '0;

        if (instruction_valid && control.data_access) begin
            data_request.valid = 1'b1;
            data_request.operation = control.data_operation;
            data_request.size = control.data_size;
            data_request.address = alu_result;
            data_request.write_data = rs2_data;
        end
    end

    data_memory dmem (
        .clock,
        .reset,
        .enable(!faulted),
        .request(data_request),
        .response(data_response),
        .bus_request_valid(dmem_request_valid),
        .bus_request_read(dmem_request_read),
        .bus_request_write(dmem_request_write),
        .bus_request_byte(dmem_request_byte),
        .bus_request_half(dmem_request_half),
        .bus_request_unsigned(dmem_request_unsigned),
        .bus_request_address(dmem_request_address),
        .bus_request_write_data(dmem_request_write_data),
        .bus_response_valid(dmem_response_valid),
        .bus_response_data(dmem_response_data)
    );

    register_file reg_file (
        .clock,
        .rs1,
        .rs1_data,
        .rs2,
        .rs2_data,
        .reg_write(instruction_enable && control.reg_write),
        .rd,
        .rd_data
    );

    control_unit control_unit (
        .enable(instruction_valid),
        .instruction,
        .control
    );

    branch_comparator branch_comparator (
        .operand1(rs1_data),
        .operand2(rs2_data),
        .condition(control.branch_condition),
        .taken(branch_taken)
    );


    immediate_generator immediate_generator (
        .instruction,
        .format(control.immediate_format),
        .immediate
    );

    // alu
    always_comb begin
        unique case (control.alu_op1_source)
            oak::ALU_OP1_PC: alu_operand1 = instruction_pc;
            oak::ALU_OP1_ZERO: alu_operand1 = '0;
            oak::ALU_OP1_REGISTER: alu_operand1 = rs1_data;
        endcase
    end

    always_comb begin
        unique case (control.alu_op2_source)
            oak::ALU_OP2_IMMEDIATE: alu_operand2 = immediate;
            oak::ALU_OP2_REGISTER: alu_operand2 = rs2_data;
        endcase
    end

    alu alu (
        .operand1(alu_operand1),
        .operand2(alu_operand2),
        .alu_op(control.alu_op),
        .result(alu_result)
    );

endmodule
