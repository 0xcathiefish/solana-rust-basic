#![allow(unexpected_cfgs)]
#![allow(deprecated)]  // 忽略弃用警告

pub mod instruction;
use instruction::ProgramInstruction;

mod check;
use check::*;


use solana_program::{
    account_info::{next_account_info, AccountInfo}, 
    entrypoint::{ProgramResult}, 
    entrypoint,
    msg, 
    program::{invoke, invoke_signed}, 
    program_error::ProgramError, 
    program_pack::Pack, 
    pubkey::Pubkey, 
    system_instruction, 
    sysvar::{rent::Rent, Sysvar} 
};


use spl_token::{
    state::Mint,
    instruction as spl_instruction
};

use spl_associated_token_account::{
    
    instruction as ata_instruction,   
};

entrypoint!(process_instruction);


fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],

) -> ProgramResult {

    Check::check_instr(instruction_data)?;

    let instruction = ProgramInstruction::unpack(instruction_data)
        .map_err(|_| ProgramError::InvalidInstructionData)?;

    let accounts_iter = &mut accounts.iter();

    let payer_account = next_account_info(accounts_iter)?;

    match instruction {

        ProgramInstruction::Test0 => {

            msg!("Instruction 0");
        }

        ProgramInstruction::Test1 => {

            msg!("Instruction 1");
        }

        ProgramInstruction::GetPayerPubkey => {
            
            msg!("Instruction 2");
            msg!("payer account is {:?}",payer_account.key);

        }

        ProgramInstruction::CreatePda => { //Create a PDA account

            msg!("Instruction 3");
            msg!("Create a PDA account");


            let pda_import  = next_account_info(accounts_iter)?;
            let system_program_account = next_account_info(accounts_iter)?;


            // check pda and system program
            Check::check_pda_valid(pda_import, payer_account, program_id)?;
            Check::check_pda_owner(pda_import, program_id)?;
            Check::check_system_program(system_program_account)?;

            // Check is the pda account already live ?
            if pda_import.lamports() > 0 {

                msg!("pda account already exists with {} lamports",pda_import.lamports());
                return Ok(());
            }

            else {

                msg!("Creating the pda account");

                let seeds= &[

                    b"create_pda",
                    payer_account.key.as_ref(),
                ];

                let (pda,bump_seed) = Pubkey::find_program_address(seeds, program_id);

                let account_size = 8;
                let rent = Rent::get()?;
                let required_lamports = rent.minimum_balance(account_size);

                let seeds_with_bumps = &[

                    b"create_pda",
                    payer_account.key.as_ref(),
                    &[bump_seed],
                ];


                let create_pda_instruction = system_instruction::create_account(

                    payer_account.key,
                    &pda,
                    required_lamports,
                    account_size as u64,
                    program_id
                );

                invoke_signed(

                    &create_pda_instruction, 
                    &[

                        payer_account.clone(),          // AccountInfo
                        pda_import.clone(),             // AccountInfo
                        system_program_account.clone(), // AccountInfo
                    ], 
                    &[seeds_with_bumps],
                )?;

                msg!("pda address: {}",&pda);
                msg!("Lamports required: {}", required_lamports);
            }
        }

        // Transfer 0.005 sol from user to pda
        ProgramInstruction::TransferToPda => {

            msg!("Instruction 4");
            msg!("Transfer 0.005 sol to pda account");

            let pda_import = next_account_info(accounts_iter)?;
            let system_program_account = next_account_info(accounts_iter)?;


            // pda check
            Check::check_pda_owner(pda_import, program_id)?;
            Check::check_pda_owner(pda_import, program_id)?;

            // System program id check
            Check::check_system_program(system_program_account)?;
            Check::check_is_signer(payer_account)?;

            let transfer_to_pda_instruction = system_instruction::transfer(

                payer_account.key, 
                pda_import.key, 
                (0.005 * 1_000_000_000.0 ) as u64,
            );

            invoke(

                &transfer_to_pda_instruction, 
                &[

                    payer_account.clone(),
                    pda_import.clone(),
                    system_program_account.clone(),
                ],
            )?;
        }

        // transfer 0.005 sol from pda to user
        ProgramInstruction::TransferFromPda => {

            msg!("Instruiction 5");
            msg!("Transfer from PDA to user account");

            let pda_import = next_account_info(accounts_iter)?;

            // check
            Check::check_whitelist(payer_account)?;
            Check::check_pda_valid(pda_import, payer_account, program_id)?;
            Check::check_pda_owner(pda_import, program_id)?;

            let lamports_to_transfer = (0.005 * 1_000_000_000.0) as u64;

            // balance check
            Check::check_balance(pda_import, lamports_to_transfer)?;

            **pda_import.try_borrow_mut_lamports()? -= lamports_to_transfer;
            **payer_account.try_borrow_mut_lamports()? += lamports_to_transfer;

        }

        // create a token manager and initialize it
        ProgramInstruction::CreateTokenManager => {

            let pda_import              = next_account_info(accounts_iter)?;     
            let system_program_account  = next_account_info(accounts_iter)?;  
            let token_program_account   = next_account_info(accounts_iter)?;   
            let rent_sysvar_account     = next_account_info(accounts_iter)?;      


            // check
            Check::check_token_manager(pda_import,program_id)?;
            Check::check_system_program(system_program_account)?;
            Check::check_token_program(token_program_account)?;           
            Check::check_is_signer(payer_account)?;
            Check::check_whitelist(payer_account)?;

            
            // First, use system instruction to create a account / is it live ?
            if pda_import.lamports() > 0 {

                msg!("Token manager pda account already live !");
            }

            else {

                msg!("Creating the token manager pda account !");

                let rent = Rent::get()?;
                let required_lamports = rent.minimum_balance(Mint::LEN);


                let seeds = &[

                    b"token_manager",
                    payer_account.key.as_ref(),
                ];

                let (pda, bump_seed) = Pubkey::find_program_address(seeds, program_id);

                let seeds_with_bump = &[

                    b"token_manager",
                    payer_account.key.as_ref(),
                    &[bump_seed],
                ];


                let instruction_creat_mint_account = system_instruction::create_account(

                    &payer_account.key, 
                    &pda, 
                    required_lamports, 
                    Mint::LEN as u64, 
                    program_id
                );

                
                invoke_signed(
                    &instruction_creat_mint_account, 
                    &[
                        payer_account.clone(),
                        pda_import.clone(),
                        system_program_account.clone(),
                    ], 
                    &[seeds_with_bump],
                )?;
            }

            // Next, build a SPL-token mint


            // Thirdly, build a ATA account

        }

        // create spl-token mint
        ProgramInstruction::CreateTokenMint => {

            let pda_import              = next_account_info(accounts_iter)?;   
            let token_mint_account      = next_account_info(accounts_iter)?;  
            let system_program_account  = next_account_info(accounts_iter)?;  
            let token_program_account   = next_account_info(accounts_iter)?;   
            let rent_sysvar_account     = next_account_info(accounts_iter)?;   

            // check
            Check::check_system_program(system_program_account)?;
            Check::check_is_signer(payer_account)?;

            let seeds: &[&[u8]] = &[

                b"token_manager",
            ];
    
            let (_,bump_seed) = Pubkey::find_program_address(seeds, program_id);
    
            let seeds_with_bump: &[&[u8]] = &[
    
                b"token_manager",
                &[bump_seed],
            ];


            // Token manager check
            if pda_import.lamports() > 0 {

                msg!("Token manager pda account already live !");
            }

            else {

                msg!("create token manager account!");

                let account_size: usize = 8;
                let rent = Rent::get()?;
                let lamports_required = rent.minimum_balance(account_size);

                let instruction_create_token_minter = system_instruction::create_account(

                    payer_account.key, 
                    pda_import.key, 
                    lamports_required, 
                    account_size as u64, 
                    program_id,
                );

                invoke_signed(

                    &instruction_create_token_minter, 
                    &[
                        payer_account.clone(),
                        pda_import.clone(),
                        system_program_account.clone(),
                    ], 
                    &[seeds_with_bump],
                )?;
            }

            Check::check_token_manager(pda_import, program_id)?;

            // Token mint logic
            let mint_authority = pda_import.key;
            let rent = Rent::get()?;
            let lamports_required = rent.minimum_balance(Mint::LEN);            


            // need to create mint account first
            let instruction_create_mint_account = system_instruction::create_account(

                payer_account.key, 
                token_mint_account.key, 
                lamports_required, 
                Mint::LEN as u64, 
                &spl_token::ID,
            );

            invoke(

                &instruction_create_mint_account, 
                &[
                    payer_account.clone(),
                    token_mint_account.clone(),
                    system_program_account.clone(),
                ],
            )?;


            // Initialize the token mint account
            let instruction_mint_token = spl_instruction::initialize_mint(

                token_program_account.key, 
                token_mint_account.key, 
                mint_authority, 
                None,
                6
            )?;

            invoke(

                &instruction_mint_token, 
                &[
                    token_mint_account.clone(),
                    rent_sysvar_account.clone(),
                ], 
            )?;

            msg!("Token mint pub is {}",token_mint_account.key);

        }

        // create vault pda account
        ProgramInstruction::CreateVaultPda => {

            msg!("Instruction 8");
            msg!("Create vault pda");

            Check::check_whitelist(payer_account)?;

            let pda_import              = next_account_info(accounts_iter)?;
            let system_program_account  = next_account_info(accounts_iter)?;


            if pda_import.lamports() > 0 {

                msg!("vault pda already live");
                return Ok(())
            }

            else {

                let seeds :&[&[u8]] = &[
    
                    b"create_vault_pda"
                ];
    
                let (pda,bump_seeds) = Pubkey::find_program_address(seeds, program_id);


                let seeds_with_bump: &[&[u8]] = &[

                    b"create_vault_pda",
                    &[bump_seeds],
                ];

                let account_size = 0;
                let rent=Rent::get()?;
                let lamports_required = rent.minimum_balance(account_size);

                

                let instruction_create_vaultpda = system_instruction::create_account(

                    payer_account.key, 
                    pda_import.key, 
                    lamports_required, 
                    account_size as u64, 
                    program_id
                );

                invoke_signed(

                    &instruction_create_vaultpda, 
                    &[

                        payer_account.clone(),
                        pda_import.clone(),
                        system_program_account.clone(),
                    ],
                    &[seeds_with_bump],
                )?;
            }
        }

        // create ATA for pda vault
        ProgramInstruction::CreateVaultAta => {


            Check::check_whitelist(payer_account)?;

            let ata_import              = next_account_info(accounts_iter)?;
            let pda_import              = next_account_info(accounts_iter)?;
            let token_mint_account      = next_account_info(accounts_iter)?;
            let system_program_account  = next_account_info(accounts_iter)?;  
            let token_program_account   = next_account_info(accounts_iter)?;
            let ata_program_account     = next_account_info(accounts_iter)?;


            let expected_ata = spl_associated_token_account::get_associated_token_address(
                pda_import.key,                 // owner (vault PDA)
                token_mint_account.key      // mint
            );

            if ata_import.key != &expected_ata {

                return Err(ProgramError::InvalidAccountData);
            }

            let instruction_create_ata = ata_instruction::create_associated_token_account_idempotent(

                payer_account.key, 
                pda_import.key, 
                token_mint_account.key, 
                token_program_account.key
            );

            invoke(

                &instruction_create_ata,
                &[

                    payer_account.clone(),
                    ata_import.clone(),
                    pda_import.clone(),
                    token_mint_account.clone(),
                    system_program_account.clone(),
                    token_program_account.clone(),
                    ata_program_account.clone(),
                ],

            )?;

        }

        // Mint Token and transfer to destination ATA
        ProgramInstruction::MintToken { amount_to_mint } => {

            Check::check_whitelist(payer_account)?;

            let pda_token_manager       = next_account_info(accounts_iter)?;
            let dst_account             = next_account_info(accounts_iter)?;
            let token_mint_account      = next_account_info(accounts_iter)?;
            let token_program_account   = next_account_info(accounts_iter)?;


            let seeds: &[&[u8]] = &[

                b"token_manager",
            ];
    
            let (_, bump_seed) = Pubkey::find_program_address(seeds, program_id);
    
            let seeds_with_bump: &[&[u8]] = &[
    
                b"token_manager",
                &[bump_seed],
            ];




            let instruction_mint = spl_instruction::mint_to(

                token_program_account.key, 
                token_mint_account.key, 
                dst_account.key, 
                pda_token_manager.key, 
                &[], 
                amount_to_mint
            )?;


            invoke_signed(

                &instruction_mint, 
                &[
                    token_mint_account.clone(),
                    dst_account.clone(),
                    pda_token_manager.clone(),
                    token_program_account.clone(),
                ], 
                &[seeds_with_bump],
            )?;

        }
        
        // Transfer the Mint token
        ProgramInstruction::TransferToken { amount } => {


            let token_pda = next_account_info(accounts_iter)?;
            let vault_pda = next_account_info(accounts_iter)?;
            let ata_import = next_account_info(accounts_iter)?;
            let token_mint_account = next_account_info(accounts_iter)?;
            let token_program_account = next_account_info(accounts_iter)?;
            let system_program_account = next_account_info(accounts_iter)?;
            let ata_program_account = next_account_info(accounts_iter)?;
            
            let seeds :&[&[u8]] = &[
    
                b"create_vault_pda"
            ];
    
            let (_,bump_seeds) = Pubkey::find_program_address(seeds, program_id);
    
    
            let vault_seeds_with_bump: &[&[u8]] = &[
    
                b"create_vault_pda",
                &[bump_seeds],
            ];

            // first, create a ATA account
            //let test_wallet_ata = spl_associated_token_account::get_associated_token_address(test_wallet.key, token_mint_account.key);
            
            let instruction_create_ata = ata_instruction::create_associated_token_account_idempotent(

                payer_account.key, 
                payer_account.key, 
                token_mint_account.key, 
                token_program_account.key
            );

            invoke(

                &instruction_create_ata,
                &[
                    payer_account.clone(),
                    ata_import.clone(),
                    payer_account.clone(),
                    token_mint_account.clone(),
                    system_program_account.clone(),
                    token_program_account.clone(),
                    ata_program_account.clone(),
                ],
            )?;


            let instruction_transfer = spl_instruction::transfer(

                token_program_account.key, 
                token_pda.key, 
                ata_import.key, 
                vault_pda.key, 
                &[], 
                amount
            )?;

            invoke_signed(

                &instruction_transfer,
                &[
                    token_pda.clone(),
                    ata_import.clone(),
                    vault_pda.clone(),
                    token_program_account.clone(),
                ],
                &[vault_seeds_with_bump],
            )?;

        }

    }

    msg!("Our program's Program ID: {}", &program_id);

    Ok(())
}
