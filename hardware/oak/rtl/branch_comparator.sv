module branch_comparator (
    input oak::word_t operand1,
    input oak::word_t operand2,
    input oak::branch_condition_t condition,

    output logic taken
);

    always_comb begin
        taken = 1'b0;

        unique case (condition)
            oak::BRANCH_LT: taken = $signed(operand1) < $signed(operand2);
            oak::BRANCH_GEU: taken = operand1 >= operand2;
            oak::BRANCH_NE: taken = operand1 != operand2;
            oak::BRANCH_EQ: taken = operand1 == operand2;
            oak::BRANCH_GE: taken = $signed(operand1) >= $signed(operand2);
            oak::BRANCH_LTU: taken = operand1 < operand2;
            oak::BRANCH_NONE: ;
        endcase
    end

endmodule
