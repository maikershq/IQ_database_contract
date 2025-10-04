use anchor_lang::prelude::*;
use anchor_lang::solana_program::keccak;

declare_id!("7Vk5JJDxUBAaaAkpYQpWYCZNz4SVPm3mJFSxrBzTQuAX");

#[program]
pub mod iq_database {
    use super::*;

    pub fn initialize_root(ctx: Context<InitializeRoot>) -> Result<()> {
        let root = &mut ctx.accounts.root_pda;
        root.creator = ctx.accounts.signer.key();
        root.database_id = generate_database_id(&ctx.accounts.signer.key())?;
        root.tables_catalog_address = String::new();
        root.authorized_users = vec![ctx.accounts.signer.key()];
        Ok(())
    }

    pub fn update_root(
        ctx: Context<UpdateRoot>,
        tables_catalog_address: Option<String>,
        authorized_users: Option<Vec<Pubkey>>,
    ) -> Result<()> {
        let root = &mut ctx.accounts.root_pda;

        if let Some(catalog) = tables_catalog_address {
            require!(catalog.len() <= 88, ErrorCode::CatalogAddressTooLong);
            root.tables_catalog_address = catalog;
        }

        if let Some(users) = authorized_users {
            require!(users.len() <= 10, ErrorCode::TooManyAuthorizedUsers);
            root.authorized_users = users;
        }
        Ok(())
    }

    pub fn create_table(
        ctx: Context<CreateTable>,
        database_id: u64,
        table_name: String,
    ) -> Result<()> {
        let root = &ctx.accounts.root_pda;

        require!(
            root.authorized_users.contains(&ctx.accounts.signer.key()),
            ErrorCode::Unauthorized
        );
        ctx.accounts.table_pda.bump = ctx.bumps.table_pda;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeRoot<'info> {
    #[account(
        init,
        payer = signer,
        space = 8 + RootPda::INIT_SPACE,
        seeds = [
            b"root",
            crate::ID.as_ref(),
            signer.key().as_ref()
        ],
        bump
    )]
    pub root_pda: Account<'info, RootPda>,

    #[account(mut)]
    pub signer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateRoot<'info> {
    #[account(
        mut,
        seeds = [
            b"root",
            crate::ID.as_ref(),
            root_pda.creator.as_ref()  // make this creator not signer
        ],
        bump,
        constraint = root_pda.authorized_users.contains(&signer.key()) @ ErrorCode::Unauthorized
    )]
    pub root_pda: Account<'info, RootPda>,

    pub signer: Signer<'info>,
}

#[derive(Accounts)]
#[instruction(database_id: u64, table_name: String)]
pub struct CreateTable<'info> {
    #[account(
        init,
        payer = signer,
       space = 8 + TablePda::INIT_SPACE,
        seeds = [
            b"table",
            crate::ID.as_ref(),
            database_id.to_le_bytes().as_ref(),
            &keccak::hash(table_name.as_bytes()).to_bytes()[..32] // 32byte hash
        ],
        bump
    )]
    pub table_pda: Account<'info, TablePda>,

    #[account(
        seeds = [
            b"root",
            crate::ID.as_ref(),
            root_pda.creator.as_ref()
        ],
        bump,
        constraint = root_pda.database_id == database_id @ ErrorCode::InvalidDatabaseId
    )]
    pub root_pda: Account<'info, RootPda>,

    #[account(mut)]
    pub signer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct RootPda {
    pub creator: Pubkey,
    pub database_id: u64,
    #[max_len(88)]
    pub tables_catalog_address: String,
    #[max_len(10)]
    pub authorized_users: Vec<Pubkey>,
}

#[account]
#[derive(InitSpace)]
pub struct TablePda {
    pub bump: u8,
}

fn generate_database_id(creator: &Pubkey) -> Result<u64> {
    let clock = Clock::get()?;

    let hash = keccak::hashv(&[
        creator.as_ref(),
        &clock.unix_timestamp.to_le_bytes(),
        &clock.slot.to_le_bytes(),
    ]);

    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&hash.to_bytes()[..8]);
    Ok(u64::from_le_bytes(bytes))
}

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized: Signer not in authorized users list")]
    Unauthorized,
    #[msg("Invalid database ID")]
    InvalidDatabaseId,
    #[msg("Catalog address exceeds 88 characters")]
    CatalogAddressTooLong,
    #[msg("Too many authorized users (max 10)")]
    TooManyAuthorizedUsers,
}