use {
    anchor_lang::{
        prelude::Pubkey, solana_program::instruction::Instruction, AccountDeserialize,
        InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    sol_r1cs::{evaluate_witness, Circuit, PrimeField},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const ROWS: usize = 2;
const COLS: usize = 5;

type F19 = PrimeField<19>;

fn flatten(matrix: [[u16; COLS]; ROWS]) -> Vec<u16> {
    matrix.into_iter().flat_map(|row| row.into_iter()).collect()
}

fn nested(matrix: [[u16; COLS]; ROWS]) -> Vec<Vec<u16>> {
    matrix.into_iter().map(|row| row.to_vec()).collect()
}

fn matrix_2x5(values: &[u16]) -> [[F19; COLS]; ROWS] {
    [
        [
            F19::new(values[0]),
            F19::new(values[1]),
            F19::new(values[2]),
            F19::new(values[3]),
            F19::new(values[4]),
        ],
        [
            F19::new(values[5]),
            F19::new(values[6]),
            F19::new(values[7]),
            F19::new(values[8]),
            F19::new(values[9]),
        ],
    ]
}

#[test]
fn test_r1cs() {
    let l = [[0, 1, 0, 0, 0], [0, 1, 0, 0, 0]];
    let r = [[0, 0, 1, 0, 0], [0, 0, 0, 1, 0]];
    let o = [[1, 0, 0, 1, 0], [0, 0, 1, 0, 2]];

    let l_flat = flatten(l);
    let r_flat = flatten(r);
    let o_flat = flatten(o);
    let l_nested = nested(l);
    let r_nested = nested(r);
    let o_nested = nested(o);

    let satisfying_witness = [
        F19::new(1),
        F19::new(1),
        F19::new(3),
        F19::new(2),
        F19::new(9),
    ];
    let unsatisfying_witness = [
        F19::new(1),
        F19::new(1),
        F19::new(3),
        F19::new(2),
        F19::new(8),
    ];

    let program_id = sol_r1cs::id();
    let payer = Keypair::new();
    let (circuit, _) =
        Pubkey::find_program_address(&[b"circuit", payer.pubkey().as_ref()], &program_id);

    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/sol_r1cs.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let instruction = Instruction::new_with_bytes(
        program_id,
        &sol_r1cs::instruction::Initialize {
            l: l_nested,
            r: r_nested,
            o: o_nested,
        }
        .data(),
        sol_r1cs::accounts::Initialize {
            authority: payer.pubkey(),
            circuit,
            system_program: anchor_lang::system_program::ID,
        }
        .to_account_metas(None),
    );

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer]).unwrap();

    svm.send_transaction(tx).unwrap();

    let account = svm.get_account(&circuit).unwrap();
    let mut data: &[u8] = &account.data;
    let stored_circuit = Circuit::try_deserialize(&mut data).unwrap();

    assert_eq!(stored_circuit.rows as usize, ROWS);
    assert_eq!(stored_circuit.cols as usize, COLS);
    assert_eq!(stored_circuit.l, l_flat);
    assert_eq!(stored_circuit.r, r_flat);
    assert_eq!(stored_circuit.o, o_flat);

    let stored_l = matrix_2x5(&stored_circuit.l);
    let stored_r = matrix_2x5(&stored_circuit.r);
    let stored_o = matrix_2x5(&stored_circuit.o);

    assert!(evaluate_witness(
        &stored_l,
        &stored_r,
        &stored_o,
        &satisfying_witness
    ));
    assert!(!evaluate_witness(
        &stored_l,
        &stored_r,
        &stored_o,
        &unsatisfying_witness
    ));
}
