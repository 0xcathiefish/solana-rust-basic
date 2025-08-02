# Solana 原生 Rust 基础功能实现指南

这是一个全面的 Solana 程序开发归档，涵盖了从基础 PDA 操作到高级 SPL Token 交互的核心功能

## 目录

1. [环境配置](#环境配置)
2. [测试指令](#测试指令)
3. [PDA 账户操作](#pda-账户操作)
4. [SOL 转账操作](#sol-转账操作)
5. [SPL Token 操作](#spl-token-操作)
6. [高级 Token 功能](#高级-token-功能)

## 环境配置

### Anchor

Anchor 是目前集成度非常高的 Solana 开发框架，提供了完整的工具链和开发体验。但必须说明的是，Anchor由于其高度抽象，
若非熟悉的人，实在看不懂它到底省略了什么，一开始的开发构建，还是基于最原始的rust为好，其次，anchor的编译出来的文件非常大？

Anchor & Solana 版本兼容性表

| Anchor 版本 | Solana 版本 | Rust 版本 | Node.js 版本 | 发布日期 | 备注 |
|------------|-------------|-----------|--------------|----------|------|
| **0.31.1** | **2.1.0+** | **1.79.0+** | **17.0+** | 2025-04-19 | 🔥 推荐最新版本 |
| **0.31.0** | **2.1.0+** | **1.79.0+** | **17.0+** | 2025-03-08 | Solana v2 正式支持 |
| 0.30.1 | 1.18.8 | 1.70.0+ | 17.0+ | 2024-06-20 | 最低支持 1.16.0 |
| 0.30.0 | 1.18.8 | 1.70.0+ | 17.0+ | 2024-04-15 | 最低支持 1.16.0 |
| 0.29.0 | 1.17.0 | 1.62.0+ | 16.0+ | 2023-10-16 | 仍支持 1.16.0 |
| 0.28.0 | 1.16.0 | 1.60.0+ | 16.0+ | 2023-06-09 | 最大版本 <1.17.0 |
| 0.27.0 | 1.14.16 | 1.60.0+ | 16.0+ | 2023-03-08 | - |
| 0.26.0 | 1.14.16 | 1.60.0+ | 16.0+ | 2022-12-15 | - |
| 0.25.0 | 1.10.29 | 1.60.0+ | 16.0+ | 2022-07-05 | - |
| 0.24.0 | 1.9.13 | 1.59.0+ | 16.0+ | 2022-04-12 | - |

注：经过实测，**Ubuntu 22.04** 无法使用 **Anchor 0.31.0** 及以上的版本，报错内核版本不够

---

### solana-cli 

solana-cli 在升级后，由anza维护，但是**anza**又只提供**2.0**以上的版本，旧版只能从github下载解压，但是实测出来，旧版解压出来总有问题，
在真正编译的时候一直报错缺东西，而且也容易出现anchor不匹配问题

```shell
#新版安装命令
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"
```

```shell
#如果非要安装旧版

wget https://github.com/solana-labs/solana/releases/download/v1.16.27/solana-release-x86_64-unknown-linux-gnu.tar.bz2
mkdir -p ~/.local/share/solana/install/releases/1.16.27


# 解压安装
tar -xjf solana-release-x86_64-unknown-linux-gnu.tar.bz2 \
    --strip-components=1 \
    -C ~/.local/share/solana/install/releases/1.16.27
    
    
# 设置为活动版本，有两个办法，对应到环境变量export那里，如果安装多个版本，则可以通过软连接来切换，如果只有一个版本，直接不软连接 将版本路径写入环境变量也行
ln -sf ~/.local/share/solana/install/releases/1.16.27 \
       ~/.local/share/solana/install/active_release
       
       
# 切换版本 首先删除原文件夹，操作方法，直接覆盖

rm -rf ~/.local/share/solana/install/active_release

ln -sf ~/.local/share/solana/install/releases/TARGET_VERSION \
       ~/.local/share/solana/install/active_release


# ~/.bashrc 环境变量设置
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

---

### rustup

使用rustup来管理rustc版本，因为rustup有个特别功能，就是可以为特定工程 设定特定版本，而不影响其它全局的rust版本

简单来讲就是，可以为某个文件夹，设定特点的rustc 版本

```shell
# 下载并运行官方安装脚本
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# rustp 安装指定版本
rustup install 1.70.0

# rustup 查看已安装的rustc版本
rustup toolchain list

# rustup 查看所有override特别设定
rustup override list

# rustup 设置特别版本
rustup override set 1.70.0 

# rustc 查看版本
rustc --version

# 环境变量
export PATH="/home/ubuntu/.cargo/bin:$PATH"
```

---

### nvm

使用nvm管理nodejs 版本


```shell
# 下载
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.4/install.sh | bash


#环境变量
export NVM_DIR="$HOME/.nvm"
[ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh"  # This loads nvm
[ -s "$NVM_DIR/bash_completion" ] && \. "$NVM_DIR/bash_completion"  # This loads nvm bash_completion

#查看候选版本
nvm ls-remote

nvm install 

nvm use ***

# 全局安装 yarn
npm install -g yarn

# 验证安装
yarn --version

```

---

### 总结

```shell
solana-cli 2.2.21 (src:23e01995; feat:3073396398, client:Agave)
rustc 1.88.0 (6b00bc388 2025-06-23)
node -v = 22.17.0
yarn -v = 1.22.22
```

---

## 测试指令

### 1. Test0 - 基础测试

**功能**: 最简单的测试指令，仅打印日志

对于链上Program，使用**solana_program**这个库，对于链下客户端，则使用**solana_sdk**，这二者只是目标源的区别

对于链上Program，可以使用```msg!()``` 宏打印log信息

一个交易，是从客户端打包完成，发送给rpc广播，模拟执行后，最终交由最终领导者节点打包执行。对于一个tx，链上Program接受的格式如下
1. ```program_id: &Pubkey```即Program的地址，类型是 ```&Pubkey```
2. ```accounts```即接下来所有操作会涉及到的账户，类型是 ```&[AccountInfo]``` 对于solana链上程序，为了安全，其所操作的账户只能全部由客户端提供，不能自己指定，虽然其实也可以
3. ```instruction_data```，，有点像是CPU指令集，但这个是自定义的，数据类型是 ```&[u8]```

至于```entrypoint!(process_instruction);```则是入口函数，一旦Program被调用，将会自动执行这个函数


**Program**
```shell
#![allow(unexpected_cfgs)]  // 对于一些烦人的无效警告，可以这样忽略掉
#![allow(deprecated)]       // 忽略弃用警告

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

entrypoint!(process_instruction);

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],

) -> ProgramResult {}
```

对应前面说过到的Program接受的格式，客户端自然要生成相应的格式
这里使用```Instruction```的```new_with_bytes```方法来生成Program 的指令,
值得一提的是，客户端往往容易定义/生成 ```pubkey``` 格式的钱包地址，但是我们需要的是```&AccountInfo```，为此
客户端便捷的使用```AccountMeta::new()```来将一个```pubkey``` 转化为```&AccountInfo```

**Client**:
```rust
let instruction = Instruction::new_with_bytes(
    PROGRAM_ID,
    &[0],
    vec![AccountMeta::new(wallet_pubkey, true)],
);
```

对于```instruction_data```，本质就是指令集，链上Program，对```vec![accounts]``` 通过创建迭代器来解析，
顺着客户端在```vec![]```中的顺序，按顺序一个个解析出来，这样我们就获得了客户端想传递给我们的账户地址，

**Proggram**
```rust
fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],

) -> ProgramResult {

    let accounts_iter = &mut accounts.iter();

    let payer_account = next_account_info(accounts_iter)?;
}
```

对于指令则是匹配来解析，匹配后执行内部逻辑，由于入口函数返回结果式ProgramResult，这个其实就是Result，
只是solana重命名为ProgramResult，即要么返回```()```，要么返回```Err```，所以内部逻辑一定有返回

```rust
// 可以直接获取instruction_data中的数据，匹配执行

let ins = instruction_data[1];
match ins {

    1 => {}
    2 => {}
    3 => {}
}

```

在此基础上，单纯的u64数字，指令非常不方便理解，如果换成英文名命名的指令是不是更好？
这里使用```pub enum```定义指令
**instruction**
```rust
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

```

但注意前面说过，链上Program接收的格式是```&[u8]```
所以如果使用结构体或其他方式指令，也必须转化回```&[u8]```，这就是Borshserialize的作用，
这个序列化可以支持将任意命名方式的数据，格式化为```&[u8]```，
链上程序反序列化，又再次将```&[u8]```解析回原始定义的指令

**instruction**
```rust
impl ProgramInstruction {

    // 序列化
    pub fn unpack(instruction_data: &[u8]) -> Result<Self,borsh::maybestd::io::Error> {
        Self::try_from_slice(instruction_data)
    }

    // 反序列化
    pub fn pack(self) -> Vec<u8> {
        self.try_to_vec().expect("Failed to serilize")
    }
}
```

**Program**
```rust
match instruction {

    ProgramInstruction::Test0 => {

        msg!("Instruction 0");
    }
}
```

**Client**
```rust
    let instruction_transfer_mint = Instruction::new_with_bytes(
        PROGRAM_ID,
        &ProgramInstruction::TransferToken { amount: 2000_000_000 }.pack(),
        vec![],
    );
```
---

### 2. GetPayerPubkey - 获取支付者公钥

通过获取支付者的公钥，可以实现白名单，只允许特定地址调用Program

**功能**: 打印支付者账户的公钥

**客户端代码**:
```rust
let instruction = Instruction::new_with_bytes(
    PROGRAM_ID,
    &ProgramInstruction::GetPayerPubkey.pack(),
    vec![AccountMeta::new(wallet_pubkey, true)],
);
```

**程序端代码**:
```rust
ProgramInstruction::GetPayerPubkey => {
    msg!("Instruction 2");
    msg!("payer account is {:?}", payer_account.key);

    if payer_account.key != pubkey!("xxx") {

        return Err(ProgramError::XXX)
    }
}
```

但这里其实还有bug，如果一个其它恶意用户，它第一个传入的 是这个地址的 pubkey，即可绕开白名单限制
，所以这里还需要加多一个限制，这个payer_account还必须是签名者

**check**
```rust
// Whitelist check
pub fn check_whitelist(payer_account: &AccountInfo) -> ProgramResult {

    const WHITELISTED_USER: [Pubkey;1] = [

        pubkey!("Gkm1jpBw9yv2jrFGNDcHJP2ThL2MsHXGvLT1agbNSyqG"),
    ];

    if !WHITELISTED_USER.contains(payer_account.key) || !payer_account.is_signer {

        return Err(ProgramError::IncorrectAuthority);
    }

    else {

        Ok(())
    }
}
```

---

## PDA 操作

### 3. CreatePda - 创建 PDA 账户

PDA账户 即 程序派生账户，solana上一切都是账户，PDA则是一种特殊的 off-curve账户，
即没有私钥的一种 特殊账户，通过一个自定义的种子和程序id共同计算出来唯一地址，
只能由```program_id```来代替签名，而program_id是一个程序强制
绑定的，无法通过传入账户冒充，这就实现了唯一安全

由于前面说过的，Program不建议使用非传入账户，故客户端需要自己计算并传入，
Program自己计算进行检查

为用户创建一个程序派生账户 (PDA)

**Client**:
```rust
// 计算 PDA 地址
let seeds = &[b"create_pda", wallet_pubkey.as_ref()];
let (pda, _) = Pubkey::find_program_address(seeds, &PROGRAM_ID);

let instruction = Instruction::new_with_bytes(
    PROGRAM_ID,
    &ProgramInstruction::CreatePda.pack(),
    vec![
        AccountMeta::new(wallet_pubkey, true),          // 支付者
        AccountMeta::new(pda, false),                   // PDA 账户
        AccountMeta::new_readonly(system_program::id(), false), // 系统程序
    ],
);
```

为了保证两边算出来的一样，所以种子也必须一样，这里所有的验证逻辑都放到了Check中

**check**
```rust
// pda valid check
pub fn check_pda_valid(pda_import: &AccountInfo, payer_account: &AccountInfo, program_id: &Pubkey) -> ProgramResult {

    let seeds = &[

        b"create_pda",
        payer_account.key.as_ref(),
    ];

    let (pda_caculate, _) = Pubkey::find_program_address(seeds, program_id);

    if &pda_caculate != pda_import.key {

        return Err(ProgramError::InvalidAccountData);
    }

    else {

        Ok(())
    }
}
```

Program链上计算，但这个计算不是为了验证，而是为了得到最终的seeds_with_bump，
prorgam 就是用这个，调用invoke_signed，代表pda签名,
```system_instruction```这里创建账户，使用的是```create_account```

**Program**:
```rust
ProgramInstruction::CreatePda => {
    msg!("Create a PDA account");
    
    let pda_import = next_account_info(accounts_iter)?;
    let system_program_account = next_account_info(accounts_iter)?;

    // 验证账户
    Check::check_pda_valid(pda_import, payer_account, program_id)?;
    Check::check_system_program(system_program_account)?;

    if pda_import.lamports() > 0 {
        msg!("PDA account already exists");
        return Ok(());
    }

    let seeds = &[b"create_pda", payer_account.key.as_ref()];
    let (pda, bump_seed) = Pubkey::find_program_address(seeds, program_id);

    let account_size = 8;
    let rent = Rent::get()?;
    let required_lamports = rent.minimum_balance(account_size);

    let seeds_with_bump = &[
        b"create_pda",
        payer_account.key.as_ref(),
        &[bump_seed],
    ];

    let create_pda_instruction = system_instruction::create_account(
        payer_account.key,
        &pda,
        required_lamports,
        account_size as u64,
        program_id,
    );

    invoke_signed(
        &create_pda_instruction,
        &[
            payer_account.clone(),
            pda_import.clone(),
            system_program_account.clone(),
        ],
        &[seeds_with_bump],
    )?;

    msg!("PDA address: {}", &pda);
}
```

**关键概念**:
- PDA 是由 seeds 和 program_id 确定性生成的账户
- `invoke_signed` 允许程序代表 PDA 签名
- 必须使用正确的 bump seed

---

## SOL 转账操作

### 4. TransferToPda - 向 PDA 转账 SOL

**功能**: 从用户账户向 PDA 转账 0.005 SOL

**Client**:
```rust
let instruction = Instruction::new_with_bytes(
    PROGRAM_ID,
    &ProgramInstruction::TransferToPda.pack(),
    vec![
        AccountMeta::new(wallet_pubkey, true),          // 支付者
        AccountMeta::new(pda, false),                   // PDA 接收者
        AccountMeta::new_readonly(system_program::id(), false), // 系统程序
    ],
);
```

对于转账SOL，对于账户类型有特殊要求，
有两种方法：
1. 直接修改账户的lamports字段
2. 调用系统转账程序，有系统转账程序转SOL，有spl程序转SPL-toekn

| 账户类型 | 所有者 | 数据大小 | 系统程序能转账？ |
| --- | --- | --- | --- |
| 钱包账户 | 系统程序 | 0 | ✅ 可以 |
| PDA账户 | 你的程序 | > 0 | ❌ 不可以 |
| Token账户 | Token程序 | 固定大小 | ❌ 不可以 |


**Program**:
```rust
ProgramInstruction::TransferToPda => {
    msg!("Transfer 0.005 SOL to PDA account");
    
    let pda_import = next_account_info(accounts_iter)?;
    let system_program_account = next_account_info(accounts_iter)?;

    // 验证账户
    Check::check_pda_owner(pda_import, program_id)?;
    Check::check_system_program(system_program_account)?;
    Check::check_is_signer(payer_account)?;

    let transfer_instruction = system_instruction::transfer(
        payer_account.key,
        pda_import.key,
        (0.005 * 1_000_000_000.0) as u64,
    );

    invoke(
        &transfer_instruction,
        &[
            payer_account.clone(),
            pda_import.clone(),
            system_program_account.clone(),
        ],
    )?;
}
```


### 5. TransferFromPda - 从 PDA 转账

这就是那个特殊情况，从PDA转账，只能修改数据字段实现，没法调用系统程序

**功能**: 从 PDA 向用户转账 0.005 SOL

**Client**:
```rust
let instruction = Instruction::new_with_bytes(
    PROGRAM_ID,
    &ProgramInstruction::TransferFromPda.pack(),
    vec![
        AccountMeta::new(wallet_pubkey, true),  // 接收者
        AccountMeta::new(pda, false),           // PDA 发送者
    ],
);
```

**Program**:
```rust
ProgramInstruction::TransferFromPda => {
    msg!("Transfer from PDA to user account");
    
    let pda_import = next_account_info(accounts_iter)?;

    // 验证账户和权限
    Check::check_whitelist(payer_account)?;
    Check::check_pda_valid(pda_import, payer_account, program_id)?;
    Check::check_pda_owner(pda_import, program_id)?;

    let lamports_to_transfer = (0.005 * 1_000_000_000.0) as u64;
    Check::check_balance(pda_import, lamports_to_transfer)?;

    // 直接修改账户余额
    **pda_import.try_borrow_mut_lamports()? -= lamports_to_transfer;
    **payer_account.try_borrow_mut_lamports()? += lamports_to_transfer;
}
```

---

## SPL Token 操作

### 6. CreateTokenManager

**功能**: 创建一个 PDA 作为 Token 的 mint authority

**Client**:
```rust
// 计算 Token Manager PDA
let seeds = &[b"token_manager"];
let (token_manager_pda, _) = Pubkey::find_program_address(seeds, &PROGRAM_ID);

let instruction = Instruction::new_with_bytes(
    PROGRAM_ID,
    &ProgramInstruction::CreateTokenManager.pack(),
    vec![
        AccountMeta::new(wallet_pubkey, true),
        AccountMeta::new(token_manager_pda, false),
        AccountMeta::new_readonly(system_program::id(), false),
        AccountMeta::new_readonly(spl_token::ID, false),
        AccountMeta::new_readonly(sysvar::rent::id(), false),
    ],
);
```

**Program**:
```rust
ProgramInstruction::CreateTokenManager => {
    let pda_import = next_account_info(accounts_iter)?;
    let system_program_account = next_account_info(accounts_iter)?;
    let token_program_account = next_account_info(accounts_iter)?;
    let rent_sysvar_account = next_account_info(accounts_iter)?;

    // 验证权限
    Check::check_token_manager(pda_import, program_id)?;
    Check::check_system_program(system_program_account)?;
    Check::check_token_program(token_program_account)?;
    Check::check_is_signer(payer_account)?;
    Check::check_whitelist(payer_account)?;

    if pda_import.lamports() > 0 {
        msg!("Token manager already exists!");
        return Ok(());
    }

    let seeds = &[b"token_manager"];
    let (pda, bump_seed) = Pubkey::find_program_address(seeds, program_id);

    let account_size = 8;
    let rent = Rent::get()?;
    let required_lamports = rent.minimum_balance(account_size);

    let seeds_with_bump = &[b"token_manager", &[bump_seed]];

    let create_instruction = system_instruction::create_account(
        payer_account.key,
        &pda,
        required_lamports,
        account_size as u64,
        program_id,
    );

    invoke_signed(
        &create_instruction,
        &[
            payer_account.clone(),
            pda_import.clone(),
            system_program_account.clone(),
        ],
        &[seeds_with_bump],
    )?;
}
```

### 7. CreateTokenMint

**功能**: 创建一个新的 SPL Token Mint，使用 Token Manager 作为 mint authority

**Client**:
```rust
let token_mint_account = Keypair::new();

let instruction = Instruction::new_with_bytes(
    PROGRAM_ID,
    &ProgramInstruction::CreateTokenMint.pack(),
    vec![
        AccountMeta::new(wallet_pubkey, true),
        AccountMeta::new(token_manager_pda, false),
        AccountMeta::new(token_mint_account.pubkey(), true),
        AccountMeta::new_readonly(system_program::id(), false),
        AccountMeta::new_readonly(spl_token::ID, false),
        AccountMeta::new_readonly(sysvar::rent::id(), false),
    ],
);

// 需要同时签名 payer 和 token_mint_account
transaction.sign(&[&payer, &token_mint_account], recent_blockhash);
```

**Program**:
```rust
ProgramInstruction::CreateTokenMint => {
    // 创建 Token Mint 的详细实现
    let pda_import = next_account_info(accounts_iter)?;
    let token_mint_account = next_account_info(accounts_iter)?;
    let system_program_account = next_account_info(accounts_iter)?;
    let token_program_account = next_account_info(accounts_iter)?;
    let rent_sysvar_account = next_account_info(accounts_iter)?;

    // 创建并初始化 Mint 账户
    let rent = Rent::get()?;
    let lamports_required = rent.minimum_balance(Mint::LEN);

    let create_mint_instruction = system_instruction::create_account(
        payer_account.key,
        token_mint_account.key,
        lamports_required,
        Mint::LEN as u64,
        &spl_token::ID,
    );

    invoke(
        &create_mint_instruction,
        &[
            payer_account.clone(),
            token_mint_account.clone(),
            system_program_account.clone(),
        ],
    )?;

    // 初始化 Mint
    let initialize_mint_instruction = spl_instruction::initialize_mint(
        token_program_account.key,
        token_mint_account.key,
        pda_import.key, // mint authority
        None,           // freeze authority
        6,              // decimals
    )?;

    invoke(
        &initialize_mint_instruction,
        &[
            token_mint_account.clone(),
            rent_sysvar_account.clone(),
        ],
    )?;

    msg!("Token mint created: {}", token_mint_account.key);
}
```

### 8. MintToken

**功能**: 使用 Token Manager PDA 作为 mint authority，mint 指定数量的 token

**Client**:
```rust
let mint_instruction = ProgramInstruction::MintToken {
    amount_to_mint: 2_000_000_000, // 2 tokens (6 decimals)
};

let instruction = Instruction::new_with_bytes(
    PROGRAM_ID,
    &mint_instruction.pack(),
    vec![
        AccountMeta::new(wallet_pubkey, true),
        AccountMeta::new(token_manager_pda, false),
        AccountMeta::new(destination_ata, false),
        AccountMeta::new(token_mint, false),
        AccountMeta::new_readonly(spl_token::ID, false),
    ],
);
```

**Program**:
```rust
ProgramInstruction::MintToken { amount_to_mint } => {
    Check::check_whitelist(payer_account)?;

    let pda_token_manager = next_account_info(accounts_iter)?;
    let dst_account = next_account_info(accounts_iter)?;
    let token_mint_account = next_account_info(accounts_iter)?;
    let token_program_account = next_account_info(accounts_iter)?;

    let seeds: &[&[u8]] = &[b"token_manager"];
    let (_, bump_seed) = Pubkey::find_program_address(seeds, program_id);
    let seeds_with_bump: &[&[u8]] = &[b"token_manager", &[bump_seed]];

    let mint_instruction = spl_instruction::mint_to(
        token_program_account.key,
        token_mint_account.key,
        dst_account.key,
        pda_token_manager.key,
        &[],
        amount_to_mint,
    )?;

    invoke_signed(
        &mint_instruction,
        &[
            token_mint_account.clone(),
            dst_account.clone(),
            pda_token_manager.clone(),
            token_program_account.clone(),
        ],
        &[seeds_with_bump],
    )?;
}
```

---

## 附：Wallet的两种加载方式

### 从json加载

```rust
use solana_sdk::signer::keypair::Keypair;
use solana_sdk::signature::Signer;
use std::fs;
use serde_json;

fn main() {
    let wallet_string = fs::read_to_string("~/.config/solana/dev.json").unwrap();
    let keypair_bytes: Vec<u8> = serde_json::from_str(&wallet_string).unwrap();
    let wallet = Keypair::try_from(&keypair_bytes[..]).unwrap();
}
```

### 直接从数组加载

```rust
use solana_sdk::{
    commitment_config::CommitmentConfig,
    instruction::{Instruction,AccountMeta},
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
    
    let payer = Keypair::try_from(&[][..])
    .unwrap();
```
