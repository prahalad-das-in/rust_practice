//this shows Vec iteration on Heap data
//let data = Box:new(vec!["Data","on iteration","application"]);
fn get_data(_numbered: i8) -> Vec<String> {
    vec!["Sourav".to_string(), "das".to_string()]
}
fn foo() -> i32 {
    22
}
fn bar(x: &i32) -> &i32 {
    x
}
pub fn perform_heap_data_operation() {
    //let result: Vec<String> = get_data(1).iter().map(|mut x| x.push('X');x).collect();
    let result: Vec<String> = get_data(1)
        .into_iter()
        .map(|mut x| {
            x.push('X');
            x
        })
        //.filter(|x| x.eq("SouravX"))
        .collect();
    let result1: Vec<String> = get_data(1)
        .into_iter()
        .map(|mut x| {
            x.push('X');
            x
        })
        .filter(|x| x.eq("SouravX"))
        .collect();
    //Does not work as get_data is temp
    // let result2: Vec<&String> = get_data(1).iter().filter(|x| x.eq(&"Sourav")).collect();
    let gg = get_data(1);
    let result2: Vec<&String> = gg.iter().filter(|x| x.eq(&"Sourav")).collect();

    /*
    let p = bar(&foo());
    // ------ creates a temporary
    let q = *p;
    */
    let tmp = &foo();
    let p = bar(tmp);
    // ------ creates a temporary
    let q = *p;

    println!("{:?}", get_data(1));
    println!("{:?}", result);
    println!("{:?}", result1);
    println!("{:?}", result2);
}
