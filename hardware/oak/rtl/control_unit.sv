module control_unit (
    input logic enable,

    input oak::word_t instruction,

    output oak::control_t control
);

    logic [6:0] opcode;
    logic [2:0] funct3;
    logic [6:0] funct7;

    assign opcode = instruction[6:0];
    assign funct3 = instruction[14:12];
    assign funct7 = instruction[31:25];

    always_comb begin
        control = '0;

        if (enable) case (opcode)
            7'b0110011: begin // register-register arithmetic
                case ({funct7, funct3})
                    {7'b0000000, 3'b000}: begin
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_ADD;
                    end
                    {7'b0100000, 3'b000}: begin
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_SUB;
                    end
                    {7'b0000001, 3'b000}: begin // MUL
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_MUL;
                    end
                    {7'b0000001, 3'b001}: begin // MULH
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_MULH;
                    end
                    {7'b0000001, 3'b010}: begin // MULHSU
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_MULHSU;
                    end
                    {7'b0000001, 3'b011}: begin // MULHU
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_MULHU;
                    end
                    {7'b0000001, 3'b100}: begin // DIV
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_DIV;
                    end
                    {7'b0000001, 3'b101}: begin // DIVU
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_DIVU;
                    end
                    {7'b0000001, 3'b110}: begin // REM
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_REM;
                    end
                    {7'b0000001, 3'b111}: begin // REMU
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_REMU;
                    end
                    {7'b0000000, 3'b001}: begin // SLL
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_SLL;
                    end
                    {7'b0000000, 3'b010}: begin
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_SLT;
                    end
                    {7'b0000000, 3'b011}: begin // SLTU
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_SLTU;
                    end
                    {7'b0000000, 3'b111}: begin
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_AND;
                    end
                    {7'b0000000, 3'b110}: begin
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_OR;
                    end
                    {7'b0000000, 3'b100}: begin
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_XOR;
                    end
                    {7'b0000000, 3'b101}: begin // SRL
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_SRL;
                    end
                    {7'b0100000, 3'b101}: begin // SRA
                        control.reg_write = 1'b1;
                        control.alu_op = oak::ALU_SRA;
                    end
                    default: control.illegal_instruction = 1'b1;
                endcase
            end
            7'b0010011: begin // immediate arithmetic
                case (funct3)
                    3'b000: begin // ADDI
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_I;
                    end
                    3'b001: begin // SLLI
                        case (funct7)
                            7'b0000000: begin
                                control.reg_write = 1'b1;
                                control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                                control.alu_op = oak::ALU_SLL;
                                control.immediate_format = oak::IMM_I;
                            end
                            default: control.illegal_instruction = 1'b1;
                        endcase
                    end
                    3'b010: begin // SLTI
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.alu_op = oak::ALU_SLT;
                        control.immediate_format = oak::IMM_I;
                    end
                    3'b011: begin // SLTIU
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.alu_op = oak::ALU_SLTU;
                        control.immediate_format = oak::IMM_I;
                    end
                    3'b100: begin // XORI
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.alu_op = oak::ALU_XOR;
                        control.immediate_format = oak::IMM_I;
                    end
                    3'b101: begin // SRLI/SRAI
                        case (funct7)
                            7'b0000000: begin
                                control.reg_write = 1'b1;
                                control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                                control.alu_op = oak::ALU_SRL;
                                control.immediate_format = oak::IMM_I;
                            end
                            7'b0100000: begin
                                control.reg_write = 1'b1;
                                control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                                control.alu_op = oak::ALU_SRA;
                                control.immediate_format = oak::IMM_I;
                            end
                            default: control.illegal_instruction = 1'b1;
                        endcase
                    end
                    3'b110: begin // ORI
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.alu_op = oak::ALU_OR;
                        control.immediate_format = oak::IMM_I;
                    end
                    3'b111: begin // ANDI
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.alu_op = oak::ALU_AND;
                        control.immediate_format = oak::IMM_I;
                    end
                    default: control.illegal_instruction = 1'b1;
                endcase
            end
            7'b0000011: begin // loads
                case (funct3)
                    3'b000: begin // LB
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.data_access = 1'b1;
                        control.data_operation = oak::DATA_READ;
                        control.data_size = oak::DATA_SIZE_BYTE_SIGNED;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_I;
                        control.writeback_source = oak::WRITEBACK_DATA;
                    end
                    3'b001: begin // LH
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.data_access = 1'b1;
                        control.data_operation = oak::DATA_READ;
                        control.data_size = oak::DATA_SIZE_HALF;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_I;
                        control.writeback_source = oak::WRITEBACK_DATA;
                    end
                    3'b010: begin // LW
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.data_access = 1'b1;
                        control.data_operation = oak::DATA_READ;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_I;
                        control.writeback_source = oak::WRITEBACK_DATA;
                    end
                    3'b100: begin // LBU
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.data_access = 1'b1;
                        control.data_operation = oak::DATA_READ;
                        control.data_size = oak::DATA_SIZE_BYTE_UNSIGNED;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_I;
                        control.writeback_source = oak::WRITEBACK_DATA;
                    end
                    3'b101: begin // LHU
                        control.reg_write = 1'b1;
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.data_access = 1'b1;
                        control.data_operation = oak::DATA_READ;
                        control.data_size = oak::DATA_SIZE_HALF_UNSIGNED;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_I;
                        control.writeback_source = oak::WRITEBACK_DATA;
                    end
                    default: control.illegal_instruction = 1'b1;
                endcase
            end
            7'b0100011: begin // stores
                case (funct3)
                    3'b000: begin // SB
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.data_access = 1'b1;
                        control.data_operation = oak::DATA_WRITE;
                        control.data_size = oak::DATA_SIZE_BYTE;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_S;
                    end
                    3'b001: begin // SH
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.data_access = 1'b1;
                        control.data_operation = oak::DATA_WRITE;
                        control.data_size = oak::DATA_SIZE_HALF;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_S;
                    end
                    3'b010: begin // SW
                        control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                        control.data_access = 1'b1;
                        control.data_operation = oak::DATA_WRITE;
                        control.alu_op = oak::ALU_ADD;
                        control.immediate_format = oak::IMM_S;
                    end
                    default: control.illegal_instruction = 1'b1;
                endcase
            end
            7'b1100011: begin // conditional branches
                case (funct3)
                    3'b000: begin // BEQ
                        control.pc_mode = oak::PC_BRANCH;
                        control.branch_condition = oak::BRANCH_EQ;
                        control.immediate_format = oak::IMM_B;
                    end
                    3'b001: begin // BNE
                        control.pc_mode = oak::PC_BRANCH;
                        control.branch_condition = oak::BRANCH_NE;
                        control.immediate_format = oak::IMM_B;
                    end
                    3'b100: begin // BLT
                        control.pc_mode = oak::PC_BRANCH;
                        control.branch_condition = oak::BRANCH_LT;
                        control.immediate_format = oak::IMM_B;
                    end
                    3'b101: begin // BGE
                        control.pc_mode = oak::PC_BRANCH;
                        control.branch_condition = oak::BRANCH_GE;
                        control.immediate_format = oak::IMM_B;
                    end
                    3'b110: begin // BLTU
                        control.pc_mode = oak::PC_BRANCH;
                        control.branch_condition = oak::BRANCH_LTU;
                        control.immediate_format = oak::IMM_B;
                    end
                    3'b111: begin // BGEU
                        control.pc_mode = oak::PC_BRANCH;
                        control.branch_condition = oak::BRANCH_GEU;
                        control.immediate_format = oak::IMM_B;
                    end
                    default: control.illegal_instruction = 1'b1;
                endcase
            end
            7'b1101111: begin // JAL
                control.reg_write = 1'b1;
                control.pc_mode = oak::PC_JREL;
                control.immediate_format = oak::IMM_J;
                control.writeback_source = oak::WRITEBACK_PC_NEXT;
            end
            7'b1100111: begin // JALR
                case (funct3)
                    3'b000: begin
                        control.reg_write = 1'b1;
                        control.pc_mode = oak::PC_JABS;
                        control.immediate_format = oak::IMM_I;
                        control.writeback_source = oak::WRITEBACK_PC_NEXT;
                    end
                    default: control.illegal_instruction = 1'b1;
                endcase
            end
            7'b0010111: begin // AUIPC
                control.reg_write = 1'b1;
                control.alu_op1_source = oak::ALU_OP1_PC;
                control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                control.alu_op = oak::ALU_ADD;
                control.immediate_format = oak::IMM_U;
            end
            7'b0110111: begin // LUI
                control.reg_write = 1'b1;
                control.alu_op1_source = oak::ALU_OP1_ZERO;
                control.alu_op2_source = oak::ALU_OP2_IMMEDIATE;
                control.alu_op = oak::ALU_ADD;
                control.immediate_format = oak::IMM_U;
            end
            default: control.illegal_instruction = 1'b1;
        endcase
    end

endmodule
