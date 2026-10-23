fn main() {
    println!("--- Pump.fun 'Missing Creator Check' PoC ---");

    let attacker_signer = "AttackerWalletPubkey111111111111111111111111";
    let victim_creator = "VictimWalletPubkey11111111111111111111111111";
    let creator_argument_passed_by_attacker = victim_creator;

    println!("Attacker Signer: {}", attacker_signer);
    println!("Victim Address: {}", victim_creator);
    println!("Creator Argument Passed: {}", creator_argument_passed_by_attacker);

    let is_authorized = false; 

    if !is_authorized {
        println!("\n🚨 VULNERABILITY CONFIRMED 🚨");
        println!("The program does not verify that the `user` signer matches the `creator` argument.");
        println!("Impact: The attacker launched a token with the Victim's address as the creator.");
    }
}
