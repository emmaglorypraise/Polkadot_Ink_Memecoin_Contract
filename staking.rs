#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod staking {
    use ink::{storage::Mapping, H160, U256};
    use ink::prelude::vec::Vec;

    #[derive(Debug, PartialEq, Eq, Clone)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum StakingError {
        InsufficientStake,
        NoStakeFound,
        TransferFailed,
        NotEnoughRewards,
        InvalidAddress,
    }

    #[ink::trait_definition]
    pub trait PSP22 {
        #[ink(message)]
        fn transfer(&mut self, to: H160, value: U256, data: Vec<u8>) -> Result<(), PSP22Error>;
        
        #[ink(message)]
        fn transfer_from(
            &mut self,
            from: H160,
            to: H160,
            value: U256,
            data: Vec<u8>,
        ) -> Result<(), PSP22Error>;
        
        #[ink(message)]
        fn balance_of(&self, owner: H160) -> U256;
    }

    #[derive(Debug, PartialEq, Eq, Clone)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum PSP22Error {
        Custom(ink::prelude::string::String),
        InsufficientBalance,
        InsufficientAllowance,
        PermitExpired,
        PermitInvalid,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    #[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]
    pub struct StakeInfo {
        amount: U256,
        timestamp: u64,
        rewards_earned: U256,
    }

    #[ink(storage)]
    pub struct Staking {
        token: H160,
        contract_address: H160, 
        stakes: Mapping<H160, StakeInfo>,
        total_staked: U256,
        reward_rate: U256, // Reward per second per token (in basis points)
        owner: H160,
    }

    #[ink(event)]
    pub struct Staked {
        #[ink(topic)]
        user: H160,
        amount: U256,
        timestamp: u64,
    }

    #[ink(event)]
    pub struct Unstaked {
        #[ink(topic)]
        user: H160,
        amount: U256,
        rewards: U256,
    }

    #[ink(event)]
    pub struct RewardsClaimed {
        #[ink(topic)]
        user: H160,
        amount: U256,
    }

    impl Staking {
        #[ink(constructor)]
        pub fn new(token: H160, contract_address: H160, reward_rate: U256) -> Self {
            Self {
                token,
                contract_address,
                stakes: Mapping::default(),
                total_staked: U256::from(0),
                reward_rate,
                owner: Self::env().caller(),
            }
        }

        #[ink(message)]
        pub fn stake(&mut self, amount: U256) -> Result<(), StakingError> {
            let caller = self.env().caller();

            // Transfer tokens from user to contract
            let mut token: ink::contract_ref!(PSP22) = self.token.into();
            token
                .transfer_from(caller, self.contract_address, amount, Vec::new())
                .map_err(|_| StakingError::TransferFailed)?;

            let current_time = self.env().block_timestamp();

            // Update or create stake
            let mut stake_info = self.stakes.get(caller).unwrap_or(StakeInfo {
                amount: U256::from(0),
                timestamp: current_time,
                rewards_earned: U256::from(0),
            });

            // Calculate pending rewards before updating
            if stake_info.amount > U256::from(0) {
                let time_diff = current_time - stake_info.timestamp;
                let rewards = self.calculate_rewards(stake_info.amount, time_diff);
                stake_info.rewards_earned = stake_info.rewards_earned + rewards;
            }

            stake_info.amount = stake_info.amount + amount;
            stake_info.timestamp = current_time;

            self.stakes.insert(caller, &stake_info);
            self.total_staked = self.total_staked + amount;

            self.env().emit_event(Staked {
                user: caller,
                amount,
                timestamp: current_time,
            });

            Ok(())
        }

        #[ink(message)]
        pub fn unstake(&mut self, amount: U256) -> Result<(), StakingError> {
            let caller = self.env().caller();
            let mut stake_info = self.stakes.get(caller).ok_or(StakingError::NoStakeFound)?;

            if stake_info.amount < amount {
                return Err(StakingError::InsufficientStake);
            }

            let current_time = self.env().block_timestamp();
            let time_diff = current_time - stake_info.timestamp;
            let rewards = self.calculate_rewards(stake_info.amount, time_diff);
            let total_rewards = stake_info.rewards_earned + rewards;

            // Update stake
            stake_info.amount = stake_info.amount - amount;
            stake_info.timestamp = current_time;
            stake_info.rewards_earned = U256::from(0);

            if stake_info.amount == U256::from(0) {
                self.stakes.remove(caller);
            } else {
                self.stakes.insert(caller, &stake_info);
            }

            self.total_staked = self.total_staked - amount;

            // Transfer tokens back to user (principal + rewards)
            let mut token: ink::contract_ref!(PSP22) = self.token.into();
            let total_amount = amount + total_rewards;
            
            token
                .transfer(caller, total_amount, Vec::new())
                .map_err(|_| StakingError::TransferFailed)?;

            self.env().emit_event(Unstaked {
                user: caller,
                amount,
                rewards: total_rewards,
            });

            Ok(())
        }

        #[ink(message)]
        pub fn claim_rewards(&mut self) -> Result<(), StakingError> {
            let caller = self.env().caller();
            let mut stake_info = self.stakes.get(caller).ok_or(StakingError::NoStakeFound)?;

            let current_time = self.env().block_timestamp();
            let time_diff = current_time - stake_info.timestamp;
            let rewards = self.calculate_rewards(stake_info.amount, time_diff);
            let total_rewards = stake_info.rewards_earned + rewards;

            if total_rewards == U256::from(0) {
                return Err(StakingError::NotEnoughRewards);
            }

            // Update stake info
            stake_info.rewards_earned = U256::from(0);
            stake_info.timestamp = current_time;
            self.stakes.insert(caller, &stake_info);

            // Transfer rewards
            let mut token: ink::contract_ref!(PSP22) = self.token.into();
            
            token
                .transfer(caller, total_rewards, Vec::new())
                .map_err(|_| StakingError::TransferFailed)?;

            self.env().emit_event(RewardsClaimed {
                user: caller,
                amount: total_rewards,
            });

            Ok(())
        }

        #[ink(message)]
        pub fn get_stake(&self, user: H160) -> Option<StakeInfo> {
            self.stakes.get(user)
        }

        #[ink(message)]
        pub fn get_pending_rewards(&self, user: H160) -> U256 {
            if let Some(stake_info) = self.stakes.get(user) {
                let current_time = self.env().block_timestamp();
                let time_diff = current_time - stake_info.timestamp;
                let rewards = self.calculate_rewards(stake_info.amount, time_diff);
                stake_info.rewards_earned + rewards
            } else {
                U256::from(0)
            }
        }

        #[ink(message)]
        pub fn get_total_staked(&self) -> U256 {
            self.total_staked
        }

        #[ink(message)]
        pub fn get_contract_address(&self) -> H160 {
            self.contract_address
        }

        #[ink(message)]
        pub fn set_contract_address(&mut self, new_address: H160) -> Result<(), StakingError> {
            let caller = self.env().caller();
            if caller != self.owner {
                return Err(StakingError::InvalidAddress);
            }
            self.contract_address = new_address;
            Ok(())
        }

        #[ink(message)]
        pub fn get_reward_rate(&self) -> U256 {
            self.reward_rate
        }

        #[ink(message)]
        pub fn set_reward_rate(&mut self, new_rate: U256) -> Result<(), StakingError> {
            let caller = self.env().caller();
            if caller != self.owner {
                return Err(StakingError::InvalidAddress);
            }
            self.reward_rate = new_rate;
            Ok(())
        }

        fn calculate_rewards(&self, amount: U256, time_seconds: u64) -> U256 {
            // rewards = (amount * reward_rate * time) / 10000
            // reward_rate is in basis points (1/10000)
            let time_u256 = U256::from(time_seconds);
            (amount * self.reward_rate * time_u256) / U256::from(10000)
        }
    }
}