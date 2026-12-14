use crate::pattern::state_pattern::*;
pub fn struct_matching_begins() {
    println!("Struct matching begins");
    let high_balance = BankBalance::<OpenBalance> {
        holding_money: 10000.0,
        name: "Souravmay Das".to_string(),
        _state: std::marker::PhantomData,
    };
    println!("Phantom data is not avaiable at compile time so cant cmp at code, but with enum");
    match high_balance {
        BankBalance {
            holding_money,
            name,
            ..
        } if holding_money > 500.0 => println!("balance is more than 500"),
        BankBalance {
            holding_money,
            name,
            ..
        } if name.eq("other") => println!("balance is more than 500"),
        _ => println!("Other kind"),
    }
    println!("Match the first arm...")
}
