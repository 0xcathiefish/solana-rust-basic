use borsh::{BorshDeserialize,BorshSerialize};

#[derive(BorshSerialize,BorshDeserialize)]
pub enum ProgramInstruction {

    // Test 
    Test0,
    Test1,

    GetPayerPubkey,
    CreatePda,
    TransferToPda,
    TransferFromPda,
    CreateTokenManager,
    CreateTokenMint,
    CreateVaultPda,
    CreateVaultAta,

    MintToken{

        amount_to_mint: u64,
    },

    TransferToken {
        amount: u64
    },
}

impl ProgramInstruction {

    pub fn unpack(instruction_data: &[u8]) -> Result<Self,borsh::maybestd::io::Error> {

        Self::try_from_slice(instruction_data)
    }

    pub fn pack(self) -> Vec<u8> {

        self.try_to_vec().expect("Failed to serilize")
    }
}


