use anyhow::Result;
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    instruction::Instruction,
    message::Message,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use std::{str::FromStr, time::Duration, thread::sleep};


// TODO: Replace with your deployed program ID
const PROGRAM_ID: &str = "5G8wNnYsGBa7DEvqJnWPwNqtMWzxmFpprjhyWvzvFYAb";

fn main() -> Result<()> {
    // Connect to local validator
    let rpc_url = "http://127.0.0.1:8899".to_string();
    let client = RpcClient::new_with_commitment(rpc_url, CommitmentConfig::confirmed());

    // Generate a new keypair for the client
    let payer = Keypair::new();
    println!("Payer public key: {}", payer.pubkey());

    // Request airdrop
    let signature = client.request_airdrop(&payer.pubkey(), 1_000_000_000)?;
    client.confirm_transaction(&signature)?;
    // 以餘額為準再等到入帳
    for _ in 0..20 {
        let bal = client.get_balance(&payer.pubkey())?;
        if bal >= 1_000_000_000 {
            break;
        }
        sleep(Duration::from_millis(300));
    }
    println!("Airdrop confirmed: {}", signature);

    // Create a no-op instruction to the program
    let program_id = Pubkey::from_str(PROGRAM_ID)?;
    let instruction = Instruction::new_with_bincode(
        program_id,
        &(), // Empty instruction data
        vec![], // No accounts needed
    );

    // Create and send transaction
    let recent_blockhash = client.get_latest_blockhash()?;
    let message = Message::new(&[instruction], Some(&payer.pubkey()));
    let transaction = Transaction::new(&[&payer], message, recent_blockhash);

    let signature = client.send_and_confirm_transaction(&transaction)?;
    println!("Transaction sent: {}", signature);

    Ok(())
}
