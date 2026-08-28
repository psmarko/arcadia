module alu (
    input oak::word_t operand1,
    input oak::word_t operand2,
    input oak::alu_op_t alu_op,

    output oak::word_t result
);

    always_comb begin
        result = 0;

        unique case (alu_op)
            oak::ALU_ADD: result = operand1 + operand2;
            oak::ALU_SUB: result = operand1 - operand2;
            oak::ALU_AND: result = operand1 & operand2;
            oak::ALU_OR: result = operand1 | operand2;
            oak::ALU_XOR: result = operand1 ^ operand2;
            oak::ALU_SLTU: result = oak::word_t'(operand1 < operand2);
            oak::ALU_SLT: result = oak::word_t'($signed(operand1) < $signed(operand2));
            oak::ALU_SRL: result = operand1 >> operand2[4:0];
            oak::ALU_SLL: result = operand1 << operand2[4:0];
        endcase
    end
endmodule
