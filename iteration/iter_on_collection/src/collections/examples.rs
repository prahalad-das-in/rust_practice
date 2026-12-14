use std::hash::{DefaultHasher, Hash, Hasher};

pub fn vec_set_map() {
    let mut vector: Vec<String> = vec![];
    vector.push("Souravmay Das".to_string());
    vector.push("Mahasweta Das".to_string());
    vector.push("Shubham Das".to_string());
    let copy = &vector[1..=2];
    println!("copy of the vector/slice  {:?}", copy); //cant take this line below
    let first = vector.pop().unwrap();
    println!("{:?}", vector);
    let mut rakshit: Vec<String> = vec![];
    rakshit.push("Shruti".to_string());
    rakshit.push("Mashi".to_string());
    let das = vector.concat();
    let x = vector.join("das");
    println!("{das}");
    println!("{x}");
    println!("{:?}", vector);
    let x = vector.as_slice();
    let mut vector: Vec<String> = vec![];
    vector.push("Souravmay Das".to_string());
    vector.push("Mahasweta Das".to_string());
    vector.push("Shubham Das".to_string());
    let first = vector.first(); //see it is passing referecnce
    vector.last();
    let arr = vector.last_chunk::<2>();
    println!("{:?}", arr);
    //Hash
    let mut hasher1 = DefaultHasher::new();
    7920.hash(&mut hasher1);
    let x = hasher1.finish();
    println!("Hash is {:x}!", hasher1.finish());
}
