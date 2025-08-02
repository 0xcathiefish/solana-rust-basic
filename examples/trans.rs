use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;


fn main() {

    let pubkey = Pubkey::from_str("9RWfXS5eeWYSxGR9YVmBucqk7ArsPKZ3wGCJD6tJMxnv").unwrap();
    println!("Bytes: {:?}", pubkey.to_bytes());

}

