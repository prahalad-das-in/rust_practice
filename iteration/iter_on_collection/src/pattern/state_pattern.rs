use std::{f32, marker::PhantomData, panic::panic_any};

use crate::pattern::state_pattern::AccountState::{Low, Open};

pub fn examples() {
    println!("Creating a low account");
    let x = create_bank_Balance(3.0, "Souravmay Das".to_string());
    match x {
        AccountState::Low(account) => account.deposit(30.0),
        AccountState::Open(account) => account.withdraw(25.0),
    };
    println!("By mistake also i cant call withdrawn from low balance");
}

pub struct BankBalance<State> {
    pub holding_money: f32,
    pub name: String,
    pub _state: PhantomData<State>,
}

pub fn create_bank_Balance(initial_amount: f32, name: String) -> AccountState {
    if initial_amount < 5.0 {
        AccountState::Low(BankBalance {
            holding_money: initial_amount,
            name,
            _state: PhantomData,
        })
    } else {
        AccountState::Open(BankBalance {
            holding_money: initial_amount,
            name,
            _state: PhantomData,
        })
    }
}

pub struct LowBalance;
pub struct OpenBalance;
pub enum AccountState {
    Open(BankBalance<OpenBalance>),
    Low(BankBalance<LowBalance>),
}

trait ExtractMoney {
    fn withdraw(self, amount: f32) -> AccountState;
}
trait DepositMoney {
    fn deposit(self, amount: f32) -> AccountState;
}

impl DepositMoney for BankBalance<OpenBalance> {
    fn deposit(mut self, amount: f32) -> AccountState {
        self.holding_money = self.holding_money + amount;
        return AccountState::Open(self);
    }
}

impl DepositMoney for BankBalance<LowBalance> {
    fn deposit(mut self, amount: f32) -> AccountState {
        self.holding_money = self.holding_money + amount;
        if self.holding_money < 5.0 {
            return AccountState::Low(self);
        } else {
            return AccountState::Open(BankBalance {
                holding_money: self.holding_money,
                name: self.name,
                _state: PhantomData,
            });
        }
    }
}
impl ExtractMoney for BankBalance<OpenBalance> {
    fn withdraw(mut self, amount: f32) -> AccountState {
        if self.holding_money > amount {
            self.holding_money = self.holding_money - amount;
            if self.holding_money > 5.0 {
                return AccountState::Open(self);
            } else {
                return AccountState::Low(BankBalance {
                    holding_money: self.holding_money,
                    name: self.name,
                    _state: PhantomData,
                });
            }
        } else {
            panic!("Dasbaba");
        }
    }
}
