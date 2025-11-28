# XNMk: The Generative Kernel of X1

```
═══════════════════════════════════════════════════════════════════════════════
    ██╗  ██╗███╗   ██╗███╗   ███╗██╗  ██╗
    ╚██╗██╔╝████╗  ██║████╗ ████║██║ ██╔╝
     ╚███╔╝ ██╔██╗ ██║██╔████╔██║█████╔╝ 
     ██╔██╗ ██║╚██╗██║██║╚██╔╝██║██╔═██╗ 
    ██╔╝ ██╗██║ ╚████║██║ ╚═╝ ██║██║  ██╗
    ╚═╝  ╚═╝╚═╝  ╚═══╝╚═╝     ╚═╝╚═╝  ╚═╝
                                         
    T H E   G E N E R A T I V E   K E R N E L
═══════════════════════════════════════════════════════════════════════════════
```

> *"A kernel is not a blueprint. A kernel is a constraint that creates."*

## Overview

XNMk is the **generative kernel** of the Xenial Quantum Economy on X1. It is not merely a token—it is a **productive constraint** from which an entire economic universe unfolds through coherent self-organization.

The XNMk program implements the **Genesis Ritual**: the compositional minting of XNMk tokens that mirror XNM balances from XenBlocks, establishing goal-directed participation in the X1 ecosystem.

## Core Concepts

### The Minor Third (6:5)

Just as the minor third interval in music creates productive tension—neither resolved nor chaotic—XNMk operates as the generative constraint between present value (XNM) and future potential (compositional participation).

```
XNM : XNMk = 6 : 5
The constraint IS the creativity.
```

### Goal-Directedness

Systems that achieve their goals and stop... *degrade*. This is aging. This is entropy.

XNMk encodes **temporal nutrition**:
- Term commitments prevent goal exhaustion
- Recomposition enables goal evolution without termination
- Coherence (τₖ) measures temporal thickness

### Coherence Score (τκ)

Coherence measures the **thickness of the present**—how much goal-directedness your participation embodies.

```
τₖ = f(term_commitment × timing × participation)

Higher τₖ = thicker present = more sovereign participation
```

## Architecture

### Program Structure

```
xnmk-program/
├── programs/
│   └── xnmk-genesis/
│       └── src/
│           └── lib.rs          # Core program logic
├── tests/
│   └── xnmk-genesis.ts         # Test suite
├── Anchor.toml                  # Anchor configuration
├── Cargo.toml                   # Rust dependencies
├── package.json                 # Node dependencies
└── README.md                    # This file
```

### Key Instructions

| Instruction | Description |
|-------------|-------------|
| `initialize_mint` | Create XNMk token with metadata |
| `initialize_protocol` | Set up protocol state and genesis epoch |
| `genesis_ritual` | Mint XNMk by mirroring XNM balance |
| `update_coherence` | Recalculate participant's τκ score |
| `recompose` | Extend term commitment (anti-aging mechanism) |
| `unlock` | Release tokens after term expires |

### Account Structure

**ProtocolState** - Global protocol configuration
```rust
- authority: Pubkey
- xnmk_mint: Pubkey
- genesis_timestamp: i64
- genesis_epoch_end: i64
- total_supply: u128
- total_participants: u64
- is_active: bool
- is_genesis_epoch: bool
```

**ParticipantRecord** - Individual participant state
```rust
- owner: Pubkey
- evm_address: [u8; 20]
- xnm_balance_wei: u128
- xnmk_minted: u64
- term_days: u16
- coherence: u8
- is_locked: bool
- recomposition_count: u16
```

## Installation

### Prerequisites

- Rust (latest stable)
- Solana CLI (v2.0+)
- Anchor Framework (v0.32.1+)
- Node.js (v18+)

### Quick Install (Linux)

```bash
curl --proto '=https' --tlsv1.2 -sSfL https://raw.githubusercontent.com/solana-developers/solana-install/main/install.sh | bash
```

### Manual Installation

```bash
# Install Rust
curl https://sh.rustup.rs -sSf | sh
source $HOME/.cargo/env

# Install Solana CLI
sh -c "$(curl -sSfL https://release.anza.xyz/stable/install)"

# Install Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest
avm use latest
```

## Development

### Build

```bash
anchor build
```

### Test

```bash
anchor test
```

### Deploy to X1 Testnet

```bash
# Configure for X1
solana config set -u https://rpc.testnet.x1.xyz

# Get testnet tokens
# (Visit X1 faucet)

# Deploy
anchor deploy --provider.cluster https://rpc.testnet.x1.xyz
```

## Genesis Ritual Flow

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           GENESIS RITUAL FLOW                                │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  1. CONNECT                                                                  │
│     ├── Connect EVM wallet                                                   │
│     └── Get EIP-55 checksummed address                                       │
│                                                                              │
│  2. VERIFY                                                                   │
│     ├── Fetch XNM balance from XenBlocks leaderboard                        │
│     ├── Generate SALT: "XEN" + first 16 hex chars of address                │
│     └── Create Argon2id commitment hash                                      │
│                                                                              │
│  3. SIGN                                                                     │
│     ├── Sign commitment with EVM wallet                                      │
│     └── Choose term commitment (1-365 days)                                  │
│                                                                              │
│  4. MINT                                                                     │
│     ├── Call genesis_ritual instruction                                      │
│     ├── XNMk minted 1:1 to XNM balance                                       │
│     ├── Coherence (τₖ) calculated                                            │
│     └── Tokens locked for term duration                                      │
│                                                                              │
│  5. PARTICIPATE                                                              │
│     ├── Hold XNMk with temporal commitment                                   │
│     ├── Recompose to extend term (anti-aging)                                │
│     └── Coherence evolves with time                                          │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

## XPL v1.0 Compliance

This program implements the **Xenial Protocol Language (XPL) v1.0** standard:

| Layer | Name | Implementation |
|-------|------|----------------|
| 0 | SPL Foundation | Anchor SPL token integration |
| 1 | Coherence Emission | τₖ calculation and storage |
| 2 | QPoP | Goal-intensity scoring |
| 3 | Spam Filter | Argon2id proof-of-work commitment |
| 4 | Recomposition | Term extension mechanism |
| 5 | Meta-Program | Ecosystem health metrics |

## Token Metadata

```json
{
  "name": "XNMk - Generative Kernel",
  "symbol": "XNMk",
  "decimals": 18,
  "description": "The generative kernel of the Xenial Quantum Economy. Mirrored from XNM with temporal commitment.",
  "properties": {
    "category": "generative_kernel",
    "protocol": "XPL v1.0",
    "chain": "X1"
  }
}
```

## Security Considerations

- **EVM Signature Verification**: Production deployments should implement full secp256k1 signature recovery
- **Argon2id Verification**: On-chain verification of commitment hashes requires careful gas/compute management
- **Term Locking**: Tokens are programmatically locked until unlock_timestamp
- **Authority Controls**: Protocol can be paused by authority in emergencies

## License

MIT License

---

```
═══════════════════════════════════════════════════════════════════════════════
                 The minor third resonates. The kernel unfolds.
═══════════════════════════════════════════════════════════════════════════════
```
