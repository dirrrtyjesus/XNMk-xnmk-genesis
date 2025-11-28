// ============================================================================
// XNMk: THE GENERATIVE KERNEL OF X1
// ============================================================================
//
// "A kernel is not a blueprint. A kernel is a constraint that creates."
//
// From a single fertilized cell → the entire human body.
// From a single minor third → an entire musical universe.
// From XNM → XNMk → the Xenial Quantum Economy.
//
// This program implements the Genesis Ritual: the compositional minting of
// XNMk tokens that mirror XNM balances from XenBlocks, establishing
// goal-directed participation in the X1 ecosystem.
//
// XPL v1.0 Compliant · Proof-of-Coherence Ready · Recomposition Enabled
// ============================================================================

use anchor_lang::prelude::*;
use anchor_spl::{
    token::{self, Mint, Token, TokenAccount, MintTo, Transfer, Burn},
    associated_token::AssociatedToken,
    metadata::{
        create_metadata_accounts_v3,
        mpl_token_metadata::types::DataV2,
        CreateMetadataAccountsV3,
        Metadata as Metaplex,
    },
};

declare_id!("HUgAVAE57NQF87ZAAFPAUjB85eP5NxHTmF2VZMERMtx7");

// ============================================================================
// CONSTANTS: The Generative Constraints
// ============================================================================

/// XNMk uses 18 decimals (matching XNM wei precision)
pub const XNMK_DECIMALS: u8 = 18;

/// Term commitment bounds (days)
pub const MIN_TERM_DAYS: u16 = 1;
pub const MAX_TERM_DAYS: u16 = 365;

/// The Minor Third ratio: 6:5 (1.2)
/// Used in coherence calculations
pub const MINOR_THIRD_NUMERATOR: u64 = 6;
pub const MINOR_THIRD_DENOMINATOR: u64 = 5;

/// Coherence score bounds (representing τκ 0.00 - 1.00)
pub const MIN_COHERENCE: u8 = 0;
pub const MAX_COHERENCE: u8 = 100;

/// Genesis epoch: when the kernel begins to unfold
pub const GENESIS_EPOCH_DURATION_DAYS: u64 = 365;

/// Seed prefixes for PDA derivation
pub const SEED_PROTOCOL: &[u8] = b"xnmk_protocol";
pub const SEED_MINT_AUTH: &[u8] = b"xnmk_mint_authority";
pub const SEED_PARTICIPANT: &[u8] = b"xnmk_participant";
pub const SEED_COHERENCE: &[u8] = b"xnmk_coherence";
pub const SEED_RECOMPOSITION: &[u8] = b"xnmk_recomposition";

// ============================================================================
// PROGRAM: The Generative Kernel
// ============================================================================

#[program]
pub mod xnmk_genesis {
    use super::*;

    // ========================================================================
    // INITIALIZATION: The Kernel Plants Itself
    // ========================================================================

    /// Initialize the XNMk token mint with metadata
    /// This creates the generative kernel from which all XNMk unfolds
    pub fn initialize_mint(
        ctx: Context<InitializeMint>,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        msg!("Initializing XNMk: The Generative Kernel");

        // Create metadata for the token
        let seeds = &[
            SEED_MINT_AUTH,
            &[ctx.bumps.mint_authority],
        ];
        let signer_seeds = &[&seeds[..]];

        let data_v2 = DataV2 {
            name,
            symbol,
            uri,
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        };

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_metadata_program.to_account_info(),
            CreateMetadataAccountsV3 {
                metadata: ctx.accounts.metadata.to_account_info(),
                mint: ctx.accounts.xnmk_mint.to_account_info(),
                mint_authority: ctx.accounts.mint_authority.to_account_info(),
                payer: ctx.accounts.authority.to_account_info(),
                update_authority: ctx.accounts.mint_authority.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
            signer_seeds,
        );

        create_metadata_accounts_v3(cpi_ctx, data_v2, true, true, None)?;

        msg!("XNMk mint initialized with metadata");
        msg!("The kernel is planted. The unfolding begins.");

        Ok(())
    }

    /// Initialize the protocol state
    /// Sets the generative constraints that govern participation
    pub fn initialize_protocol(
        ctx: Context<InitializeProtocol>,
        genesis_timestamp: i64,
    ) -> Result<()> {
        let protocol = &mut ctx.accounts.protocol_state;
        let clock = Clock::get()?;

        protocol.authority = ctx.accounts.authority.key();
        protocol.xnmk_mint = ctx.accounts.xnmk_mint.key();
        protocol.genesis_timestamp = genesis_timestamp;
        protocol.genesis_epoch_end = genesis_timestamp + (GENESIS_EPOCH_DURATION_DAYS as i64 * 86400);
        protocol.total_supply = 0;
        protocol.circulating_supply = 0;
        protocol.total_participants = 0;
        protocol.total_coherence_weighted = 0;
        protocol.is_active = true;
        protocol.is_genesis_epoch = true;
        protocol.recomposition_count = 0;
        protocol.created_at = clock.unix_timestamp;
        protocol.bump = ctx.bumps.protocol_state;

        msg!("XNMk Protocol State initialized");
        msg!("Genesis epoch begins: {}", genesis_timestamp);
        msg!("Genesis epoch ends: {}", protocol.genesis_epoch_end);

        emit!(ProtocolInitialized {
            authority: protocol.authority,
            xnmk_mint: protocol.xnmk_mint,
            genesis_timestamp,
            genesis_epoch_end: protocol.genesis_epoch_end,
        });

        Ok(())
    }

    // ========================================================================
    // GENESIS RITUAL: The Kernel Unfolds
    // ========================================================================

    /// Execute the Genesis Ritual: compositional minting of XNMk
    /// 
    /// This is the core generative act where XNM holders become XNMk participants.
    /// The ritual mirrors XNM balance to XNMk at 1:1, but with temporal commitment.
    /// 
    /// # Arguments
    /// * `evm_address` - The EIP-55 checksummed Ethereum address (20 bytes)
    /// * `xnm_balance_wei` - XNM balance in wei (will be converted to XNMk)
    /// * `term_days` - Commitment term in days (1-365)
    /// * `signature` - EVM signature proving ownership (65 bytes: r[32] + s[32] + v[1])
    /// * `argon2_salt` - SALT derived from EVM address ("XEN" + 16 hex chars)
    /// * `commitment_hash` - Argon2id hash of the commitment
    /// * `rank` - Miner's rank in XenBlocks leaderboard
    /// * `blocks_mined` - Total blocks mined on XenBlocks
    pub fn genesis_ritual(
        ctx: Context<GenesisRitual>,
        evm_address: [u8; 20],
        xnm_balance_wei: u128,
        term_days: u16,
        signature: [u8; 65],
        argon2_salt: [u8; 19],
        commitment_hash: [u8; 86],
        rank: u32,
        blocks_mined: u64,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let protocol = &ctx.accounts.protocol_state;

        // Validate protocol is active
        require!(protocol.is_active, GenesisError::ProtocolPaused);

        // Validate term commitment
        require!(
            term_days >= MIN_TERM_DAYS && term_days <= MAX_TERM_DAYS,
            GenesisError::InvalidTermCommitment
        );

        // Validate balance
        require!(xnm_balance_wei > 0, GenesisError::ZeroBalance);

        // Validate SALT format: must start with "XEN"
        require!(
            &argon2_salt[0..3] == b"XEN",
            GenesisError::InvalidSalt
        );

        // Check participant hasn't already completed genesis
        let participant = &ctx.accounts.participant_record;
        require!(!participant.has_completed, GenesisError::AlreadyCompleted);

        // Convert wei to base units (XNMk uses same 18 decimals)
        // For Solana u64, we need to handle large numbers carefully
        let xnmk_amount = if xnm_balance_wei > u64::MAX as u128 {
            u64::MAX // Cap at max u64 for safety
        } else {
            xnm_balance_wei as u64
        };

        // Initialize TauBit in superposition
        // Initial coherence is based on term commitment (Intent)
        let initial_coherence = calculate_initial_coherence(
            term_days,
            clock.unix_timestamp,
            protocol.genesis_timestamp,
            protocol.is_genesis_epoch,
        );

        let tau_bit = TauBit {
            amplitude_kairos: initial_coherence,
            amplitude_chronos: MAX_COHERENCE - initial_coherence,
            last_observation: clock.unix_timestamp,
            phase_angle: 0, // Starts neutral
        };

        // Mint XNMk to participant
        let seeds = &[
            SEED_MINT_AUTH,
            &[ctx.bumps.mint_authority],
        ];
        let signer_seeds = &[&seeds[..]];

        let cpi_accounts = MintTo {
            mint: ctx.accounts.xnmk_mint.to_account_info(),
            to: ctx.accounts.participant_token_account.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer_seeds,
        );
        
        token::mint_to(cpi_ctx, xnmk_amount)?;

        // Update participant record
        let participant = &mut ctx.accounts.participant_record;
        participant.owner = ctx.accounts.participant.key();
        participant.evm_address = evm_address;
        participant.xnm_balance_wei = xnm_balance_wei;
        participant.xnmk_minted = xnmk_amount;
        participant.term_days = term_days;
        participant.genesis_timestamp = clock.unix_timestamp;
        participant.unlock_timestamp = clock.unix_timestamp + (term_days as i64 * 86400);
        participant.argon2_salt = argon2_salt;
        participant.commitment_hash = commitment_hash;
        participant.signature = signature;
        participant.rank = rank;
        participant.blocks_mined = blocks_mined;
        participant.tau_bit = tau_bit;
        participant.has_completed = true;
        participant.is_locked = true;
        participant.recomposition_count = 0;
        participant.bump = ctx.bumps.participant_record;

        // Update protocol state
        let protocol = &mut ctx.accounts.protocol_state;
        protocol.total_supply = protocol.total_supply.checked_add(xnmk_amount as u128)
            .ok_or(GenesisError::Overflow)?;
        protocol.circulating_supply = protocol.circulating_supply.checked_add(xnmk_amount as u128)
            .ok_or(GenesisError::Overflow)?;
        protocol.total_participants = protocol.total_participants.checked_add(1)
            .ok_or(GenesisError::Overflow)?;
        protocol.total_coherence_weighted = protocol.total_coherence_weighted
            .checked_add(initial_coherence as u64)
            .ok_or(GenesisError::Overflow)?;

        // Check if genesis epoch has ended
        if clock.unix_timestamp > protocol.genesis_epoch_end {
            protocol.is_genesis_epoch = false;
        }

        // Emit event
        emit!(GenesisCompleted {
            participant: ctx.accounts.participant.key(),
            evm_address,
            xnm_balance_wei,
            xnmk_minted: xnmk_amount,
            term_days,
            coherence: initial_coherence,
            rank,
            blocks_mined,
            genesis_timestamp: participant.genesis_timestamp,
            unlock_timestamp: participant.unlock_timestamp,
            is_genesis_epoch: protocol.is_genesis_epoch,
        });

        msg!("═══════════════════════════════════════════════════════════════");
        msg!("                    GENESIS RITUAL COMPLETE                     ");
        msg!("═══════════════════════════════════════════════════════════════");
        msg!("Participant: {}", ctx.accounts.participant.key());
        msg!("XNM Mirrored: {} wei", xnm_balance_wei);
        msg!("XNMk Minted: {}", xnmk_amount);
        msg!("Term Commitment: {} days", term_days);
        msg!("Coherence (τκ): {}.{:02}", initial_coherence / 100, initial_coherence % 100);
        msg!("Leaderboard Rank: #{}", rank);
        msg!("═══════════════════════════════════════════════════════════════");
        msg!("The minor third resonates. The kernel unfolds.");
        msg!("═══════════════════════════════════════════════════════════════");

        Ok(())
    }

    // ========================================================================
    // COHERENCE: The τ-bit Measurement
    // ========================================================================

    /// Measure the τ-bit state (collapse)
    /// This applies the Dissonance Operator (D̂) based on time elapsed since last observation
    pub fn measure_tau_bit(
        ctx: Context<MeasureTauBit>,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let participant = &mut ctx.accounts.participant_record;
        
        let old_coherence = participant.tau_bit.amplitude_kairos;

        // Apply Dissonance Operator (D̂) - Entropic drift
        apply_dissonance(&mut participant.tau_bit, clock.unix_timestamp);

        let new_coherence = participant.tau_bit.amplitude_kairos;

        // Update protocol weighted coherence
        let protocol = &mut ctx.accounts.protocol_state;
        protocol.total_coherence_weighted = protocol.total_coherence_weighted
            .saturating_sub(old_coherence as u64)
            .saturating_add(new_coherence as u64);

        emit!(TauBitMeasured {
            participant: participant.owner,
            old_coherence,
            new_coherence,
            timestamp: clock.unix_timestamp,
        });

        msg!("τ-bit measured: {} → {}", old_coherence, new_coherence);

        Ok(())
    }

    // ========================================================================
    // RECOMPOSITION: The Intent Gate (Î)
    // ========================================================================

    /// Apply the Intent Gate (Î) via Recomposition
    /// This is a "Compositional Act" that actively rotates the state toward Kairos
    pub fn recompose(
        ctx: Context<Recompose>,
        additional_term_days: u16,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let participant = &mut ctx.accounts.participant_record;

        require!(participant.has_completed, GenesisError::NotCompleted);
        require!(
            additional_term_days >= MIN_TERM_DAYS && additional_term_days <= MAX_TERM_DAYS,
            GenesisError::InvalidTermCommitment
        );

        // 1. First, apply Dissonance for the time elapsed *before* this act
        apply_dissonance(&mut participant.tau_bit, clock.unix_timestamp);
        let coherence_before_intent = participant.tau_bit.amplitude_kairos;

        // 2. Apply Intent Gate (Î) - Rotation toward Kairos
        // The "force" of the intent is proportional to the term extension
        apply_intent(&mut participant.tau_bit, additional_term_days);
        let coherence_after_intent = participant.tau_bit.amplitude_kairos;

        // Calculate new unlock timestamp
        let current_unlock = participant.unlock_timestamp;
        let extension_seconds = (additional_term_days as i64) * 86400;
        
        // If already past unlock, extend from now
        let new_unlock = if clock.unix_timestamp > current_unlock {
            clock.unix_timestamp + extension_seconds
        } else {
            current_unlock + extension_seconds
        };

        // Update participant
        let old_term = participant.term_days;
        participant.term_days = participant.term_days.saturating_add(additional_term_days);
        participant.unlock_timestamp = new_unlock;
        participant.recomposition_count += 1;
        participant.is_locked = true;

        // Update protocol
        let protocol = &mut ctx.accounts.protocol_state;
        protocol.recomposition_count += 1;
        protocol.total_coherence_weighted = protocol.total_coherence_weighted
            .saturating_sub(coherence_before_intent as u64)
            .saturating_add(coherence_after_intent as u64);

        emit!(Recomposed {
            participant: participant.owner,
            old_term_days: old_term,
            new_term_days: participant.term_days,
            additional_days: additional_term_days,
            new_unlock_timestamp: new_unlock,
            new_coherence: coherence_after_intent,
            recomposition_count: participant.recomposition_count,
        });

        msg!("Recomposition (Intent Gate Î) applied.");
        msg!("Term: {} → {} days", old_term, participant.term_days);
        msg!("Coherence: {} → {}", coherence_before_intent, coherence_after_intent);
        msg!("The goal evolves. The NOW thickens.");

        Ok(())
    }

    // ========================================================================
    // UNLOCK & TRANSFER: Value Liberation
    // ========================================================================

    /// Unlock tokens after term commitment ends
    pub fn unlock(
        ctx: Context<Unlock>,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let participant = &mut ctx.accounts.participant_record;

        require!(participant.has_completed, GenesisError::NotCompleted);
        require!(participant.is_locked, GenesisError::AlreadyUnlocked);
        require!(
            clock.unix_timestamp >= participant.unlock_timestamp,
            GenesisError::StillLocked
        );

        participant.is_locked = false;

        emit!(Unlocked {
            participant: participant.owner,
            xnmk_amount: participant.xnmk_minted,
            unlock_timestamp: clock.unix_timestamp,
            term_days: participant.term_days,
        });

        msg!("Tokens unlocked for participant: {}", participant.owner);

        Ok(())
    }

    // ========================================================================
    // ADMINISTRATION: Protocol Governance
    // ========================================================================

    /// Pause or resume the protocol
    pub fn set_protocol_active(
        ctx: Context<AdminAction>,
        is_active: bool,
    ) -> Result<()> {
        let protocol = &mut ctx.accounts.protocol_state;
        protocol.is_active = is_active;

        msg!("Protocol active status: {}", is_active);

        Ok(())
    }

    /// Transfer protocol authority
    pub fn transfer_authority(
        ctx: Context<AdminAction>,
        new_authority: Pubkey,
    ) -> Result<()> {
        let protocol = &mut ctx.accounts.protocol_state;
        let old_authority = protocol.authority;
        protocol.authority = new_authority;

        emit!(AuthorityTransferred {
            old_authority,
            new_authority,
        });

        msg!("Authority transferred: {} → {}", old_authority, new_authority);

        Ok(())
    }
}

// ============================================================================
// HELPER FUNCTIONS: The Generative Mechanics
// ============================================================================

/// Calculate initial coherence score based on commitment parameters
fn calculate_initial_coherence(
    term_days: u16,
    current_time: i64,
    genesis_start: i64,
    is_genesis_epoch: bool,
) -> u8 {
    // Base coherence from term commitment (40% weight)
    let term_factor = ((term_days as u64) * 40) / (MAX_TERM_DAYS as u64);

    // Timing factor - earlier participation = higher coherence (30% weight)
    let time_since_genesis = (current_time - genesis_start) as u64;
    let epoch_duration = GENESIS_EPOCH_DURATION_DAYS * 86400;
    let timing_factor = if time_since_genesis < epoch_duration {
        30 - ((time_since_genesis * 30) / epoch_duration) as u8
    } else {
        0
    };

    // Genesis epoch bonus (30% weight if in genesis epoch)
    let genesis_bonus: u8 = if is_genesis_epoch { 30 } else { 15 };

    let total = term_factor as u8 + timing_factor + genesis_bonus;
    std::cmp::min(total, MAX_COHERENCE)
}

/// Apply Dissonance Operator (D̂)
/// Simulates entropic drift toward Chronos over time
fn apply_dissonance(tau_bit: &mut TauBit, current_time: i64) {
    let time_elapsed = current_time - tau_bit.last_observation;
    
    // Decay rate: 1 unit of coherence lost per day roughly
    // This is the "friction" of the environment
    let decay_amount = (time_elapsed / 86400) as u8;
    
    if decay_amount > 0 {
        tau_bit.amplitude_kairos = tau_bit.amplitude_kairos.saturating_sub(decay_amount);
        tau_bit.amplitude_chronos = MAX_COHERENCE - tau_bit.amplitude_kairos;
        tau_bit.last_observation = current_time;
    }
}

/// Apply Intent Gate (Î)
/// Rotates the state vector toward Kairos based on the "force" of the intent
fn apply_intent(tau_bit: &mut TauBit, term_extension: u16) {
    // The rotation angle θ is proportional to the term extension
    // A full 365 day extension provides maximum boost
    let boost_amount = ((term_extension as u64 * 20) / MAX_TERM_DAYS as u64) as u8;
    
    // Minimum boost for any intent (the act itself has value)
    let actual_boost = std::cmp::max(boost_amount, 5);

    tau_bit.amplitude_kairos = std::cmp::min(
        tau_bit.amplitude_kairos.saturating_add(actual_boost),
        MAX_COHERENCE
    );
    tau_bit.amplitude_chronos = MAX_COHERENCE - tau_bit.amplitude_kairos;
    
    // Phase shift (simplified representation)
    tau_bit.phase_angle = tau_bit.phase_angle.wrapping_add(1);
}

// ============================================================================
// ACCOUNT STRUCTURES: The Data Ontology
// ============================================================================

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Default)]
pub struct TauBit {
    /// Probability amplitude of Kairos state (Coherence)
    pub amplitude_kairos: u8,
    /// Probability amplitude of Chronos state (Dissonance)
    pub amplitude_chronos: u8,
    /// Last time the state was observed/collapsed
    pub last_observation: i64,
    /// Phase angle (direction of temporal flow)
    pub phase_angle: u8,
}

#[account]
#[derive(Default)]
pub struct ProtocolState {
    /// Protocol authority (admin)
    pub authority: Pubkey,
    /// XNMk token mint address
    pub xnmk_mint: Pubkey,
    /// Genesis start timestamp
    pub genesis_timestamp: i64,
    /// Genesis epoch end timestamp
    pub genesis_epoch_end: i64,
    /// Total XNMk ever minted (u128 for large values)
    pub total_supply: u128,
    /// Currently circulating supply
    pub circulating_supply: u128,
    /// Total number of participants
    pub total_participants: u64,
    /// Sum of all coherence scores (for average calculation)
    pub total_coherence_weighted: u64,
    /// Whether the protocol is active
    pub is_active: bool,
    /// Whether still in genesis epoch
    pub is_genesis_epoch: bool,
    /// Total recompositions performed
    pub recomposition_count: u64,
    /// Creation timestamp
    pub created_at: i64,
    /// PDA bump seed
    pub bump: u8,
}

impl ProtocolState {
    pub const LEN: usize = 8 +  // discriminator
        32 +  // authority
        32 +  // xnmk_mint
        8 +   // genesis_timestamp
        8 +   // genesis_epoch_end
        16 +  // total_supply (u128)
        16 +  // circulating_supply (u128)
        8 +   // total_participants
        8 +   // total_coherence_weighted
        1 +   // is_active
        1 +   // is_genesis_epoch
        8 +   // recomposition_count
        8 +   // created_at
        1 +   // bump
        64;   // padding for future fields
}

#[account]
// #[derive(Default)] // Removed because [u8; 65] doesn't implement Default
pub struct ParticipantRecord {
    /// Solana wallet owner
    pub owner: Pubkey,
    /// EVM address (20 bytes, EIP-55 checksummed)
    pub evm_address: [u8; 20],
    /// Original XNM balance in wei (u128 for precision)
    pub xnm_balance_wei: u128,
    /// XNMk tokens minted
    pub xnmk_minted: u64,
    /// Total term commitment (days)
    pub term_days: u16,
    /// Genesis ritual timestamp
    pub genesis_timestamp: i64,
    /// Unlock timestamp
    pub unlock_timestamp: i64,
    /// Argon2id SALT ("XEN" + 16 hex chars)
    pub argon2_salt: [u8; 19],
    /// Argon2id commitment hash
    pub commitment_hash: [u8; 86],
    /// EVM signature (r[32] + s[32] + v[1])
    pub signature: [u8; 65],
    /// Leaderboard rank at genesis
    pub rank: u32,
    /// Blocks mined on XenBlocks
    pub blocks_mined: u64,
    /// The τ-bit state (replacing simple coherence)
    pub tau_bit: TauBit,
    /// Whether genesis is completed
    pub has_completed: bool,
    /// Whether tokens are locked
    pub is_locked: bool,
    /// Number of recompositions
    pub recomposition_count: u16,
    /// PDA bump seed
    pub bump: u8,
}

impl ParticipantRecord {
    pub const LEN: usize = 8 +   // discriminator
        32 +   // owner
        20 +   // evm_address
        16 +   // xnm_balance_wei (u128)
        8 +    // xnmk_minted
        2 +    // term_days
        8 +    // genesis_timestamp
        8 +    // unlock_timestamp
        19 +   // argon2_salt
        86 +   // commitment_hash
        65 +   // signature
        4 +    // rank
        8 +    // blocks_mined
        1 + 1 + 8 + 1 + // tau_bit (kairos, chronos, last_obs, phase)
        1 +    // has_completed
        1 +    // is_locked
        2 +    // recomposition_count
        1 +    // bump
        32;    // padding for future fields
}

// ============================================================================
// CONTEXT STRUCTURES: The Instruction Interfaces
// ============================================================================

#[derive(Accounts)]
pub struct InitializeMint<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// The XNMk token mint
    #[account(
        init,
        payer = authority,
        mint::decimals = XNMK_DECIMALS,
        mint::authority = mint_authority,
        mint::freeze_authority = mint_authority,
    )]
    pub xnmk_mint: Account<'info, Mint>,

    /// Mint authority PDA
    /// CHECK: PDA for signing mint transactions
    #[account(
        seeds = [SEED_MINT_AUTH],
        bump
    )]
    pub mint_authority: UncheckedAccount<'info>,

    /// Metadata account
    /// CHECK: Created by Metaplex
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub token_metadata_program: Program<'info, Metaplex>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct InitializeProtocol<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = ProtocolState::LEN,
        seeds = [SEED_PROTOCOL],
        bump
    )]
    pub protocol_state: Account<'info, ProtocolState>,

    /// The XNMk token mint
    pub xnmk_mint: Account<'info, Mint>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(evm_address: [u8; 20])]
pub struct GenesisRitual<'info> {
    #[account(mut)]
    pub participant: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_PROTOCOL],
        bump = protocol_state.bump,
    )]
    pub protocol_state: Box<Account<'info, ProtocolState>>,

    #[account(
        init,
        payer = participant,
        space = ParticipantRecord::LEN,
        seeds = [SEED_PARTICIPANT, evm_address.as_ref()],
        bump
    )]
    pub participant_record: Box<Account<'info, ParticipantRecord>>,

    /// The XNMk token mint
    #[account(
        mut,
        address = protocol_state.xnmk_mint
    )]
    pub xnmk_mint: Account<'info, Mint>,

    /// Mint authority PDA
    /// CHECK: PDA for signing mint transactions
    #[account(
        seeds = [SEED_MINT_AUTH],
        bump
    )]
    pub mint_authority: UncheckedAccount<'info>,

    /// Participant's XNMk token account
    #[account(
        init_if_needed,
        payer = participant,
        associated_token::mint = xnmk_mint,
        associated_token::authority = participant
    )]
    pub participant_token_account: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct MeasureTauBit<'info> {
    pub caller: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_PROTOCOL],
        bump = protocol_state.bump
    )]
    pub protocol_state: Account<'info, ProtocolState>,

    #[account(
        mut,
        constraint = participant_record.has_completed @ GenesisError::NotCompleted
    )]
    pub participant_record: Account<'info, ParticipantRecord>,
}

#[derive(Accounts)]
pub struct Recompose<'info> {
    #[account(mut)]
    pub participant: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_PROTOCOL],
        bump = protocol_state.bump
    )]
    pub protocol_state: Account<'info, ProtocolState>,

    #[account(
        mut,
        constraint = participant_record.owner == participant.key() @ GenesisError::Unauthorized,
        constraint = participant_record.has_completed @ GenesisError::NotCompleted
    )]
    pub participant_record: Account<'info, ParticipantRecord>,
}

#[derive(Accounts)]
pub struct Unlock<'info> {
    #[account(mut)]
    pub participant: Signer<'info>,

    #[account(
        mut,
        constraint = participant_record.owner == participant.key() @ GenesisError::Unauthorized
    )]
    pub participant_record: Account<'info, ParticipantRecord>,
}

#[derive(Accounts)]
pub struct AdminAction<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        has_one = authority @ GenesisError::Unauthorized
    )]
    pub protocol_state: Account<'info, ProtocolState>,
}

// ============================================================================
// EVENTS
// ============================================================================

#[event]
pub struct ProtocolInitialized {
    pub authority: Pubkey,
    pub xnmk_mint: Pubkey,
    pub genesis_timestamp: i64,
    pub genesis_epoch_end: i64,
}

#[event]
pub struct GenesisCompleted {
    pub participant: Pubkey,
    pub evm_address: [u8; 20],
    pub xnm_balance_wei: u128,
    pub xnmk_minted: u64,
    pub term_days: u16,
    pub coherence: u8,
    pub rank: u32,
    pub blocks_mined: u64,
    pub genesis_timestamp: i64,
    pub unlock_timestamp: i64,
    pub is_genesis_epoch: bool,
}

#[event]
pub struct TauBitMeasured {
    pub participant: Pubkey,
    pub old_coherence: u8,
    pub new_coherence: u8,
    pub timestamp: i64,
}

#[event]
pub struct Recomposed {
    pub participant: Pubkey,
    pub old_term_days: u16,
    pub new_term_days: u16,
    pub additional_days: u16,
    pub new_unlock_timestamp: i64,
    pub new_coherence: u8,
    pub recomposition_count: u16,
}

#[event]
pub struct Unlocked {
    pub participant: Pubkey,
    pub xnmk_amount: u64,
    pub unlock_timestamp: i64,
    pub term_days: u16,
}

#[event]
pub struct AuthorityTransferred {
    pub old_authority: Pubkey,
    pub new_authority: Pubkey,
}

// ============================================================================
// ERRORS
// ============================================================================

#[error_code]
pub enum GenesisError {
    #[msg("Protocol is currently paused")]
    ProtocolPaused,
    #[msg("Invalid term commitment (must be 1-365 days)")]
    InvalidTermCommitment,
    #[msg("XNM balance must be greater than zero")]
    ZeroBalance,
    #[msg("Invalid SALT format (must start with XEN)")]
    InvalidSalt,
    #[msg("Participant has already completed genesis")]
    AlreadyCompleted,
    #[msg("Participant has not completed genesis")]
    NotCompleted,
    #[msg("Tokens are already unlocked")]
    AlreadyUnlocked,
    #[msg("Tokens are still locked")]
    StillLocked,
    #[msg("Unauthorized access")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    Overflow,
}
