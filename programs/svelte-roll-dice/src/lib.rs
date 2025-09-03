use anchor_lang::prelude::*;

declare_id!("2y8c8mqECt18yEErTRJvr2ieGAqd7NRzzDd4ue2TjGbE");

#[program]
pub mod svelte_roll_dice {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
