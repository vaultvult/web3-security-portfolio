# Pump.fun - Integer Underflow in `buy_exact_sol_in` Causes Transaction Panic

## Severity: Low / Medium (Denial of Service)

## Summary
The `buy_exact_sol_in` instruction in the Pump.fun smart contract calculates the `net_sol` amount by applying a fee deduction using floor division. If an attacker or integration passes a very small `spendable_sol_in` amount (e.g., 1 lamport), the `net_sol` calculates to `0`. 

The contract then attempts to calculate the token output using the formula `(net_sol - 1)`. Because `net_sol` is an unsigned integer (`u64`), subtracting 1 from 0 results in an integer underflow, causing the Solana program to panic and the transaction to revert.

## Vulnerability Details
According to the official IDL documentation for `buy_exact_sol_in`:
> 1. net_sol = floor(spendable_sol_in * 10_000 / (10_000 + total_fee_bps))
> 4. tokens_out = floor((net_sol - 1) * virtual_token_reserves / (virtual_sol_reserves + net_sol - 1))

If `spendable_sol_in = 1` and `total_fee_bps > 0`, `net_sol` becomes `0`. The subsequent math `(0 - 1)` triggers a Rust panic (`attempt to subtract with overflow`), reverting the transaction.

## Impact
While this does not lead to a direct loss of funds, it creates a Denial of Service (DoS) vector. Any smart contract, routing bot, or user attempting to buy with a dust amount will cause the program to panic. In Solana, a panic consumes compute units and results in a failed transaction, which can be leveraged to grief integrations or cause unexpected failures in composable DeFi protocols.

## Proof of Concept (Rust)
The following Rust code replicates the exact math from the IDL to demonstrate the underflow:

```rust
fn main() {
    let spendable_sol_in: u64 = 1;
    let total_fee_bps: u64 = 100; // 1% fee
    
    // Step 1: Calculate net_sol (floor division)
    let net_sol = (spendable_sol_in * 10_000) / (10_000 + total_fee_bps);
    println!("Net SOL calculated: {}", net_sol); // Output: 0

    // Step 2: Attempt to calculate tokens_out
    // This will panic due to underflow!
    let net_sol_minus_one = net_sol - 1; 
    
    let virtual_token_reserves: u64 = 1_000_000_000;
    let virtual_sol_reserves: u64 = 30_000_000_000;
    let tokens_out = (net_sol_minus_one * virtual_token_reserves) / (virtual_sol_reserves + net_sol_minus_one);
    
    println!("Tokens out: {}", tokens_out);
}
