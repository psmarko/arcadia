module immediate_generator (
    input oak::immediate_format_t format,
    input oak::word_t instruction,

    output oak::word_t immediate
);

    always_comb begin
        immediate = '0;

        unique case (format)
            oak::IMM_I: immediate = {{20{instruction[31]}}, instruction[31:20]};
            oak::IMM_S: immediate = {{20{instruction[31]}}, instruction[31:25], instruction[11:7]};
            oak::IMM_J: immediate = {{12{instruction[31]}}, instruction[19:12], instruction[20], instruction[30:21], 1'b0};
            oak::IMM_U: immediate = {instruction[31:12], 12'b0};
            oak::IMM_B: immediate = {{20{instruction[31]}}, instruction[7], instruction[30:25], instruction[11:8], 1'b0};
            oak::IMM_NONE:;
        endcase
    end

endmodule
