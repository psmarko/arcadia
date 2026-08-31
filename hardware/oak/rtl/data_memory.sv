module data_memory (
    input logic clock,
    input logic reset,
    input logic enable,

    input oak::data_request_t request,
    output oak::data_response_t response,

    // external mem bus
    // request
    output logic bus_request_valid,
    output logic bus_request_read,
    output logic bus_request_write,
    output logic bus_request_byte,
    output logic bus_request_half,
    output logic bus_request_unsigned,
    output oak::word_t bus_request_address,
    output oak::word_t bus_request_write_data,
    // response
    input logic bus_response_valid,
    input oak::word_t bus_response_data
);

    assign bus_request_valid = !reset && enable && request.valid && !response.valid;
    assign bus_request_read = bus_request_valid && request.operation == oak::DATA_READ;
    assign bus_request_write = bus_request_valid && request.operation == oak::DATA_WRITE;
    assign bus_request_byte = bus_request_valid && request.size inside {oak::DATA_SIZE_BYTE, oak::DATA_SIZE_BYTE_SIGNED, oak::DATA_SIZE_BYTE_UNSIGNED};
    assign bus_request_half = bus_request_valid && request.size inside {oak::DATA_SIZE_HALF, oak::DATA_SIZE_HALF_UNSIGNED};
    assign bus_request_unsigned = bus_request_valid && request.size inside {oak::DATA_SIZE_HALF_UNSIGNED, oak::DATA_SIZE_BYTE_UNSIGNED};
    assign bus_request_address = request.address;
    assign bus_request_write_data = request.write_data;

    always_ff @(posedge clock) begin
        if (reset || !enable) begin
            response <= '0;
        end else begin
            response.valid <= 1'b0;

            if (bus_response_valid && bus_request_valid) begin
                response.valid <= 1'b1;
                response.data <= bus_response_data;
            end
        end
    end

endmodule
