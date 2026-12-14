use std::marker::PhantomData;

// 1. State markers
struct OpenBalance;
struct LowBalance;

// 2. Struct with both Data generic (T) and State generic (State)
struct BankBalance<T, State> {
    holding_money: f32,
    extra_data: T, // Can be String, u32, a custom User struct, etc.
    _state: PhantomData<State>,
}

// 3. Enum also carries the Data generic <T>
enum AccountState<T> {
    Open(BankBalance<T, OpenBalance>),
    Low(BankBalance<T, LowBalance>),
}

// 4. Shared methods across ALL states and ALL data types
impl<T, State> BankBalance<T, State> {
    fn get_data(&self) -> &T {
        &self.extra_data
    }
}

// 5. Methods ONLY for OpenBalance (works for any T)
impl<T> BankBalance<T, OpenBalance> {
    fn withdraw(mut self, amount: f32) -> AccountState<T> {
        if self.holding_money >= amount {
            self.holding_money -= amount;

            if self.holding_money > 5.0 {
                AccountState::Open(self)
            } else {
                // Move `extra_data` into the new state struct
                AccountState::Low(BankBalance {
                    holding_money: self.holding_money,
                    extra_data: self.extra_data,
                    _state: PhantomData,
                })
            }
        } else {
            panic!("Insufficient funds!");
        }
    }
}

// 6. Methods ONLY for LowBalance (works for any T)
impl<T> BankBalance<T, LowBalance> {
    fn deposit(mut self, amount: f32) -> AccountState<T> {
        self.holding_money += amount;
        if self.holding_money > 5.0 {
            AccountState::Open(BankBalance {
                holding_money: self.holding_money,
                extra_data: self.extra_data,
                _state: PhantomData,
            })
        } else {
            AccountState::Low(self)
        }
    }
}

// 7. Helper constructor generic over T
fn create_bank_balance<T>(initial_deposit: f32, extra_data: T) -> AccountState<T> {
    if initial_deposit > 5.0 {
        AccountState::Open(BankBalance {
            holding_money: initial_deposit,
            extra_data,
            _state: PhantomData,
        })
    } else {
        AccountState::Low(BankBalance {
            holding_money: initial_deposit,
            extra_data,
            _state: PhantomData,
        })
    }
}

pub fn examples() {
    // Works with a String
    let acc_str = create_bank_balance(3.0, "Souravmay Das".to_string());

    // Works with an integer ID (or any custom struct)
    let acc_id = create_bank_balance(20.0, 10045_u32);

    let acc_id = match acc_id {
        AccountState::Open(account) => account.withdraw(18.0),
        AccountState::Low(account) => account.deposit(10.0),
    };
    println!(
        "How muti parameters are handled in the generics when one is used in state management"
    );
}
