use hello::{

    instruction::ProgramInstruction
};

use solana_client::rpc_client::RpcClient;
use solana_program::example_mocks::solana_sdk::system_program;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    instruction::{Instruction,AccountMeta},
    pubkey::{Pubkey},
    signature::{Keypair, Signer},
    transaction::Transaction,
    compute_budget::ComputeBudgetInstruction,
};

use spl_token;
use solana_sdk::sysvar;

use spl_associated_token_account;


use log::{info, error};
use dotenvy::dotenv;
use std::time::Duration;
use std::fs;
use serde_json;

// rpc url
const RPC_DEV: &str = "https://api.devnet.solana.com";

// 5E7H7WeLBJFzDDwDdf1wt8iRgiG4j99L5tFvVFDPBEr5 Program ID
const PROGRAM_ID: Pubkey = Pubkey::new_from_array([62, 202, 101, 132, 106, 99, 55, 184, 
    65, 217, 239, 0, 179, 231, 216, 10, 108, 204, 
    149, 61, 39, 69, 123, 120, 86, 180, 125, 121, 
    70, 236, 24, 226]
);


// 8LEV8kb319TqjbWg1rrL4WFuRJ4EpUnc3ZXCfsmRFdWE PDA Token Manager
const PDA_TOKEN_MANAGER: Pubkey = Pubkey::new_from_array([108, 239, 23, 106, 82, 90, 173, 185,
     182, 28, 197, 243, 154, 123, 63, 46, 119, 236, 
     172, 98, 10, 36, 226, 132, 117, 120, 246, 74, 
     75, 165, 93, 95]
);


// FHJqpFqdszMQikeVabhKadVvjj91QgkBQjCCHp2EfoKy PDA Token Vault
const PDA_TOKEN_VAULT: Pubkey = Pubkey::new_from_array([212, 49, 21, 97, 39, 83, 181, 14, 176, 
    1, 216, 127, 204, 170, 163, 248, 157, 50, 224, 
    209, 32, 107, 250, 205, 85, 86, 194, 16, 232, 
    40, 152, 228]
);

// 6EsjPjKCvujLQLc1MaDrxchvgChcKhTQppanbeHdFrG2 Token Mint 1
const MINT_TOKEN_1: Pubkey = Pubkey::new_from_array([77, 216, 88, 196, 242, 108, 110, 114, 164, 
    227, 35, 226, 91, 159, 215, 34, 53, 160, 103, 
    34, 112, 245, 190, 244, 241, 187, 115, 217, 129, 
    234, 60, 251]
);

// 4jWgPRKxZoz6LtyvB4sz8VCL6H85RhLmE4oPMtVqRxty Token Mint 2
const MINT_TOKEN_2: Pubkey = Pubkey::new_from_array([55, 119, 3, 84, 9, 54, 18, 44, 83, 239, 210, 
    3, 44, 183, 114, 238, 70, 32, 71, 217, 85, 146, 
    21, 114, 95, 239, 87, 165, 206, 136, 233, 130]
);

// 9RWfXS5eeWYSxGR9YVmBucqk7ArsPKZ3wGCJD6tJMxnv Token 1 pda
const TOKEN_PDA_1: Pubkey = Pubkey::new_from_array([125, 36, 249, 236, 177, 1, 6, 25, 74, 144, 51
    , 179, 159, 214, 77, 149, 102, 126, 
    168, 154, 188, 220, 6, 202, 145, 240, 
    104, 69, 232, 160, 237, 115]
);


fn main() {

    dotenv().ok();
    env_logger::init();

    let client = RpcClient::new_with_commitment(RPC_DEV, CommitmentConfig::confirmed());

    info!("Load program id and rpc connect");


    let wallet_string = fs::read_to_string("~/.config/solana/dev.json").unwrap();
    let keypair_bytes: Vec<u8> = serde_json::from_str(&wallet_string).unwrap();
    let payer1 = Keypair::try_from(&keypair_bytes[..]).unwrap();


    let payer = Keypair::new();

    info!("test account: {}", payer.pubkey());

    let wallet_pubkey = payer.pubkey();

    match client.get_balance(&wallet_pubkey) {

        Ok(balance) => {

            if (balance as f64 / 1_000_000_000.0) < 1.0 {

                info!("request devnet airdrop...");
                let airdrop_signature = client.request_airdrop(&payer.pubkey(), 1_000_000_000).expect("Failed to get airdrop"); // 1 SOL
            
                info!("Airdrop sign : {airdrop_signature}");
            
                info!("等待空投确认...");
                loop {
                    match client.confirm_transaction(&airdrop_signature) {
                        Ok(confirmed) => {
                            if confirmed {
                                info!("✅ 空投确认成功！");
                                break;
                            }
                        }
                        Err(e) => {
                            error!("确认空投时出错: {}", e);
                            std::thread::sleep(Duration::from_secs(2));
                            continue;
                        }
                    }
                    std::thread::sleep(Duration::from_secs(1));
                }
            }

            else {

                info!("Balance: {} SOL", balance as f64 / 1_000_000_000.0);
            }
        }


        Err(e) => {
            error!("获取余额失败: {}", e);
        }
    };

    // pda account caculate

    let seeds = &[

        b"create_pda",
        wallet_pubkey.as_ref(),
    ];

    let (pda, _) = Pubkey::find_program_address(seeds, &PROGRAM_ID);

    info!("result of pda caculate = {}", pda);

    let token_mint_account = Keypair::new();

    info!("Token pub = {:?}",token_mint_account);

    let rent = sysvar::rent::id();

    // ATA caculation
    let ata = spl_associated_token_account::get_associated_token_address(
        &payer.pubkey(),      // owner (vault PDA)
        &MINT_TOKEN_1      // mint
    );
    



    let instruction_transfer_mint = Instruction::new_with_bytes(

        PROGRAM_ID,
        &ProgramInstruction::TransferToken { amount: 2000_000_000 }.pack(),
        vec![

            AccountMeta::new(wallet_pubkey,true),
            AccountMeta::new(TOKEN_PDA_1,false),
            AccountMeta::new(PDA_TOKEN_VAULT,false),
            AccountMeta::new(ata,false),
            AccountMeta::new(MINT_TOKEN_1,false),
            AccountMeta::new_readonly(spl_token::ID, false),
            AccountMeta::new_readonly(system_program::id(),false),
            AccountMeta::new_readonly(spl_associated_token_account::id(),false),

        ],

    );



    let instruction_mint = Instruction::new_with_bytes(
        
        PROGRAM_ID, 
        &ProgramInstruction::MintToken { 
            amount_to_mint: 1000_000_000, 
        }.pack(), 
        vec![

            AccountMeta::new(wallet_pubkey,true),
            AccountMeta::new(PDA_TOKEN_MANAGER,false),
            AccountMeta::new(ata,false),
            AccountMeta::new(MINT_TOKEN_1,false),
            AccountMeta::new_readonly(spl_token::ID,false),
        ],
    );


    let instruction_create_ata_for_vault = Instruction::new_with_bytes(

        PROGRAM_ID,
        &[9],
        vec![

            AccountMeta::new(wallet_pubkey,true),
            AccountMeta::new(ata,false),
            AccountMeta::new(PDA_TOKEN_VAULT,false),
            AccountMeta::new(MINT_TOKEN_2,false),
            AccountMeta::new_readonly(system_program::id(),false),
            AccountMeta::new_readonly(spl_token::ID, false),
            AccountMeta::new_readonly(spl_associated_token_account::id(),false),
        ],
    );


    let instruction_create_spl = Instruction::new_with_bytes(

        PROGRAM_ID, 
        &[7], 
        vec![

            AccountMeta::new(wallet_pubkey,true),
            AccountMeta::new(PDA_TOKEN_MANAGER,false),
            AccountMeta::new(token_mint_account.pubkey(),true),
            AccountMeta::new_readonly(system_program::id(),false),
            AccountMeta::new_readonly(spl_token::ID, false),
            AccountMeta::new_readonly(rent, false),
        ],
    );



    let instruction_create_pda = Instruction::new_with_bytes(
        
        PROGRAM_ID, 
        &[3], 
        vec![

            AccountMeta::new(wallet_pubkey,true),
            AccountMeta::new(pda,false),
            AccountMeta::new_readonly(system_program::id(),false),
        ],
    );



    let instruction_transfer_to_pda = Instruction::new_with_bytes(
        PROGRAM_ID, 
        &[4], 
        vec![

            AccountMeta::new(wallet_pubkey,true),
            AccountMeta::new(pda,false),
            AccountMeta::new_readonly(system_program::id(),false),
        ],
    );



    let instruction_transfer_from_pda = Instruction::new_with_bytes(

        PROGRAM_ID,
        &[5],
        vec![

            AccountMeta::new(wallet_pubkey,true),
            AccountMeta::new(pda,false),
        ],
    );



    let instruction_create_vault = Instruction::new_with_bytes(

        PROGRAM_ID, 
        &[8], 
        vec![
            AccountMeta::new(wallet_pubkey,true),
            AccountMeta::new(PDA_TOKEN_VAULT,false),
            AccountMeta::new_readonly(system_program::id(),false),
        ],
    );

    let instruction_compute_budget_limit = ComputeBudgetInstruction::set_compute_unit_limit(300_000); // 300k CU
    let instruction_compute_budget_price = ComputeBudgetInstruction::set_compute_unit_price(100_000); // 1000 microlamports per CU


    let mut transaction = Transaction::new_with_payer(

        &[
            instruction_compute_budget_limit,
            instruction_compute_budget_price,


            //instruction_create_pda,
            //instruction_transfer_to_pda,
            //instruction_transfer_from_pda,
            //instruction_create_spl,
            //instruction_create_vault,
            //instruction_create_ata_for_vault,
            //instruction_mint,
            instruction_transfer_mint
        ], 

        Some(&payer.pubkey())
    );


    let recent_blockhash = client.get_latest_blockhash().expect("Failed to get recent blockhash");
    transaction.sign(&[&payer], recent_blockhash);
    
    // 发送交易
    info!("正在调用 Hello 程序...");
    let signature = client.send_and_confirm_transaction(&transaction).expect("Failed to send transaction");
    
    info!("✅ 程序调用成功！");
    info!("交易签名: {}", signature);
    info!("🔍 查看交易: https://solscan.io/tx/{}?cluster=devnet", signature);
    

}
