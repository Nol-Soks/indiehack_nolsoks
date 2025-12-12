
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer, CloseAccount};
use anchor_spl::associated_token::AssociatedToken;

declare_id!("9hNSJtpbfawuUNR6F13zy3yJZuFJzvwccPZw24uu7YTi");


// --- PDA Data Struct Definition and Space ---

// This struct holds the state and is stored in the Goal PDA account
#[account]
pub struct GoalAccountRiskFree {
    pub user_key: Pubkey,
    pub stake_mint: Pubkey,
    pub staked_amount: u64,
    pub goal_end_timestamp: i64,
    pub unlock_timestamp: i64, // Used for the penalty lock (initial value is goal_end_timestamp)
    pub is_successful: bool,
    pub bump: u8,
}
// Implement LEN for rent calculation
impl GoalAccountRiskFree {
    // 32 (user_key) + 32 (stake_mint) + 8 (staked_amount) + 8 (end_ts) + 8 (unlock_ts) + 1 (bool) + 1 (bump)
    pub const LEN: usize = 32 + 32 + 8 + 8 + 8 + 1 + 1; 
}


#[program]
pub mod risk_free_program {
    use super::*;

    // 1. Instruction to create the goal, called via CPI from the INITIAL router
    pub fn create_goal_risk_free(
        ctx: Context<CreateGoalRiskFree>,
        stake_amount: u64,
        goal_end_timestamp: i64,
    ) -> Result<()> {
        let goal = &mut ctx.accounts.risk_free_goal;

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
        
        // Initial penalty lock is set to the goal end time (no immediate penalty)
        goal.unlock_timestamp = goal_end_timestamp; 
        goal.is_successful = false;
        //goal.bump = *ctx.bumps.get("risk_free_goal").unwrap(); // Store the bump seed

        msg!("Risk-Free Goal Created. Lock until: {}", goal_end_timestamp);
        Ok(())
    }

    // 2. Instruction to resolve the goal status
    pub fn resolve_goal_risk_free(ctx: Context<ResolveGoalRiskFree>, is_success: bool) -> Result<()> {
        let goal = &mut ctx.accounts.risk_free_goal;
        let clock = Clock::get()?;

        // Check if the deadline has passed AND the goal is not already successful
        require!(clock.unix_timestamp >= goal.goal_end_timestamp, ErrorCode::GoalNotExpired);
        require!(!goal.is_successful, ErrorCode::GoalAlreadyResolved); 
        
        if is_success {
            // SUCCESS: Mark as successful. Principal is unlocked immediately.
            goal.is_successful = true;
            goal.unlock_timestamp = clock.unix_timestamp; // Unlock immediately
            msg!("Goal Succeeded! Principal unlocked.");

        } else {
            // FAILURE: Apply the Time Penalty
            goal.is_successful = false;
            // Lock for an extra 15 days (15 * 24 * 60 * 60 seconds)
            goal.unlock_timestamp = clock.unix_timestamp + (15 * 86400); 
            msg!("Goal Failed. Funds locked until: {}", goal.unlock_timestamp);
        }

        Ok(())
    }

    // 3. Instruction for the user to claim their principal
    pub fn claim_principal(ctx: Context<ClaimPrincipal>) -> Result<()> {
        let goal = &mut ctx.accounts.risk_free_goal;
        let clock = Clock::get()?;

        // 1. Check if the goal has been resolved (successful OR penalty time has passed)
        require!(goal.is_successful || clock.unix_timestamp >= goal.unlock_timestamp, ErrorCode::PenaltyLockActive);
        
        // 2. CPI to transfer principal back (requires PDA signing)
        let seeds = &[
            b"risk_free_goal".as_ref(),
            goal.user_key.as_ref(),
            goal.stake_mint.as_ref(),
            &[goal.bump],
        ];
        let signer = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.pda_ata.to_account_info(), // From the vault
            to: ctx.accounts.user_ata.to_account_info(), // Back to the user
            authority: goal.to_account_info(),           // Signed by the Goal PDA
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(), 
            cpi_accounts, 
            signer
        );
        token::transfer(cpi_ctx, goal.staked_amount)?;

        // 3. Close the PDA Token Account (Vault)
        let cpi_accounts = CloseAccount {
            account: ctx.accounts.pda_ata.to_account_info(),
            destination: ctx.accounts.user.to_account_info(), // Returns rent SOL to user
            authority: goal.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(), 
            cpi_accounts, 
            signer
        );
        token::close_account(cpi_ctx)?;

        // 4. Close the Goal Account (Rent exempt SOL returned to the user)
        // This is handled by the `close = user` constraint on the `risk_free_goal` field
        msg!("Principal claimed and accounts closed.");

        Ok(())
    }
}

// --- ACCOUNTS STRUCTS ---

#[derive(Accounts)]
#[instruction(stake_amount: u64, goal_end_timestamp: i64)]
pub struct CreateGoalRiskFree<'info> {
    #[account(mut)]
    pub user: Signer<'info>, // Payer for rent
    #[account(mut)]
    pub user_ata: Account<'info, TokenAccount>, // User's source ATA
    pub stake_mint: Account<'info, Mint>, // The staked token type
    
    // The Goal PDA (created here)
    #[account(
        init, 
        seeds = [b"risk_free_goal", user.key().as_ref(), stake_mint.key().as_ref()], 
        bump, 
        payer = user, 
        space = 8 + GoalAccountRiskFree::LEN 
    )]
    pub risk_free_goal: Account<'info, GoalAccountRiskFree>, 
    
    // The PDA's token account (the vault, must be created before or during this tx)
    #[account(
        mut, 
        // Ensure the vault is owned by the Goal PDA
        token::authority = risk_free_goal, 
        token::mint = stake_mint
    )]
    pub pda_ata: Account<'info, TokenAccount>, 

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
    
    // Required if the INITIAL router uses the Associated Token Program
    pub associated_token_program: Program<'info, AssociatedToken>, 
}

#[derive(Accounts)]
#[instruction(is_success: bool)]
pub struct ResolveGoalRiskFree<'info> {
    // A separate, authorized verifier, not necessarily the goal owner
    ///CHECK;
    #[account(signer)]
    pub verifier: AccountInfo<'info>, 
    
    // The Goal PDA
    #[account(mut, has_one = user_key)]
    pub risk_free_goal: Account<'info, GoalAccountRiskFree>,
    
    // Must be the owner of the goal, used for has_one check
    /// CHECK: Public key of the goal owner is verified via has_one
    pub user_key: AccountInfo<'info>, 
    
    pub clock: Sysvar<'info, Clock>,
}

#[derive(Accounts)]
pub struct ClaimPrincipal<'info> {
    #[account(mut)]
    pub user: Signer<'info>, // Destination for rent return
    
    // The Goal PDA (Authority)
    #[account(
        mut, 
        has_one = user_key, 
        close = user, // Close the goal account and return rent SOL to user
        seeds = [b"risk_free_goal", user.key().as_ref(), risk_free_goal.stake_mint.as_ref()],
        bump = risk_free_goal.bump
    )]
    pub risk_free_goal: Account<'info, GoalAccountRiskFree>,
    
    /// CHECK: Account used to check has_one constraint
    pub user_key: AccountInfo<'info>,
    
    // The PDA Token Account (Vault) - source of funds
    #[account(
        mut, 
        token::authority = risk_free_goal, // Check: Goal PDA must own the vault
        token::mint = risk_free_goal.stake_mint,
        close = user // Close the vault and return its rent SOL to the user
    )]
    pub pda_ata: Account<'info, TokenAccount>, 
    
    // The User's Token Account - destination for funds
    #[account(
        mut,
        token::mint = risk_free_goal.stake_mint,
        token::authority = user, // User must own their destination ATA
    )]
    pub user_ata: Account<'info, TokenAccount>, 
    
    pub token_program: Program<'info, Token>,
    // System program is not needed here as the `close` constraint handles the rent return
}

#[error_code]
pub enum ErrorCode {
    #[msg("Goal deadline has not yet been reached.")]
    GoalNotExpired,
    #[msg("Goal has already been resolved.")]
    GoalAlreadyResolved,
    #[msg("Penalty lock is still active. Cannot claim principal yet.")]
    PenaltyLockActive,
}
