module instruction_memory (
    input logic clock,
    input logic reset,
    input logic enable,
    input logic flush,

    input oak::word_t pc,

    // external mem bus
    // request
    output logic bus_request_valid,
    output oak::word_t bus_request_address,
    input logic bus_response_valid,
    input oak::word_t bus_response_data,
    // response
    output logic instruction_valid,
    output oak::word_t instruction_pc,
    output oak::word_t instruction
);

    assign bus_request_valid = enable;
    assign bus_request_address = pc;

    always_ff @(posedge clock) begin
        if (reset || flush) begin
            instruction_valid <= 1'b0;
            instruction_pc <= '0;
            instruction <= '0;
        end else if (enable) begin
            instruction_valid <= bus_response_valid;

            if (bus_response_valid) begin
                instruction_pc <= pc;
                instruction <= bus_response_data;
            end
        end
    end

endmodule
