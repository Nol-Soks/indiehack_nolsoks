use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use anchor_spl::associated_token::AssociatedToken;
use risk_free_program::program::RiskFreeProgram;
use risky_one_program::program::RiskyOneProgram;


declare_id!("8FYpMy5djxnmgd1rVpnJibZ1hEkZtoac5uWFGzQa13fL");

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
    pub claimed: bool, // Track if the principal has been claimed or forfeited
    pub bump: u8,
}

// Implement LEN for rent calculation
impl GoalAccountRiskFree {
    // 32 (user_key) + 32 (stake_mint) + 8 (staked_amount) + 8 (end_ts) + 8 (unlock_ts) + 1 (bool) + 1 (claimed) + 1 (bump)
    pub const LEN: usize = 32 + 32 + 8 + 8 + 8 + 1 + 1 + 1; 
}

#[program]
pub mod initial_program {
    use super::*;

    pub fn route_create_goal(
        ctx: Context<RouteCreateGoal>,
        risk_tier: RiskTier,
        stake_amount: u64,
        goal_duration_days: u16,
    ) -> Result<()> {
        let goal_end_timestamp = Clock::get()?.unix_timestamp + (goal_duration_days as i64 * 24 * 60 * 60);

        match risk_tier {
            RiskTier::RiskFree => {
                let cpi_program = ctx.accounts.risk_free_program.to_account_info();
                let cpi_accounts = risk_free_program::cpi::accounts::CreateGoalRiskFree {
                    user: ctx.accounts.user.to_account_info(),
                    user_ata: ctx.accounts.user_ata.to_account_info(),
                    stake_mint: ctx.accounts.stake_mint.to_account_info(),
                    risk_free_goal: ctx.accounts.risk_free_goal.to_account_info(), 
                    pda_ata: ctx.accounts.risk_free_pda_ata.to_account_info(),
                    token_program: ctx.accounts.token_program.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                    associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
                };
                
                let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
                
                risk_free_program::cpi::create_goal_risk_free(
                    cpi_ctx,
                    stake_amount,
                    goal_end_timestamp,
                )?;
            }
            RiskTier::HighRisk => {
                let cpi_program = ctx.accounts.risky_one_program.to_account_info();
                let cpi_accounts = risky_one_program::cpi::accounts::CreateGoalHighRisk {
                    user: ctx.accounts.user.to_account_info(),
                    user_ata: ctx.accounts.user_ata.to_account_info(),
                    stake_mint: ctx.accounts.stake_mint.to_account_info(),
                    risky_one_goal: ctx.accounts.risky_one_goal.to_account_info(),
                    pda_ata: ctx.accounts.risky_one_pda_ata.to_account_info(),
                    token_program: ctx.accounts.token_program.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                    associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
                };
                
                let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
                
                risky_one_program::cpi::create_goal_high_risk(
                    cpi_ctx,
                    stake_amount,
                    goal_end_timestamp,
                )?;
            }
        }

        Ok(())
    }
}

// --- ACCOUNTS STRUCT ---

#[derive(Accounts)]
#[instruction(risk_tier: RiskTier, stake_amount: u64, goal_duration_days: u16)]
pub struct RouteCreateGoal<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub user_ata: Account<'info, TokenAccount>,

    pub stake_mint: Account<'info, Mint>,

    // CPI Target Programs
    /// CHECK: Program ID for Risk Free
    pub risk_free_program: Program<'info, RiskFreeProgram>,
    /// CHECK: Program ID for Risky One
    pub risky_one_program: Program<'info, RiskyOneProgram>,

    // CPI Supporting Program
    pub associated_token_program: Program<'info, AssociatedToken>, // NEW: Required for ATA creation CPI

    // --- PDA ACCOUNTS (Target Goal Metadata) ---
    
    // 1. Risk Free Goal PDA (Target 1)
    #[account(
        init,
        seeds = [b"risk_free_goal", user.key().as_ref(), stake_mint.key().as_ref()],
        bump,
        payer = user,
        space = 8 + GoalAccountRiskFree::LEN
    )]
    pub risk_free_goal: Account<'info, GoalAccountRiskFree>,
    
    // 2. Risky One Goal PDA (Target 2)
    #[account(
        init,
        seeds = [b"risky_goal", user.key().as_ref(), stake_mint.key().as_ref()],
        bump,
        payer = user,
        space = 8 + GoalAccountRiskFree::LEN
    )]
    pub risky_one_goal: Account<'info, GoalAccountRiskFree>,

    // --- PDA TOKEN ACCOUNTS (The Vaults) ---
    
    // 1. Risk Free PDA Token Account (Vault 1)
    #[account(mut)]
    pub risk_free_pda_ata: Account<'info, TokenAccount>,

    // 2. Risky One PDA Token Account (Vault 2)
    #[account(mut)]
    pub risky_one_pda_ata: Account<'info, TokenAccount>,

    // --- Other necessary programs ---
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

// --- ENUMS ---

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub enum RiskTier {
    RiskFree,
    HighRisk,
}

// --- ERROR CODES ---

#[error_code]
pub enum ErrorCode {
    #[msg("Goal deadline has not yet been reached.")]
    GoalNotExpired,
    #[msg("Goal has already been resolved.")]
    GoalAlreadyResolved,
    #[msg("Penalty lock is still active. Cannot claim principal yet.")]
    PenaltyLockActive,
}
