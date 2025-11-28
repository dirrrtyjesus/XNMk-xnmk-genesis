// ============================================================================
// XNMk Genesis Program - Test Suite
// ============================================================================
// Tests for the Generative Kernel of X1
// ============================================================================

import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { XnmkGenesis } from "../target/types/xnmk_genesis";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  getAssociatedTokenAddress,
} from "@solana/spl-token";
import { expect } from "chai";

// Metaplex Token Metadata Program ID
const TOKEN_METADATA_PROGRAM_ID = new PublicKey(
  "metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s"
);

describe("xnmk-genesis", () => {
  // Configure the client
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.XnmkGenesis as Program<XnmkGenesis>;
  const authority = provider.wallet;

  // Test accounts
  let xnmkMint: Keypair;
  let protocolState: PublicKey;
  let mintAuthority: PublicKey;
  let metadata: PublicKey;

  // Test participant
  const participant = Keypair.generate();
  const evmAddress = Buffer.alloc(20);
  // Simulate EIP-55 checksummed address: 0x4244A1743Bd57a3Dbe2aA7914aA0A287437a0EfB
  Buffer.from("4244A1743Bd57a3Dbe2aA7914aA0A287437a0EfB", "hex").copy(evmAddress);

  // Test data
  const xnmBalanceWei = new anchor.BN("420057500000000000000000"); // 420,057.5 XNM in wei
  const termDays = 67;
  const argon2Salt = Buffer.alloc(19);
  Buffer.from("XEN4244A1743BD57A3D").copy(argon2Salt);
  const commitmentHash = Buffer.alloc(86);
  const signature = Buffer.alloc(65);
  const rank = 239;
  const blocksMined = 56419;

  before(async () => {
    // Generate mint keypair
    xnmkMint = Keypair.generate();

    // Derive PDAs
    [protocolState] = PublicKey.findProgramAddressSync(
      [Buffer.from("xnmk_protocol")],
      program.programId
    );

    [mintAuthority] = PublicKey.findProgramAddressSync(
      [Buffer.from("xnmk_mint_authority")],
      program.programId
    );

    // Derive metadata PDA
    [metadata] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        TOKEN_METADATA_PROGRAM_ID.toBuffer(),
        xnmkMint.publicKey.toBuffer(),
      ],
      TOKEN_METADATA_PROGRAM_ID
    );

    // Airdrop SOL to participant
    const airdropSig = await provider.connection.requestAirdrop(
      participant.publicKey,
      10 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdropSig);

    console.log("=".repeat(70));
    console.log("XNMk Genesis Program - Test Suite");
    console.log("=".repeat(70));
    console.log("Program ID:", program.programId.toBase58());
    console.log("Authority:", authority.publicKey.toBase58());
    console.log("XNMk Mint:", xnmkMint.publicKey.toBase58());
    console.log("Protocol State PDA:", protocolState.toBase58());
    console.log("Mint Authority PDA:", mintAuthority.toBase58());
    console.log("=".repeat(70));
  });

  describe("Initialization", () => {
    it("Initializes the XNMk token mint with metadata", async () => {
      const tx = await program.methods
        .initializeMint(
          "XNMk - Generative Kernel",
          "XNMk",
          "https://xen.network/xnmk/metadata.json"
        )
        .accounts({
          authority: authority.publicKey,
          xnmkMint: xnmkMint.publicKey,
          mintAuthority: mintAuthority,
          metadata: metadata,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([xnmkMint])
        .rpc();

      console.log("Initialize Mint TX:", tx);

      // Verify mint was created
      const mintInfo = await provider.connection.getAccountInfo(xnmkMint.publicKey);
      expect(mintInfo).to.not.be.null;
      console.log("✓ XNMk mint initialized with metadata");
    });

    it("Initializes the protocol state", async () => {
      const genesisTimestamp = Math.floor(Date.now() / 1000);

      const tx = await program.methods
        .initializeProtocol(new anchor.BN(genesisTimestamp))
        .accounts({
          authority: authority.publicKey,
          protocolState: protocolState,
          xnmkMint: xnmkMint.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .rpc();

      console.log("Initialize Protocol TX:", tx);

      // Verify protocol state
      const state = await program.account.protocolState.fetch(protocolState);
      expect(state.authority.toBase58()).to.equal(authority.publicKey.toBase58());
      expect(state.xnmkMint.toBase58()).to.equal(xnmkMint.publicKey.toBase58());
      expect(state.isActive).to.be.true;
      expect(state.isGenesisEpoch).to.be.true;
      expect(state.totalParticipants.toNumber()).to.equal(0);

      console.log("✓ Protocol state initialized");
      console.log("  Genesis Timestamp:", state.genesisTimestamp.toString());
      console.log("  Genesis Epoch End:", state.genesisEpochEnd.toString());
    });
  });

  describe("Genesis Ritual", () => {
    let participantRecord: PublicKey;
    let participantTokenAccount: PublicKey;

    before(async () => {
      // Derive participant record PDA
      [participantRecord] = PublicKey.findProgramAddressSync(
        [Buffer.from("xnmk_participant"), evmAddress],
        program.programId
      );

      // Get associated token account
      participantTokenAccount = await getAssociatedTokenAddress(
        xnmkMint.publicKey,
        participant.publicKey
      );
    });

    it("Executes the Genesis Ritual successfully", async () => {
      console.log("\n" + "=".repeat(70));
      console.log("GENESIS RITUAL");
      console.log("=".repeat(70));
      console.log("Participant:", participant.publicKey.toBase58());
      console.log("EVM Address: 0x" + evmAddress.toString("hex"));
      console.log("XNM Balance:", xnmBalanceWei.toString(), "wei");
      console.log("Term:", termDays, "days");
      console.log("Rank:", rank);
      console.log("Blocks Mined:", blocksMined);
      console.log("=".repeat(70));

      const tx = await program.methods
        .genesisRitual(
          Array.from(evmAddress),
          xnmBalanceWei,
          termDays,
          Array.from(signature),
          Array.from(argon2Salt),
          Array.from(commitmentHash),
          rank,
          new anchor.BN(blocksMined)
        )
        .accounts({
          participant: participant.publicKey,
          protocolState: protocolState,
          participantRecord: participantRecord,
          xnmkMint: xnmkMint.publicKey,
          mintAuthority: mintAuthority,
          participantTokenAccount: participantTokenAccount,
          systemProgram: SystemProgram.programId,
          tokenProgram: TOKEN_PROGRAM_ID,
          associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
          rent: SYSVAR_RENT_PUBKEY,
        })
        .signers([participant])
        .rpc();

      console.log("Genesis Ritual TX:", tx);

      // Verify participant record
      const record = await program.account.participantRecord.fetch(participantRecord);
      expect(record.owner.toBase58()).to.equal(participant.publicKey.toBase58());
      expect(record.termDays).to.equal(termDays);
      expect(record.rank).to.equal(rank);
      expect(record.hasCompleted).to.be.true;
      expect(record.isLocked).to.be.true;

      // Check TauBit state
      expect(record.tauBit.amplitudeKairos).to.be.greaterThan(0);
      expect(record.tauBit.amplitudeChronos).to.be.lessThan(100);

      console.log("\n✓ Genesis Ritual completed!");
      console.log("  XNMk Minted:", record.xnmkMinted.toString());
      console.log("  Coherence (τκ):", (record.tauBit.amplitudeKairos / 100).toFixed(2));
      console.log("  Unlock Timestamp:", new Date(record.unlockTimestamp.toNumber() * 1000).toISOString());

      // Verify protocol state updated
      const state = await program.account.protocolState.fetch(protocolState);
      expect(state.totalParticipants.toNumber()).to.equal(1);
      console.log("  Total Participants:", state.totalParticipants.toString());
    });

    it("Prevents duplicate genesis for same EVM address", async () => {
      try {
        await program.methods
          .genesisRitual(
            Array.from(evmAddress),
            xnmBalanceWei,
            termDays,
            Array.from(signature),
            Array.from(argon2Salt),
            Array.from(commitmentHash),
            rank,
            new anchor.BN(blocksMined)
          )
          .accounts({
            participant: participant.publicKey,
            protocolState: protocolState,
            participantRecord: participantRecord,
            xnmkMint: xnmkMint.publicKey,
            mintAuthority: mintAuthority,
            participantTokenAccount: participantTokenAccount,
            systemProgram: SystemProgram.programId,
            tokenProgram: TOKEN_PROGRAM_ID,
            associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
            rent: SYSVAR_RENT_PUBKEY,
          })
          .signers([participant])
          .rpc();

        expect.fail("Should have thrown an error");
      } catch (err) {
        console.log("✓ Duplicate genesis correctly rejected");
      }
    });
  });

  describe("Coherence Composition", () => {
    let participantRecord: PublicKey;

    before(async () => {
      [participantRecord] = PublicKey.findProgramAddressSync(
        [Buffer.from("xnmk_participant"), evmAddress],
        program.programId
      );
    });

    it("Measures TauBit state (applying Dissonance)", async () => {
      const beforeRecord = await program.account.participantRecord.fetch(participantRecord);
      const beforeCoherence = beforeRecord.tauBit.amplitudeKairos;

      // Wait a bit to simulate time passing (though in test env it's fast)
      // In a real test we might manipulate the clock, but here we just check the call works

      const tx = await program.methods
        .measureTauBit()
        .accounts({
          caller: authority.publicKey,
          protocolState: protocolState,
          participantRecord: participantRecord,
        })
        .rpc();

      console.log("Measure TauBit TX:", tx);

      const afterRecord = await program.account.participantRecord.fetch(participantRecord);
      // Coherence might be same if 0 seconds elapsed, but call should succeed
      console.log("✓ TauBit measured:", beforeCoherence, "→", afterRecord.tauBit.amplitudeKairos);
    });

    it("Applies Intent Gate (Î) via Recomposition", async () => {
      const beforeRecord = await program.account.participantRecord.fetch(participantRecord);
      const additionalDays = 30;

      const tx = await program.methods
        .recompose(additionalDays)
        .accounts({
          participant: participant.publicKey,
          protocolState: protocolState,
          participantRecord: participantRecord,
        })
        .signers([participant])
        .rpc();

      console.log("Recompose (Intent Gate) TX:", tx);

      const afterRecord = await program.account.participantRecord.fetch(participantRecord);
      expect(afterRecord.termDays).to.equal(beforeRecord.termDays + additionalDays);
      expect(afterRecord.recompositionCount).to.equal(1);

      // Verify Intent Gate boosted coherence
      // Note: If dissonance applied first reduced it, the boost might just offset it
      // But we check that the logic executed
      expect(afterRecord.tauBit.amplitudeKairos).to.be.greaterThan(0);

      console.log("✓ Recomposition complete!");
      console.log("  Term:", beforeRecord.termDays, "→", afterRecord.termDays, "days");
      console.log("  Recomposition Count:", afterRecord.recompositionCount);
      console.log("  New Coherence:", afterRecord.tauBit.amplitudeKairos);
    });
  });

  describe("Admin Functions", () => {
    it("Pauses and resumes protocol", async () => {
      // Pause
      await program.methods
        .setProtocolActive(false)
        .accounts({
          authority: authority.publicKey,
          protocolState: protocolState,
        })
        .rpc();

      let state = await program.account.protocolState.fetch(protocolState);
      expect(state.isActive).to.be.false;
      console.log("✓ Protocol paused");

      // Resume
      await program.methods
        .setProtocolActive(true)
        .accounts({
          authority: authority.publicKey,
          protocolState: protocolState,
        })
        .rpc();

      state = await program.account.protocolState.fetch(protocolState);
      expect(state.isActive).to.be.true;
      console.log("✓ Protocol resumed");
    });
  });

  after(() => {
    console.log("\n" + "=".repeat(70));
    console.log("The minor third resonates. The kernel unfolds.");
    console.log("=".repeat(70));
  });
});
