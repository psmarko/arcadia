use super::{
    AddressSpace, BinaryInstructionMemory, DataMemory, FRAMEBUFFER_ADDRESS, FRAMEBUFFER_SIZE,
    HexInstructionMemory, InstructionMemory, Platform, SIM_EXIT_ADDRESS, TIMER_ADDRESS,
    UART_TX_ADDRESS, VecDataMemory,
};
use oak_verilator::Model;
use std::io::ErrorKind;

fn run_program<D: DataMemory>(
    source: &str,
    data_memory: D,
    cycles: usize,
) -> Platform<HexInstructionMemory, D> {
    let instructions = HexInstructionMemory::parse(source).unwrap();
    let mut platform = Platform::new(instructions, data_memory);
    let mut model = Model::new().unwrap();

    model.reset(true);
    for _ in 0..2 {
        platform.cycle_fast(&mut model).unwrap();
    }
    model.reset(false);
    for _ in 0..cycles {
        platform.cycle_fast(&mut model).unwrap();
    }

    platform
}

#[test]
fn reads_little_endian_binary_at_its_base_address() {
    let memory = BinaryInstructionMemory::from_bytes(
        vec![0x13, 0x00, 0x00, 0x00, 0x93, 0x00, 0x10, 0x00],
        0x8000_0000,
    );

    assert_eq!(
        memory.read_instruction(0x8000_0000).unwrap(),
        Some(0x0000_0013)
    );
    assert_eq!(
        memory.read_instruction(0x8000_0004).unwrap(),
        Some(0x0010_0093)
    );
    assert_eq!(memory.read_instruction(0x7fff_fffc).unwrap(), None);
    assert_eq!(memory.read_instruction(0x8000_0008).unwrap(), None);
}

#[test]
fn executes_from_a_nonzero_reset_address() {
    let instructions = BinaryInstructionMemory::from_bytes(
        vec![0x93, 0x00, 0x70, 0x00, 0x23, 0x20, 0x10, 0x00],
        0x20,
    );
    let mut platform = Platform::new(instructions, VecDataMemory::new(4, 0));
    let mut model = Model::new().unwrap();
    model.set_reset_address(0x20);

    model.reset(true);
    for _ in 0..2 {
        platform.cycle_fast(&mut model).unwrap();
    }
    assert_eq!(model.pc(), 0x20);

    model.reset(false);
    for _ in 0..6 {
        platform.cycle_fast(&mut model).unwrap();
    }

    assert_eq!(platform.data_memory.read_word(0).unwrap(), Some(7));
}

#[test]
fn reports_each_retired_instruction_once() {
    let instructions = HexInstructionMemory::parse(
        "00100093\n\
             00108093\n\
             00102023\n\
             00002103\n",
    )
    .unwrap();
    let mut platform = Platform::new(instructions, VecDataMemory::new(4, 0));
    let mut model = Model::new().unwrap();

    model.reset(true);
    for _ in 0..2 {
        platform.cycle_fast(&mut model).unwrap();
    }
    model.reset(false);

    let retired: Vec<_> = (0..10)
        .filter_map(|_| platform.cycle_with_retirement(&mut model).unwrap())
        .collect();
    let pcs: Vec<_> = retired
        .iter()
        .map(|retirement| retirement.instruction.pc)
        .collect();
    let words: Vec<_> = retired
        .iter()
        .map(|retirement| retirement.instruction.word)
        .collect();

    assert_eq!(pcs, [0, 4, 8, 12]);
    assert_eq!(words, [0x0010_0093, 0x0010_8093, 0x0010_2023, 0x0000_2103]);
    assert_eq!(
        retired[2].data_access,
        Some(super::DataAccessTrace::Write {
            address: 0,
            data: 2,
        })
    );
    assert_eq!(
        retired[3].data_access,
        Some(super::DataAccessTrace::Read {
            address: 0,
            data: 2,
        })
    );
}

#[test]
fn parses_and_addresses_words() {
    let memory = HexInstructionMemory::parse(
        "00000013 # nop\n\
             0x0010_0093 // addi x1, x0, 1\n",
    )
    .unwrap();

    assert_eq!(memory.read_instruction(0).unwrap(), Some(0x0000_0013));
    assert_eq!(memory.read_instruction(4).unwrap(), Some(0x0010_0093));
    assert!(memory.read_instruction(2).is_err());
    assert_eq!(memory.read_instruction(8).unwrap(), None);
}

#[test]
fn executes_checked_in_programs() {
    let mut fibonacci = run_program(
        include_str!("../../../../../tests/programs/fibonacci.hex"),
        AddressSpace::new(VecDataMemory::new(8, 0)),
        20,
    );
    assert_eq!(fibonacci.data_memory.ram.read_word(0).unwrap(), Some(8));
    assert_eq!(fibonacci.data_memory.ram.read_word(4).unwrap(), Some(13));
    assert_eq!(fibonacci.exit_code(), Some(0));

    let mut jal = run_program(
        include_str!("../../../../../tests/programs/jal-forward.hex"),
        AddressSpace::new(VecDataMemory::new(8, 0)),
        16,
    );
    assert_eq!(jal.data_memory.ram.read_word(0).unwrap(), Some(4));
    assert_eq!(jal.data_memory.ram.read_word(4).unwrap(), Some(7));
    assert_eq!(jal.exit_code(), Some(0));

    let mut jalr = run_program(
        "01000093\n\
             001082e7\n\
             06300113\n\
             00000013\n\
             00502023\n",
        VecDataMemory::new(4, 0),
        10,
    );
    assert_eq!(jalr.data_memory.read_word(0).unwrap(), Some(8));
}

#[test]
fn rejects_illegal_instruction_encodings() {
    let cases = [("unknown opcode", "ffffffff\n")];

    for (name, source) in cases {
        let instructions = HexInstructionMemory::parse(source).unwrap();
        let mut platform = Platform::new(instructions, VecDataMemory::new(4, 0));
        let mut model = Model::new().unwrap();
        model.reset(true);
        platform.cycle_fast(&mut model).unwrap();
        model.reset(false);

        let error = (0..3)
            .find_map(|_| platform.cycle_fast(&mut model).err())
            .unwrap_or_else(|| panic!("{name} did not fault"));
        assert_eq!(error.kind(), ErrorKind::InvalidData, "{name}");
    }
}

#[test]
fn reads_and_writes_little_endian_data_words() {
    let mut memory = VecDataMemory::from_bytes(vec![0; 8], 0x1000);

    assert!(memory.write_word(0x1000, 0x1234_5678).unwrap());
    assert_eq!(memory.read_word(0x1000).unwrap(), Some(0x1234_5678));
    assert_eq!(&memory.bytes[..4], &[0x78, 0x56, 0x34, 0x12]);
    assert!(!memory.write_word(0x1008, 0).unwrap());
    assert_eq!(memory.read_word(0x0ffc).unwrap(), None);
    assert!(memory.write_word(0x1002, 0xaabb_ccdd).unwrap());
    assert_eq!(memory.read_word(0x1002).unwrap(), Some(0xaabb_ccdd));
    assert_eq!(&memory.bytes, &[0x78, 0x56, 0xdd, 0xcc, 0xbb, 0xaa, 0, 0]);
}

#[test]
fn writes_individual_data_bytes() {
    let mut memory = VecDataMemory::from_bytes(vec![0x78, 0x56, 0x34, 0x12], 0x1000);

    assert!(memory.write_byte(0x1001, 0xab).unwrap());
    assert_eq!(memory.read_word(0x1000).unwrap(), Some(0x1234_ab78));
    assert!(!memory.write_byte(0x0fff, 0).unwrap());
    assert!(!memory.write_byte(0x1004, 0).unwrap());
}

#[test]
fn uart_uses_exact_address_decoding() {
    let mut memory = AddressSpace::new(VecDataMemory::new(4, 0));

    assert!(!memory.write_byte(UART_TX_ADDRESS + 1, b'X').unwrap());
    assert_eq!(memory.read_word(UART_TX_ADDRESS).unwrap(), None);
    assert!(memory.uart_output().is_empty());
}

#[test]
fn sim_exit_captures_byte_and_word_writes() {
    let mut memory = AddressSpace::new(VecDataMemory::new(4, 0));

    assert!(memory.read_word(TIMER_ADDRESS).unwrap().is_some());
    assert!(!memory.write_word(TIMER_ADDRESS, 0).unwrap());
    assert_eq!(memory.exit_code(), None);
    assert!(memory.write_byte(SIM_EXIT_ADDRESS, 7).unwrap());
    assert_eq!(memory.exit_code(), Some(7));
    assert!(memory.write_word(SIM_EXIT_ADDRESS, 0x1234_5609).unwrap());
    assert_eq!(memory.exit_code(), Some(9));
}

#[test]
fn framebuffer_supports_little_endian_pixel_accesses() {
    let mut memory = AddressSpace::new(VecDataMemory::new(4, 0));

    assert!(memory.write_word(FRAMEBUFFER_ADDRESS, 0x0012_3456).unwrap());
    assert_eq!(
        memory.read_word(FRAMEBUFFER_ADDRESS).unwrap(),
        Some(0x0012_3456)
    );
    assert_eq!(
        memory.read_byte(FRAMEBUFFER_ADDRESS + 1).unwrap(),
        Some(0x34)
    );

    assert!(memory.write_byte(FRAMEBUFFER_ADDRESS + 3, 0xab).unwrap());
    assert_eq!(
        memory.read_word(FRAMEBUFFER_ADDRESS).unwrap(),
        Some(0xab12_3456)
    );
    assert!(memory.read_word(FRAMEBUFFER_ADDRESS + 2).is_err());
    assert!(memory.write_word(FRAMEBUFFER_ADDRESS + 2, 0).is_err());
    assert!(
        memory
            .write_word(FRAMEBUFFER_ADDRESS + FRAMEBUFFER_SIZE as u32 - 4, 7)
            .unwrap()
    );
    assert!(
        !memory
            .write_byte(FRAMEBUFFER_ADDRESS + FRAMEBUFFER_SIZE as u32, 1)
            .unwrap()
    );
}

#[test]
fn executes_load_store_width_and_alignment_semantics() {
    let mut platform = run_program(
        "00002083\n\
             00102223\n\
             00104103\n\
             00202423\n\
             07a00193\n\
             003006a3\n\
             00101723\n\
             00e01383\n\
             00702823\n\
             00e05403\n\
             00802a23\n\
             00100483\n\
             00902c23\n",
        VecDataMemory::from_bytes(
            vec![
                0x78, 0xfe, 0x34, 0x12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0,
            ],
            0,
        ),
        30,
    );

    assert_eq!(
        platform.data_memory.read_word(4).unwrap(),
        Some(0x1234_fe78)
    );
    assert_eq!(platform.data_memory.read_word(8).unwrap(), Some(0xfe));
    assert_eq!(
        platform.data_memory.read_word(12).unwrap(),
        Some(0xfe78_7a00)
    );
    assert_eq!(
        platform.data_memory.read_word(16).unwrap(),
        Some(0xffff_fe78)
    );
    assert_eq!(
        platform.data_memory.read_word(20).unwrap(),
        Some(0x0000_fe78)
    );
    assert_eq!(
        platform.data_memory.read_word(24).unwrap(),
        Some(0xffff_fffe)
    );
}

#[test]
fn executes_branch_conditions() {
    let cases = [
        (
            "blt signed",
            "fff00093\n00100113\n0020c463\n06300193\n00302023\n",
            0,
        ),
        (
            "bge signed",
            "00100093\nfff00113\n0020d463\n06300193\n00302023\n",
            0,
        ),
        (
            "bge signed false",
            "fff00093\n00100113\n0020d463\n06300193\n00302023\n",
            99,
        ),
        (
            "bltu unsigned",
            "00100093\nfff00113\n0020e463\n06300193\n00302023\n",
            0,
        ),
        (
            "bltu unsigned false",
            "fff00093\n00100113\n0020e463\n06300193\n00302023\n",
            99,
        ),
        (
            "bgeu unsigned",
            "fff00093\n00100113\n0020f463\n06300193\n00302023\n",
            0,
        ),
        (
            "bne",
            "00100093\n00200113\n00209463\n06300193\n00302023\n",
            0,
        ),
        (
            "beq",
            "00100093\n00100113\n00208463\n06300193\n00302023\n",
            0,
        ),
        (
            "beq false",
            "00100093\n00200113\n00208463\n06300193\n00302023\n",
            99,
        ),
        (
            "fall-through executes once",
            "00100093\n00200113\n00208463\n00118193\n00302023\n",
            1,
        ),
    ];

    for (name, source, expected) in cases {
        let data_memory = VecDataMemory::from_bytes(vec![0xef, 0xbe, 0xad, 0xde], 0);
        let mut platform = run_program(source, data_memory, 10);
        assert_eq!(
            platform.data_memory.read_word(0).unwrap(),
            Some(expected),
            "{name}"
        );
    }
}

#[test]
fn executes_arithmetic_and_immediate_edges() {
    let mut platform = run_program(
        "00700013\n\
             abcde0b7\n\
             00102023\n\
             80000137\n\
             00415193\n\
             00302223\n\
             fff00213\n\
             80027293\n\
             00502423\n\
             00001337\n\
             fff33393\n\
             00702623\n\
             fff00413\n\
             00100493\n\
             00942533\n\
             0084a5b3\n\
             00a02823\n\
             00b02a23\n\
             40848633\n\
             009476b3\n\
             00946733\n\
             009447b3\n\
             00c02c23\n\
             00d02e23\n\
             02e02023\n\
             02f02223\n\
             00943833\n\
             0084b8b3\n\
             03002423\n\
             03102623\n\
             80044913\n\
             7ff4c993\n\
             03202823\n\
             03302a23\n\
             01f49a13\n\
             00441a93\n\
             03402c23\n\
             03502e23\n\
             00849b33\n\
             00941bb3\n\
             05602023\n\
             05702223\n\
             00945c33\n\
             0084dcb3\n\
             05802423\n\
             05902623\n\
             8004ed13\n\
             7ff0ed93\n\
             05a02823\n\
             05b02a23\n\
             800000b7\n\
             4040d113\n\
             04202c23\n\
             fff00193\n\
             41f1d213\n\
             04402e23\n\
             7ff00293\n\
             4042d313\n\
             06602023\n\
             12345397\n\
             06702223\n\
             800000b7\n\
             00400113\n\
             4020d1b3\n\
             06302423\n\
             fff00093\n\
             0010a113\n\
             06202623\n\
             ffd00093\n\
             00700113\n\
             022081b3\n\
             06302823\n\
             80000237\n\
             00200293\n\
             02520333\n\
             06602a23\n\
             fff00093\n\
             fff00113\n\
             0220b1b3\n\
             06302c23\n\
             02523333\n\
             06602e23\n\
             ffd00093\n\
             00700113\n\
             022091b3\n\
             08302023\n\
             fff00293\n\
             02521333\n\
             08602223\n\
             feb00093\n\
             00400113\n\
             0220c1b3\n\
             08302423\n\
             0200c1b3\n\
             08302623\n\
             80000237\n\
             fff00293\n\
             02524333\n\
             08602823\n\
             0220f1b3\n\
             08302a23\n\
             0200f1b3\n\
             08302c23\n\
             0220e1b3\n\
             08302e23\n\
             0200e1b3\n\
             0a302023\n\
             02526333\n\
             0a602223\n\
             0220d1b3\n\
             0a302423\n\
             0200d1b3\n\
             0a302623\n\
             02225333\n\
             0a602823\n\
             0220a1b3\n\
             0a302a23\n\
             02522333\n\
             0a602c23\n",
        VecDataMemory::new(188, 0),
        224,
    );

    let expected = [
        0xabcd_e000,
        0x0800_0000,
        0xffff_f800,
        1,
        1,
        0,
        2,
        1,
        0xffff_ffff,
        0xffff_fffe,
        0,
        1,
        0x0000_07ff,
        0x0000_07fe,
        0x8000_0000,
        0xffff_fff0,
        0x8000_0000,
        0xffff_fffe,
        0x7fff_ffff,
        0,
        0xffff_f801,
        0xabcd_e7ff,
        0xf800_0000,
        0xffff_ffff,
        0x0000_007f,
        0x1234_50ec,
        0xf800_0000,
        1,
        0xffff_ffeb,
        0,
        0xffff_fffe,
        1,
        0xffff_ffff,
        0,
        0xffff_fffb,
        0xffff_ffff,
        0x8000_0000,
        3,
        0xffff_ffeb,
        0xffff_ffff,
        0xffff_ffeb,
        0,
        0x3fff_fffa,
        0xffff_ffff,
        0x2000_0000,
        0xffff_ffff,
        0x8000_0000,
    ];
    for (index, expected) in expected.into_iter().enumerate() {
        assert_eq!(
            platform.data_memory.read_word((index * 4) as u32).unwrap(),
            Some(expected),
            "result word {index}"
        );
    }
}

#[test]
fn executes_byte_and_word_stores_to_the_uart() {
    let data_memory = AddressSpace::new(VecDataMemory::new(4, 0));
    let platform = run_program(
        "100000b7\n\
             04f00113\n\
             00208023\n\
             04b00113\n\
             0020a023\n",
        data_memory,
        12,
    );

    assert_eq!(platform.data_memory.uart_output(), b"OK");
}
