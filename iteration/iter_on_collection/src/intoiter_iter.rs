pub fn compareit() {
    let x = vec!["Das".to_string(), "Souravmay".to_string()];
    let das = x
        .into_iter()
        .filter(|x| x == "Das")
        .collect::<Vec<String>>();
    println!("failed as moved x");
    let x = vec!["Das".to_string(), "Souravmay".to_string()];
    let das = x.iter().filter(|x| *x == "Das").collect::<Vec<&String>>();
    println!("{:?} {:?}", x, das);
    let mut x = vec!["Das".to_string(), "Souravmay".to_string()];
    let das = x
        .iter_mut()
        .filter(|x| *x == "Das")
        .map(|x| {
            x.push_str(" Family");
            x
        })
        .collect::<Vec<&mut String>>();
    println!("{:?}", das);
    println!("{:?}", x);
}
