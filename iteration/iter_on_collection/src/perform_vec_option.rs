fn get_data(_numbered: i8) -> Vec<Option<String>> {
    vec![Some("Sourav".to_string()), Some("das".to_string()), None]
}

pub fn option_vec() {
    let gg = get_data(1);
    let result2: Vec<&Option<String>> = gg
        .iter()
        .filter(|x| x.as_deref() == Some("Sourav"))
        .collect();
    println!("but output is &option {:?}", result2);
    println!("gg is &option {:?}", gg);
    let gg = get_data(1);
    let result2: Vec<Option<String>> = gg
        .iter()
        .filter(|x| x.as_deref() == Some("Sourav"))
        .map(|x| Some(x.clone().unwrap()))
        .collect();
    println!("but output is &option {:?}", result2);

    let gg = get_data(1);
    let result2: Vec<&Option<String>> = gg
        .iter()
        //.copied()
        .clone()
        .filter(|x| x.as_deref() == Some("Sourav"))
        //.map(|x| Some(x.clone().unwrap()))
        .collect();
    println!("but output is &option {:?}", result2);
    let x = "das".to_string().clone();
    println!("gg is &option {:?}", gg);
    let gg = get_data(1);
    let result2: Vec<Option<String>> = gg
        .iter()
        //.filter(|x| x.as_deref() == Some("Sourav"))
        .map(|x| match (x) {
            Some(y) => Some(y.clone()),
            None => None,
        })
        .collect();
    println!("but output is &option {:?}", result2);
    println!("gg &option {:?}", gg);
}
