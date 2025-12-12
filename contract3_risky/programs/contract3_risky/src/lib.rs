use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer, CloseAccount};
use anchor_spl::associated_token::AssociatedToken;

// DECLARE ID: Use the ID for your Risky One Program
declare_id!("33hVzxEiiWXn43ES3tWSE4kfjLJ6BtmFNU5ZCNtNjeaw"); 

// --- 1. DATA STRUCT DEFINITION (MUST BE FIRST) ---

#[account]
pub struct GoalAccountHighRisk {
    pub user_key: Pubkey,
    pub stake_mint: Pubkey,
    pub staked_amount: u64,
    pub goal_end_timestamp: i64,
    pub is_successful: bool,
    pub claimed: bool, // Track if the principal has been claimed or forfeited
    pub bump: u8,
}

// Implement LEN for rent calculation
impl GoalAccountHighRisk {
    // 8 bytes for Anchor's discriminator is added automatically
    // 32 (user_key) + 32 (stake_mint) + 8 (staked_amount) + 8 (end_ts) + 1 (bool success) + 1 (bool claimed) + 1 (bump)
    pub const LEN: usize = 32 + 32 + 8 + 8 + 1 + 1 + 1; 
}


// --- 2. PROGRAM LOGIC ---

#[program]
pub mod risky_one_program {
    use super::*;

    // 1. Instruction to create the goal, called via CPI from the INITIAL router
    pub fn create_goal_high_risk(
        ctx: Context<CreateGoalHighRisk>,
        stake_amount: u64,
        goal_end_timestamp: i64,
    ) -> Result<()> {
        let goal = &mut ctx.accounts.risky_one_goal;

        // 1. Transfer tokens from the user to the PDA's ATA (the vault)
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_ata.to_account_info(),
            to: ctx.accounts.pda_ata.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, stake_amount)?;

        // 2. Initialize GoalAccount state
        goal.user_key = ctx.accounts.user.key();
        goal.stake_mint = ctx.accounts.stake_mint.key(); 
        goal.staked_amount = stake_amount;
        goal.goal_end_timestamp = goal_end_timestamp;
        goal.is_successful = false;
        goal.claimed = false;
        // Corrected: Access the bump directly by its PDA name
        // Corrected: Directly dereference the bump field
goal.bump = ctx.bumps.risky_one_goal;
        msg!("High-Risk Goal Created. Lock until: {}", goal_end_timestamp);
        Ok(())
    }

    // 2. Instruction to resolve the goal status
    pub fn resolve_goal_high_risk(ctx: Context<ResolveGoalHighRisk>, is_success: bool) -> Result<()> {
        let goal = &mut ctx.accounts.risky_one_goal;
        let clock = Clock::get()?;

        require!(clock.unix_timestamp >= goal.goal_end_timestamp, ErrorCode::GoalNotExpired);
        require!(!goal.claimed, ErrorCode::GoalAlreadyResolved); 
        
        goal.is_successful = is_success;

        if is_success {
            msg!("Goal Succeeded! Principal is claimable by the user.");
        } else {
            // FAILURE: Transfer the stake to the failure pool immediately
            let seeds = &[
                b"risky_goal".as_ref(),
                goal.user_key.as_ref(),
                goal.stake_mint.as_ref(),
                &[goal.bump],
            ];
            let signer = &[&seeds[..]];

            let cpi_accounts = Transfer {
                from: ctx.accounts.pda_ata.to_account_info(),
                to: ctx.accounts.failure_pool_ata.to_account_info(), 
                authority: goal.to_account_info(),
            };
            let cpi_ctx = CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(), 
                cpi_accounts, 
                signer
            );
            token::transfer(cpi_ctx, goal.staked_amount)?;
            
            goal.claimed = true; // Mark as claimed/forfeited
            msg!("Goal Failed. Full principal stake transferred to failure pool.");
        }

        Ok(())
    }

    // 3. Instruction for the user to claim their principal (only available on success)
    pub fn claim_principal(ctx: Context<ClaimPrincipal>) -> Result<()> {
        let goal = &mut ctx.accounts.risky_one_goal;
        
        require!(goal.is_successful, ErrorCode::GoalFailedForfeit);
        require!(!goal.claimed, ErrorCode::PrincipalAlreadyClaimed);

        // CPI to transfer principal back (requires PDA signing)
        let seeds = &[
            b"risky_goal".as_ref(),
            goal.user_key.as_ref(),
            goal.stake_mint.as_ref(),
            &[goal.bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.pda_ata.to_account_info(),
            to: ctx.accounts.user_ata.to_account_info(),
            authority: goal.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(), 
            cpi_accounts, 
            signer
        );
        token::transfer(cpi_ctx, goal.staked_amount)?;

        // Close the PDA Token Account (Vault)
        let cpi_accounts = CloseAccount {
            account: ctx.accounts.pda_ata.to_account_info(),
            destination: ctx.accounts.user.to_account_info(),
            authority: goal.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(), 
            cpi_accounts, 
            signer
        );
        token::close_account(cpi_ctx)?;

        // Mark goal as claimed and close the Goal Account
        goal.claimed = true;
        msg!("Principal claimed successfully.");
        Ok(())
    }
}


// --- 3. ACCOUNTS STRUCTS (MUST BE LAST) ---

#[derive(Accounts)]
#[instruction(stake_amount: u64, goal_end_timestamp: i64)]
pub struct CreateGoalHighRisk<'info> {
    #[account(mut)]
    pub user: Signer<'info>, 
    #[account(mut)]
    pub user_ata: Account<'info, TokenAccount>, 
    pub stake_mint: Account<'info, Mint>, 
    
    // The Goal PDA (creation logic)
    #[account(
        init, 
        seeds = [b"risky_goal", user.key().as_ref(), stake_mint.key().as_ref()], 
        bump, 
        payer = user, 
        space = 8 + GoalAccountHighRisk::LEN // FIXED: Syntax and size calculation
    )]
    pub risky_one_goal: Account<'info, GoalAccountHighRisk>, 
    
    // The PDA's token account (the vault)
    #[account(
        mut, 
        token::authority = risky_one_goal, 
        token::mint = stake_mint
    )]
    pub pda_ata: Account<'info, TokenAccount>, 

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
    
    pub associated_token_program: Program<'info, AssociatedToken>, 
}

#[derive(Accounts)]
#[instruction(is_success: bool)]
pub struct ResolveGoalHighRisk<'info> {
    // Authorized verifier
    #[account(signer)]
    /// CHECK: The verifier account is used only to authorize the instruction.
    pub verifier: AccountInfo<'info>, 
    
    // The Goal PDA (Authority over funds)
    #[account(mut, has_one = user_key)]
    pub risky_one_goal: Account<'info, GoalAccountHighRisk>,
    
    // The PDA Token Account (Vault) - source of funds for forfeiture
    #[account(
        mut,
        token::authority = risky_one_goal, 
        token::mint = risky_one_goal.stake_mint 
    )]
    pub pda_ata: Account<'info, TokenAccount>,

    // The destination for forfeited funds (Reward/Treasury Pool)
    #[account(mut)]
    pub failure_pool_ata: Account<'info, TokenAccount>, 
    
    /// CHECK: Public key of the goal owner
    pub user_key: AccountInfo<'info>, 
    
    pub token_program: Program<'info, Token>,
    pub clock: Sysvar<'info, Clock>,
}

#[derive(Accounts)]
pub struct ClaimPrincipal<'info> {
    #[account(mut)]
    pub user: Signer<'info>, 
    
    // The Goal PDA (Authority)
    #[account(
        mut, 
        has_one = user_key, 
        close = user, // Close the goal account and return rent SOL to user
        seeds = [b"risky_goal", user.key().as_ref(), risky_one_goal.stake_mint.as_ref()],
        bump = risky_one_goal.bump
    )]
    pub risky_one_goal: Account<'info, GoalAccountHighRisk>,
    
    /// CHECK: Account used to check has_one constraint
    pub user_key: AccountInfo<'info>,
    
    // The PDA Token Account (Vault) - source of funds
    #[account(
        mut, 
        token::authority = risky_one_goal, 
        token::mint = risky_one_goal.stake_mint,
        close = user // Close the vault and return its rent SOL to the user
    )]
    pub pda_ata: Account<'info, TokenAccount>, 
    
    // The User's Token Account - destination for funds
    #[account(
        mut,
        token::mint = risky_one_goal.stake_mint,
        token::authority = user, 
    )]
    pub user_ata: Account<'info, TokenAccount>, 
    
    pub token_program: Program<'info, Token>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Goal deadline has not yet been reached.")]
    GoalNotExpired,
    #[msg("Goal has already been resolved.")]
    GoalAlreadyResolved,
    #[msg("Goal failed. Principal is forfeited and cannot be claimed.")]
    GoalFailedForfeit,
    #[msg("Principal has already been claimed for this goal.")]
    PrincipalAlreadyClaimed,
}