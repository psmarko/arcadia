module program_counter (
    input logic clock,
    input logic reset,
    input logic enable,

    input oak::word_t reset_address,

    input oak::pc_mode_t mode,

    input logic branch_taken,
    input oak::word_t instruction_pc,
    input oak::word_t rs1,
    input oak::word_t imm,

    output oak::word_t pc,
    output logic redirect
);

    assign redirect =
        (mode == oak::PC_JREL) ||
        (mode == oak::PC_JABS) ||
        (mode == oak::PC_BRANCH && branch_taken);

    always_ff @(posedge clock) begin
        if (reset) begin
            pc <= reset_address;
        end else if (enable) begin
            unique case (mode)
                oak::PC_NEXT: pc <= pc + oak::INSTRUCTION_BYTES;
                oak::PC_JREL: pc <= instruction_pc + imm;
                oak::PC_JABS: pc <= (rs1 + imm) & ~oak::word_t'(1);
                oak::PC_BRANCH: pc <= branch_taken ? instruction_pc + imm : pc + oak::INSTRUCTION_BYTES;
            endcase
        end
    end

endmodule
