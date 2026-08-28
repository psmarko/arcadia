package oak;

    typedef logic [31:0] word_t;
    typedef logic [4:0] register_index_t;

    localparam word_t INSTRUCTION_BYTES = 32'd4;

    typedef enum logic [3:0] {
        ALU_ADD = 4'b0000,
        ALU_SUB = 4'b0001,
        ALU_AND = 4'b0010,
        ALU_OR = 4'b0011,
        ALU_XOR = 4'b0100,
        ALU_SLTU = 4'b0101,
        ALU_SLT = 4'b0110,
        ALU_SRL = 4'b0111,
        ALU_SLL = 4'b1000
    } alu_op_t;

    typedef enum logic [1:0] {
        ALU_OP1_REGISTER,
        ALU_OP1_PC,
        ALU_OP1_ZERO
    } alu_op1_source_t;

    typedef enum logic {
        ALU_OP2_REGISTER,
        ALU_OP2_IMMEDIATE
    } alu_op2_source_t;

    typedef enum logic [2:0] {
        IMM_NONE = 3'b000,
        IMM_I = 3'b001,
        IMM_J = 3'b010,
        IMM_S = 3'b011,
        IMM_U = 3'b100,
        IMM_B = 3'b101
    } immediate_format_t;

    typedef enum logic [2:0] {
        BRANCH_NONE,
        BRANCH_LT,
        BRANCH_GEU,
        BRANCH_NE,
        BRANCH_EQ,
        BRANCH_GE,
        BRANCH_LTU
    } branch_condition_t;

    typedef enum logic [1:0] {
        PC_NEXT, // PC+4
        PC_JREL, // PC+imm
        PC_JABS, // rs1+imm
        PC_BRANCH // conditional
    } pc_mode_t;

    typedef enum logic [1:0] {
        WRITEBACK_ALU,
        WRITEBACK_PC_NEXT,
        WRITEBACK_DATA
    } writeback_source_t;

    typedef enum logic {
        DATA_READ,
        DATA_WRITE
    } data_operation_t;

    typedef enum logic {
        DATA_SIZE_WORD,
        DATA_SIZE_BYTE
    } data_size_t;

    typedef struct packed {
        logic valid;
        data_operation_t operation;
        data_size_t size;
        word_t address;
        word_t write_data;
    } data_request_t;

    typedef struct packed {
        logic valid;
        word_t data;
    } data_response_t;

    typedef struct packed {
        logic illegal_instruction;
        logic reg_write;
        logic data_access;

        alu_op1_source_t alu_op1_source;
        alu_op2_source_t alu_op2_source;
        data_operation_t data_operation;
        data_size_t data_size;
        branch_condition_t branch_condition;
        pc_mode_t pc_mode;
        alu_op_t alu_op;
        immediate_format_t immediate_format;
        writeback_source_t writeback_source;
    } control_t;

endpackage
