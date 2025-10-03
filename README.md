# PSP22 Memecoin with Staking Contract

A complete ERC20/PSP22 token implementation with staking functionality built on ink! for Polkadot/Substrate chains.

## 📋 Project Overview

This project implements:
- ✅ **PSP22 Token** - Full ERC20-compatible token with mint, burn, and permit functionality
- ✅ **Staking Contract** - Stake tokens and earn time-based rewards
- ✅ **EIP-2612 Permit** - Gasless approvals via signatures
- ✅ **Comprehensive Tests** - Unit tests for all functionality

## 🏗️ Project Structure

```
.
├── lib.rs              # PSP22 Token Contract (PspCoin)
├── traits.rs           # PSP22 trait definitions
├── data.rs             # Error types and data structures
├── staking.rs          # Staking contract
└── README.md           # This file
```

##  Features

### PSP22 Token (lib.rs)
- **Standard ERC20 functions**: transfer, approve, transferFrom
- **Minting & Burning**: Create and destroy tokens
- **Allowance management**: Increase/decrease allowances
- **Metadata**: Token name, symbol, and decimals
- **Permit (EIP-2612)**: Off-chain approvals with signatures
- **Events**: Transfer and Approval event emissions

### Staking Contract (staking.rs)
- **Stake tokens**: Lock tokens to earn rewards
- **Time-based rewards**: Earn rewards based on amount and duration
- **Flexible unstaking**: Partial or full unstake with rewards
- **Claim rewards**: Claim without unstaking
- **Configurable reward rate**: Adjustable by contract owner
- **Emergency functions**: Owner can manage the contract


### Build Contracts

```bash
# Build PSP22 Token
cargo contract build

# Build Staking Contract (in separate directory)
cd staking
cargo contract build
```

## 🧪 Testing

Run unit tests for both contracts:

```bash
# Test PSP22 Token
cargo test

# Test Staking Contract
cd staking
cargo test
```

## 🎯 Reward Calculation

Rewards are calculated as:
```
rewards = (staked_amount × reward_rate × time_in_seconds) / 10000
```

**Reward rate examples:**
- `100` = 1% per second
- `10` = 0.1% per second
- `1` = 0.01% per second

**Example:** 
- Stake: 1,000 tokens
- Rate: 100 (1%/sec)
- Time: 100 seconds
- Rewards: `(1000 × 100 × 100) / 10000 = 100 tokens`

## ⚠️ Common Issues

### Can't unstake or claim rewards?

**Problem**: Contract doesn't have enough tokens to pay rewards.

**Solution**: Fund the staking contract with reward tokens:
```bash
# Check balance
get_contract_balance()

# Add rewards
transfer(STAKING_ADDRESS, 50000000000000000000000)
```
