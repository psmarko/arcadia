module register_file (
    input logic clock,

    input oak::register_index_t rs1,
    output oak::word_t rs1_data,

    input oak::register_index_t rs2,
    output oak::word_t rs2_data,

    input logic reg_write,
    input oak::register_index_t rd,
    input oak::word_t rd_data
);

    oak::word_t registers [0:31] = '{default: 0};

    assign rs1_data = (rs1 == '0) ? '0 : registers[rs1];
    assign rs2_data = (rs2 == '0) ? '0 : registers[rs2];

    always_ff @(posedge clock) begin
        if (reg_write && rd != '0) registers[rd] <= rd_data;
    end

endmodule
