#![cfg_attr(not(feature = "std"), no_std, no_main)]

mod data;
mod traits;

#[ink::contract]
mod psp_coin {
    use ink::{storage::Mapping, H160, U256};
    use ink::prelude::string::String;
    use ink::prelude::vec::Vec;


    use crate::{
        data::PSP22Error,
        traits::{PSP22Burnable, PSP22Metadata, PSP22Mintable, PSP22},
    };

    #[ink(storage)]
    pub struct PspCoin {
        total_supply: U256,
        balances: Mapping<H160, U256>,
        allowances: Mapping<(H160, H160), U256>,
        name: String,
        symbol: String,
        decimals: u8,
    }

    #[ink(event)]
    pub struct Transfer {
        #[ink(topic)]
        from: Option<H160>,
        #[ink(topic)]
        to: Option<H160>,
        value: U256,
    }

    #[ink(event)]
    pub struct Approval {
        #[ink(topic)]
        owner: H160,
        #[ink(topic)]
        spender: H160,
        value: U256,
    }


    impl PspCoin {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {
                total_supply: U256::from(0),
                balances: Mapping::default(),
                allowances: Mapping::default(),
                name: String::from("PspCoin"),
                symbol: String::from("PSP"),
                decimals: 18,
            }
        }

        #[ink(constructor)]
        pub fn new_with_supply(total_supply: U256) -> Self {
            let caller = Self::env().caller();
            let mut balances = Mapping::default();
            balances.insert(caller, &total_supply);

            Self::env().emit_event(Transfer {
                from: None,
                to: Some(caller),
                value: total_supply,
            });

            Self {
                total_supply,
                balances,
                allowances: Mapping::default(),
                name: String::from("PspCoin"),
                symbol: String::from("PSP"),
                decimals: 18,
            }
        }

        fn _transfer(
            &mut self,
            from: H160,
            to: H160,
            value: U256,
        ) -> Result<(), PSP22Error> {
            if from == to || value == U256::from(0) {
                return Ok(());
            }

            let from_balance = self.balances.get(from).unwrap_or(U256::from(0));
            if from_balance < value {
                return Err(PSP22Error::InsufficientBalance);
            }

            self.balances.insert(from, &(from_balance - value));
            let to_balance = self.balances.get(to).unwrap_or(U256::from(0));
            self.balances.insert(to, &(to_balance + value));

            self.env().emit_event(Transfer {
                from: Some(from),
                to: Some(to),
                value,
            });

            Ok(())
        }
    }

      impl PSP22 for PspCoin {
        #[ink(message)]
        fn total_supply(&self) -> U256 {
            self.total_supply
        }

        #[ink(message)]
        fn balance_of(&self, owner: H160) -> U256 {
            self.balances.get(owner).unwrap_or(U256::from(0))
        }

        #[ink(message)]
        fn allowance(&self, owner: H160, spender: H160) -> U256 {
            self.allowances.get((owner, spender)).unwrap_or(U256::from(0))
        }

        #[ink(message)]
        fn transfer(&mut self, to: H160, value: U256, _data: Vec<u8>) -> Result<(), PSP22Error> {
            let from = self.env().caller();
            self._transfer(from, to, value)
        }

        #[ink(message)]
        fn transfer_from(
            &mut self,
            from: H160,
            to: H160,
            value: U256,
            _data: Vec<u8>,
        ) -> Result<(), PSP22Error> {
            let caller = self.env().caller();

            if from != caller {
                let allowance = self.allowances.get((from, caller)).unwrap_or(U256::from(0));
                if allowance < value {
                    return Err(PSP22Error::InsufficientAllowance);
                }
                self.allowances.insert((from, caller), &(allowance - value));

                self.env().emit_event(Approval {
                    owner: from,
                    spender: caller,
                    value: allowance - value,
                });
            }

            self._transfer(from, to, value)
        }

        #[ink(message)]
        fn approve(&mut self, spender: H160, value: U256) -> Result<(), PSP22Error> {
            let owner = self.env().caller();
            
            if owner == spender {
                return Ok(());
            }

            self.allowances.insert((owner, spender), &value);

            self.env().emit_event(Approval {
                owner,
                spender,
                value,
            });

            Ok(())
        }

        #[ink(message)]
        fn increase_allowance(
            &mut self,
            spender: H160,
            delta_value: U256,
        ) -> Result<(), PSP22Error> {
            let owner = self.env().caller();

            if owner == spender || delta_value == U256::from(0) {
                return Ok(());
            }

            let current_allowance = self.allowances.get((owner, spender)).unwrap_or(U256::from(0));
            let new_allowance = current_allowance + delta_value;
            self.allowances.insert((owner, spender), &new_allowance);

            self.env().emit_event(Approval {
                owner,
                spender,
                value: new_allowance,
            });

            Ok(())
        }

        #[ink(message)]
        fn decrease_allowance(
            &mut self,
            spender: H160,
            delta_value: U256,
        ) -> Result<(), PSP22Error> {
            let owner = self.env().caller();

            if owner == spender || delta_value == U256::from(0) {
                return Ok(());
            }

            let current_allowance = self.allowances.get((owner, spender)).unwrap_or(U256::from(0));
            
            if current_allowance < delta_value {
                return Err(PSP22Error::InsufficientAllowance);
            }

            let new_allowance = current_allowance - delta_value;
            self.allowances.insert((owner, spender), &new_allowance);

            self.env().emit_event(Approval {
                owner,
                spender,
                value: new_allowance,
            });

            Ok(())
        }
    }
    
    impl PSP22Metadata for PspCoin {
            #[ink(message)]
            fn name(&self) -> Option<String> {
                Some(self.name.clone())
            }

            #[ink(message)]
            fn symbol(&self) -> Option<String> {
                Some(self.symbol.clone())
            }

            #[ink(message)]
            fn decimals(&self) -> u8 {
                self.decimals
            }
    }

    impl PSP22Mintable for PspCoin {
        #[ink(message)]
        fn mint(&mut self, value: U256) -> Result<(), PSP22Error> {
            if value == U256::from(0) {
                return Ok(());
            }

            let caller = self.env().caller();
            let new_total_supply = self.total_supply + value;
            
            self.total_supply = new_total_supply;
            let caller_balance = self.balances.get(caller).unwrap_or(U256::from(0));
            self.balances.insert(caller, &(caller_balance + value));

            self.env().emit_event(Transfer {
                from: None,
                to: Some(caller),
                value,
            });

            Ok(())
        }
    }

    impl PSP22Burnable for PspCoin {
        #[ink(message)]
        fn burn(&mut self, value: U256) -> Result<(), PSP22Error> {
            if value == U256::from(0) {
                return Ok(());
            }

            let caller = self.env().caller();
            let caller_balance = self.balances.get(caller).unwrap_or(U256::from(0));

            if caller_balance < value {
                return Err(PSP22Error::InsufficientBalance);
            }

            self.total_supply = self.total_supply - value;
            self.balances.insert(caller, &(caller_balance - value));

            self.env().emit_event(Transfer {
                from: Some(caller),
                to: None,
                value,
            });

            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use ink::env::test;

        fn default_accounts() -> test::DefaultAccounts {
            test::default_accounts()
        }

        fn set_caller(caller: H160) {
            test::set_caller(caller);
        }

        fn get_balance(contract: &PspCoin, account: H160) -> U256 {
            contract.balance_of(account)
        }

        #[ink::test]
        fn new_works() {
            let contract = PspCoin::new();
            assert_eq!(contract.total_supply(), U256::from(0));
        }

        #[ink::test]
        fn new_with_supply_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let initial_supply = U256::from(1000000);
            let contract = PspCoin::new_with_supply(initial_supply);

            assert_eq!(contract.total_supply(), initial_supply);
            assert_eq!(get_balance(&contract, accounts.alice), initial_supply);
        }

        #[ink::test]
        fn metadata_works() {
            let contract = PspCoin::new();
            
            assert_eq!(contract.name(), Some(String::from("PspCoin")));
            assert_eq!(contract.symbol(), Some(String::from("PSP")));
            assert_eq!(contract.decimals(), 18);
        }

        #[ink::test]
        fn transfer_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let initial_supply = U256::from(1000);
            let mut contract = PspCoin::new_with_supply(initial_supply);

            // Transfer 100 tokens from Alice to Bob
            set_caller(accounts.alice);
            assert!(contract.transfer(accounts.bob, U256::from(100), Vec::new()).is_ok());

            assert_eq!(get_balance(&contract, accounts.alice), U256::from(900));
            assert_eq!(get_balance(&contract, accounts.bob), U256::from(100));
        }

        #[ink::test]
        fn transfer_insufficient_balance_fails() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let initial_supply = U256::from(100);
            let mut contract = PspCoin::new_with_supply(initial_supply);

            // Try to transfer more than balance
            set_caller(accounts.alice);
            let result = contract.transfer(accounts.bob, U256::from(200), Vec::new());
            
            assert_eq!(result, Err(PSP22Error::InsufficientBalance));
        }

        #[ink::test]
        fn transfer_to_self_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let initial_supply = U256::from(1000);
            let mut contract = PspCoin::new_with_supply(initial_supply);

            // Transfer to self should be no-op
            set_caller(accounts.alice);
            assert!(contract.transfer(accounts.alice, U256::from(100), Vec::new()).is_ok());

            assert_eq!(get_balance(&contract, accounts.alice), initial_supply);
        }

        #[ink::test]
        fn approve_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Alice approves Bob to spend 100 tokens
            set_caller(accounts.alice);
            assert!(contract.approve(accounts.bob, U256::from(100)).is_ok());

            assert_eq!(contract.allowance(accounts.alice, accounts.bob), U256::from(100));
        }

        #[ink::test]
        fn transfer_from_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Alice approves Bob to spend 100 tokens
            set_caller(accounts.alice);
            assert!(contract.approve(accounts.bob, U256::from(100)).is_ok());

            // Bob transfers 50 tokens from Alice to Charlie
            set_caller(accounts.bob);
            assert!(contract.transfer_from(
                accounts.alice,
                accounts.charlie,
                U256::from(50),
                Vec::new()
            ).is_ok());

            assert_eq!(get_balance(&contract, accounts.alice), U256::from(950));
            assert_eq!(get_balance(&contract, accounts.charlie), U256::from(50));
            assert_eq!(contract.allowance(accounts.alice, accounts.bob), U256::from(50));
        }

        #[ink::test]
        fn transfer_from_insufficient_allowance_fails() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Alice approves Bob to spend 50 tokens
            set_caller(accounts.alice);
            assert!(contract.approve(accounts.bob, U256::from(50)).is_ok());

            // Bob tries to transfer 100 tokens (more than allowance)
            set_caller(accounts.bob);
            let result = contract.transfer_from(
                accounts.alice,
                accounts.charlie,
                U256::from(100),
                Vec::new()
            );

            assert_eq!(result, Err(PSP22Error::InsufficientAllowance));
        }

        #[ink::test]
        fn increase_allowance_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Alice approves Bob to spend 100 tokens
            set_caller(accounts.alice);
            assert!(contract.approve(accounts.bob, U256::from(100)).is_ok());

            // Alice increases allowance by 50
            assert!(contract.increase_allowance(accounts.bob, U256::from(50)).is_ok());

            assert_eq!(contract.allowance(accounts.alice, accounts.bob), U256::from(150));
        }

        #[ink::test]
        fn decrease_allowance_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Alice approves Bob to spend 100 tokens
            set_caller(accounts.alice);
            assert!(contract.approve(accounts.bob, U256::from(100)).is_ok());

            // Alice decreases allowance by 30
            assert!(contract.decrease_allowance(accounts.bob, U256::from(30)).is_ok());

            assert_eq!(contract.allowance(accounts.alice, accounts.bob), U256::from(70));
        }

        #[ink::test]
        fn decrease_allowance_below_zero_fails() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Alice approves Bob to spend 50 tokens
            set_caller(accounts.alice);
            assert!(contract.approve(accounts.bob, U256::from(50)).is_ok());

            // Alice tries to decrease by 100 (more than current allowance)
            let result = contract.decrease_allowance(accounts.bob, U256::from(100));

            assert_eq!(result, Err(PSP22Error::InsufficientAllowance));
        }

        #[ink::test]
        fn mint_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new();

            // Mint 1000 tokens
            set_caller(accounts.alice);
            assert!(contract.mint(U256::from(1000)).is_ok());

            assert_eq!(contract.total_supply(), U256::from(1000));
            assert_eq!(get_balance(&contract, accounts.alice), U256::from(1000));
        }

        #[ink::test]
        fn mint_increases_total_supply() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Mint additional 500 tokens
            set_caller(accounts.alice);
            assert!(contract.mint(U256::from(500)).is_ok());

            assert_eq!(contract.total_supply(), U256::from(1500));
            assert_eq!(get_balance(&contract, accounts.alice), U256::from(1500));
        }

        #[ink::test]
        fn burn_works() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Burn 300 tokens
            set_caller(accounts.alice);
            assert!(contract.burn(U256::from(300)).is_ok());

            assert_eq!(contract.total_supply(), U256::from(700));
            assert_eq!(get_balance(&contract, accounts.alice), U256::from(700));
        }

        #[ink::test]
        fn burn_insufficient_balance_fails() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(100));

            // Try to burn more than balance
            set_caller(accounts.alice);
            let result = contract.burn(U256::from(200));

            assert_eq!(result, Err(PSP22Error::InsufficientBalance));
        }

        #[ink::test]
        fn zero_value_transfer_is_noop() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let initial_supply = U256::from(1000);
            let mut contract = PspCoin::new_with_supply(initial_supply);

            // Transfer 0 tokens
            set_caller(accounts.alice);
            assert!(contract.transfer(accounts.bob, U256::from(0), Vec::new()).is_ok());

            assert_eq!(get_balance(&contract, accounts.alice), initial_supply);
            assert_eq!(get_balance(&contract, accounts.bob), U256::from(0));
        }

        #[ink::test]
        fn multiple_transfers_work() {
            let accounts = default_accounts();
            set_caller(accounts.alice);

            let mut contract = PspCoin::new_with_supply(U256::from(1000));

            // Alice transfers to Bob
            set_caller(accounts.alice);
            assert!(contract.transfer(accounts.bob, U256::from(300), Vec::new()).is_ok());

            // Bob transfers to Charlie
            set_caller(accounts.bob);
            assert!(contract.transfer(accounts.charlie, U256::from(100), Vec::new()).is_ok());

            // Charlie transfers to Alice
            set_caller(accounts.charlie);
            assert!(contract.transfer(accounts.alice, U256::from(50), Vec::new()).is_ok());

            assert_eq!(get_balance(&contract, accounts.alice), U256::from(750));
            assert_eq!(get_balance(&contract, accounts.bob), U256::from(200));
            assert_eq!(get_balance(&contract, accounts.charlie), U256::from(50));
        }
    }
}
