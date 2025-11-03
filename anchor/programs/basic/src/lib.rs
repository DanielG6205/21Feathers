use anchor_lang::prelude::*;
use anchor_lang::space::*;

declare_id!("JAVuBXeBZqXNtS73azhBDAoYaaAFfo4gWXoZe2e7Jf8H");

#[program]
pub mod basic {
    use super::*;

    pub fn initialize_config(
        ctx: Context<InitializeConfig>
    >) -> Result<()> {
        let black_jack = &mut ctx.accounts.black_jack;
        black_jack.bump = *ctx.bumps.get("black_jack").unwrap();
        black_jack.pot_bump = *ctx.bumps.get("pot_account").unwrap();
        black_jack.status = 0;
        black_jack.pot = 0;

        Ok(())
    }

    pub fn place_bet(
        tx: Context<PlaceBet>,
        amount: u64
    ) -> Result<()> {
        let bettor = &ctx.accounts.bettor;
        let pot_account = &ctx.accounts.pot_account;

        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &bettor.key(),
            &pot_account.key(),
            amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                bettor.to_account_info(),
                pot_account.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;
        msg!("Bet placed: {} lamports", amount);
        Ok(())
    }

    pub fn claim_reward(ctx: Context<ClaimReward>, reward: u64) -> Result<()> {
        let black_jack = &mut ctx.accounts.black_jack;
        let bettor = &ctx.accounts.bettor;
        let pot_account = &ctx.accounts.pot_account;
        let system_program = &ctx.accounts.system_program;

        require!(black_jack.status == 1, CustomError::NotWinner);
        require!(reward <= black_jack.pot, CustomError::InsufficientPot);

        // Construct the seeds for PDA signing
        let seeds = &[
            b"pot",
            black_jack.key().as_ref(),
            &[black_jack.pot_bump],
        ];
        let signer = &[&seeds[..]];

        // Create system transfer instruction
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &pot_account.key(),
            &bettor.key(),
            reward,
        );

        // Invoke transfer signed by PDA
        anchor_lang::solana_program::program::invoke_signed(
            &ix,
            &[
                pot_account.to_account_info(),
                bettor.to_account_info(),
                system_program.to_account_info(),
            ],
            signer,
        )?;

        black_jack.pot -= reward;
        black_jack.status = 0;
        msg!("PDA sent {} lamports to {}", reward, bettor.key());
        Ok(())
    }
}

#[derive(Accounts)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub bettor: Signer<'info>,

    #[account(mut)]
    pub black_jack: Account<'info, BlackJack>,

    #[account(
        mut,
        seeds = [b"pot", black_jack.key().as_ref()],
        bump = black_jack.pot_bump
    )]
    pub pot_account: SystemAccount<'info>,


    pub system_program: Program<'info, System>,

}

#[derive(Accounts)]
pub struct ClaimReward<'info> {
    #[account(mut)]
    pub bettor: Signer<'info>,

    #[account(mut)]
    pub black_jack: Account<'info, BlackJack>,

    #[account(
        mut,
        seeds = [b"pot", black_jack.key().as_ref()],
        bump = black_jack.pot_bump
    )]
    pub pot_account: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeConfig<'info>{
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init, 
        payer = payer,
        space = 8 + BlackJack::INIT_SPACE,
        seeds = [b"black_jack".as_ref()],
        bump
    )]
    pub black_jack: Account<'info, BlackJack>,

    #[account( 
        init, 
        payer = payer, 
        seeds = [b"pot", black_jack.key().as_ref()],
        bump, 
        space  = 0
    )]
    pub pot_account: SystemAccount<'info>,

    pub system_program: Program<'info, System>, 
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum GameStatus {
    Initialized,
    InProgress,
    PlayerWin,
    DealerWin,
    Draw,
}

#[account]
#[derive(InitSpace)]
pub struct BlackJack {
    pub bump: u8,
    pub pot_bump: u8,
    pub status: GameStatus, // 0 = win, 1 = loss
    pub pot: u64    
}

#[error_code]
pub enum CustomError {
    #[msg("Player did not win, cannot claim reward.")]
    NotWinner,
    #[msg("Not enough lamports in the pot.")]
    InsufficientPot,
}
