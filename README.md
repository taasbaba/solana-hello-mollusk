# Solana Hello World Program

A pure Rust Solana on-chain "Hello World" program that logs a message and returns `Ok(())`, plus a minimal Rust client to invoke it.

## Prerequisites

1. **Install Solana CLI** (if not already installed):
   ```bash
   sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
   ```

2. **Verify Solana installation**:
   ```bash
   solana --version
   ```

3. **Install Rust** (if not already installed):
   ```bash
   curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

## Setup

1. **Generate a new keypair** (if you don't have one):
   ```bash
   solana-keygen new
   ```

2. **Set to local validator**:
   ```bash
   solana config set --url localhost
   ```

3. **Start local validator** (in a separate terminal):
   ```bash
   solana-test-validator
   ```

4. **Request airdrop** (for local testing):
   ```bash
   solana airdrop 2
   ```

## Build and Deploy

1. **Build the SBF program**:
   ```bash
   cargo build-sbf --manifest-path programs/hello/Cargo.toml
   ```

2. **Deploy the program**:
   ```bash
   solana program deploy target/deploy/hello.so
   ```
   
   **Important**: Copy the program ID from the deployment output. You'll need to replace the placeholder in `client/src/main.rs`.

3. **Update the client** with your deployed program ID:
   - Open `client/src/main.rs`
   - Replace the `PROGRAM_ID` constant with your actual program ID

## Run the Client

1. **Build the client**:
   ```bash
   cargo build --manifest-path client/Cargo.toml
   ```

2. **Run the client**:
   ```bash
   cargo run --manifest-path client/Cargo.toml
   ```

## Testing with Mollusk

This project includes integration tests using the [Mollusk](https://github.com/anza-xyz/mollusk) Solana testing framework, which provides a lightweight and efficient environment for testing Solana programs.

### Run Integration Tests

1. **Build the program first** (required for tests):
   ```bash
   cargo build-sbf --manifest-path programs/hello/Cargo.toml
   ```

2. **Run the Mollusk integration tests**:
   ```bash
   cargo test-sbf --manifest-path programs/hello/Cargo.toml
   ```

### What the Tests Do

The integration test in `programs/hello/tests/hello.rs`:
- Spins up a local Mollusk test environment
- Deploys the HelloWorld program
- Sends a no-op instruction that triggers the `msg!("Hello, Solana!")` log
- Asserts the transaction succeeds

### Expected Test Output

When tests run successfully, you should see:
```
Program log: Hello, Solana!
Program <program-id> success
test test_hello_world_mollusk ... ok
```

### Test Features

- **Lightweight**: Mollusk provides fast, efficient testing without full validator overhead
- **Realistic**: Tests run against actual Solana program bytecode
- **Comprehensive**: Validates program execution, logging, and compute unit consumption
- **CI/CD Ready**: Perfect for automated testing in development workflows

## Project Structure

```
.
├── Cargo.toml              # Workspace configuration
├── programs/
│   └── hello/
│       ├── Cargo.toml      # Program dependencies
│       ├── src/
│       │   └── lib.rs      # Program entrypoint
│       └── tests/
│           └── hello.rs    # Mollusk integration tests
└── client/
    ├── Cargo.toml          # Client dependencies
    └── src/
        └── main.rs         # Client implementation
```

## Devnet vs Local Validator

- **Local validator**: Use `solana config set --url localhost` and `solana-test-validator`
- **Devnet**: Use `solana config set --url devnet` and `solana airdrop 2 --url devnet`

## Troubleshooting

1. **Program not found**: Ensure you've deployed the program and updated the `PROGRAM_ID` in the client
2. **Insufficient funds**: Request more SOL with `solana airdrop 2`
3. **Build errors**: Ensure you have the latest Solana toolchain installed
4. **Test failures**: Make sure to build the program with `cargo build-sbf` before running tests
5. **Mollusk test errors**: Verify the program binary exists at `target/deploy/hello.so`

## Expected Output

When you run the client successfully, you should see:
```
Payer public key: <your-public-key>
Airdrop confirmed: <signature>
Transaction sent: <signature>
```

The program will log "Hello, Solana!" to the blockchain when invoked.
