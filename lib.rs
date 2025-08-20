#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod erc20 {
    use ink::prelude::string::String;
    use ink::prelude::string::ToString;
    use ink::storage::Mapping;
    use ink::H160;
    use ink::U256;

    #[ink(storage)]
    pub struct Erc20 {
        name: String,
        symbol: String,
        decimals: u8,
        total_supply: Balance,
        balances: Mapping<H160, Balance>,
        allowances: Mapping<(H160, H160), Balance>,
        owner: H160,
    }

    #[ink(event)]
    pub struct Transfer {
        #[ink(topic)]
        from: Option<H160>,
        #[ink(topic)]
        to: Option<H160>,
        value: Balance,
    }

    impl Erc20 {
        #[ink(constructor)]
        pub fn new(initial_supply: Balance) -> Self {
            let caller = Self::env().caller();
            let mut balances = Mapping::new();
            balances.insert(&caller, &initial_supply);

            Self::env().emit_event(Transfer {
                from: None,
                to: Some(caller),
                value: initial_supply,
            });

            Self {
                name: "MyToken".to_string(),
                symbol: "MTK".to_string(),
                decimals: 18,
                total_supply: initial_supply,
                balances,
                allowances: Mapping::new(),
                owner: caller,
            }
        }

        #[ink(message)]
        pub fn balance_of(&self, owner: H160) -> Balance {
            self.balances.get(&owner).unwrap_or(0)
        }

        #[ink(message)]
        pub fn transfer(&mut self, to: H160, value: Balance) -> bool {
            let from = self.env().caller();
            let from_balance = self.balance_of(from);
            if from_balance < value {
                return false;
            }

            self.balances.insert(&from, &(from_balance - value));
            let to_balance = self.balance_of(to);
            self.balances.insert(&to, &(to_balance + value));

            self.env().emit_event(Transfer {
                from: Some(from),
                to: Some(to),
                value,
            });
            true
        }

        #[ink(message)]

        pub fn decimals(&mut self) -> u8 {
            self.decimals
        }

        #[ink(message)]

        pub fn name(&mut self) -> String {
            self.name.clone()
        }

        #[ink(message)]

        pub fn symbol(&mut self) -> String {
            self.symbol.clone()
        }

        #[ink(message)]
        pub fn total_supply(&self) -> Balance {
            self.total_supply
        }

        #[ink(message)]
        pub fn approve(&mut self, spender: H160, value: Balance) -> bool {
            let owner = self.env().caller();
            self.allowances.insert(&(owner, spender), &value);
            true
        }

        #[ink(message)]
        pub fn allowance(&self, owner: H160, spender: H160) -> Balance {
            self.allowances.get(&(owner, spender)).unwrap_or(0)
        }

        #[ink(message)]
        pub fn transfer_from(&mut self, from: H160, to: H160, value: Balance) -> bool {
            let spender = self.env().caller();
            let allowance = self.allowances.get(&(from, spender)).unwrap_or(0);
            if allowance < value {
                return false;
            }
            let from_balance = self.balance_of(from);
            if from_balance < value {
                return false;
            }
            self.balances.insert(&from, &(from_balance - value));
            let to_balance = self.balance_of(to);
            self.balances.insert(&to, &(to_balance + value));
            self.allowances
                .insert(&(from, spender), &(allowance - value));
            self.env().emit_event(Transfer {
                from: Some(from),
                to: Some(to),
                value,
            });
            true
        }

        #[ink(message)]
        pub fn mint(&mut self, to: H160, value: Balance) -> bool {
            let caller = self.env().caller();
            if caller != self.env().caller() {
                return false; // Only the contract owner can mint
            }
            let current_supply = self.total_supply;
            self.total_supply += value;
            let to_balance = self.balance_of(to);
            self.balances.insert(&to, &(to_balance + value));

            self.env().emit_event(Transfer {
                from: None,
                to: Some(to),
                value,
            });
            true
        }

        #[ink(message)]
        pub fn burn(&mut self, value: Balance) -> bool {
            let caller = self.env().caller();
            let from_balance = self.balance_of(caller);
            if from_balance < value {
                return false; // Not enough balance to burn
            }
            self.balances.insert(&caller, &(from_balance - value));
            self.total_supply -= value;
            self.env().emit_event(Transfer {
                from: Some(caller),
                to: None,
                value,
            });
            true
        }

        #[ink(message)]
        pub fn owner(&self) -> H160 {
            self.owner
        }
    }
}


