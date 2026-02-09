use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

declare_id!("SlotBot1111111111111111111111111111111111");

#[program]
pub mod slot_bot {
    use super::*;

    #[derive(Accounts)]
    pub struct MintAgentNft<'info> {
        #[account(init, payer = user, space = 8 + 8)]
        pub agent: Account<'info, Agent>,
        #[account(mut)]
        pub user: Signer<'info>,
        pub system_program: Program<'info, System>,
        // Add Metaplex/Mint accounts here for NFT
    }

    pub fn mint_agent_nft(ctx: Context<MintAgentNft>, level: u8) -> Result<()> {
        let agent = &mut ctx.accounts.agent;
        agent.level = level;
        // Mint NFT logic with Metaplex
        Ok(())
    }

    // More functions for upgrading, etc.
}

#[account]
pub struct Agent {
    pub level: u8,
    // Other fields: owner, abilities, etc.
}

// Error codes, etc.