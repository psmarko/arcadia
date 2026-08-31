package oak;

    typedef logic [31:0] word_t;
    typedef logic [4:0] register_index_t;

    localparam word_t INSTRUCTION_BYTES = 32'd4;

    typedef enum logic [4:0] {
        ALU_ADD = 5'b00000,
        ALU_SUB = 5'b00001,
        ALU_AND = 5'b00010,
        ALU_OR = 5'b00011,
        ALU_XOR = 5'b00100,
        ALU_SLTU = 5'b00101,
        ALU_SLT = 5'b00110,
        ALU_SRL = 5'b00111,
        ALU_SLL = 5'b01000,
        ALU_SRA = 5'b01001,
        ALU_MUL = 5'b01010,
        ALU_MULHU = 5'b01011,
        ALU_MULH = 5'b01100,
        ALU_DIV = 5'b01101,
        ALU_REMU = 5'b01110,
        ALU_REM = 5'b01111,
        ALU_DIVU = 5'b10000,
        ALU_MULHSU = 5'b10001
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

    typedef enum logic [2:0] {
        DATA_SIZE_WORD,
        DATA_SIZE_BYTE,
        DATA_SIZE_HALF,
        DATA_SIZE_HALF_UNSIGNED,
        DATA_SIZE_BYTE_SIGNED,
        DATA_SIZE_BYTE_UNSIGNED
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
