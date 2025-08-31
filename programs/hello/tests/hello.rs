use mollusk_svm::Mollusk;
use solana_program::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
};
use solana_sdk::account::Account;

#[test]
fn test_hello_world_mollusk() {
    // Program to test
    let program_id = Pubkey::new_unique();

    // Mollusk test environment for this program
    let mollusk = Mollusk::new(&program_id, "../../target/deploy/hello");

    // Test account (not used by the simple Hello World program, but provided for compatibility)
    let account_key = Pubkey::new_unique();
    let account = (account_key, Account::default());

    // Build a no-op instruction (data is empty, accounts include the test account)
    let instruction = Instruction::new_with_bytes(
        program_id,
        &[], // No instruction data
        vec![AccountMeta::new(account_key, false)],
    );

    // Process the instruction via Mollusk
    let result = mollusk.process_instruction(&instruction, &[account]);

    // Expect success - check the program_result field
    assert!(result.program_result.is_ok());
}
