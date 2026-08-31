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
            oak::ALU_SRA: result = oak::word_t'($signed(operand1) >>> operand2[4:0]);
            oak::ALU_MUL: result = oak::word_t'(operand1 * operand2);
            oak::ALU_MULHU: result = oak::word_t'(({32'b0, operand1} * {32'b0, operand2}) >> 32);
            oak::ALU_MULH: result = oak::word_t'(($signed({{32{operand1[31]}}, operand1}) * $signed({{32{operand2[31]}}, operand2})) >>> 32);
            oak::ALU_MULHSU: result = oak::word_t'(($signed({{32{operand1[31]}}, operand1}) * $signed({32'b0, operand2})) >>> 32);
            oak::ALU_DIV:
                if (operand2 == 0)
                    result = '1;
                else if (operand1 == 32'h8000_0000 && operand2 == 32'hffff_ffff)
                    result = operand1;
                else
                    result = oak::word_t'($signed(operand1) / $signed(operand2));
            oak::ALU_DIVU:
                if (operand2 == 0)
                    result = '1;
                else
                    result = operand1 / operand2;
            oak::ALU_REMU:
                if (operand2 == 0)
                    result = operand1;
                else
                    result = operand1 % operand2;
            oak::ALU_REM:
                if (operand2 == 0)
                    result = operand1;
                else if (operand1 == 32'h8000_0000 && operand2 == 32'hffff_ffff)
                    result = 0;
                else
                    result = oak::word_t'($signed(operand1) % $signed(operand2));
        endcase
    end
endmodule
