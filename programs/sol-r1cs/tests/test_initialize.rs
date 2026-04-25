use {
    anchor_lang::{
        prelude::Pubkey, solana_program::instruction::Instruction, InstructionData,
        ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

#[test]
fn test_initialize() {
    let program_id = sol_r1cs::id();
    let payer = Keypair::new();
    let l = vec![vec![1]];
    let r = vec![vec![1]];
    let o = vec![vec![1]];
    let (circuit, _) =
        Pubkey::find_program_address(&[b"circuit", payer.pubkey().as_ref()], &program_id);
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/sol_r1cs.so");
    svm.add_program(program_id, bytes).unwrap();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let instruction = Instruction::new_with_bytes(
        program_id,
        &sol_r1cs::instruction::Initialize { l, r, o }.data(),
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

    let res = svm.send_transaction(tx);
    assert!(res.is_ok(), "{res:?}");
}
