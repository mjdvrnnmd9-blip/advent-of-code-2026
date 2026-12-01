fn main() {
    let fruits = vec!["apple", "banana", "apple", "orange", "banana", "apple"];
    let counts = count_elements(&fruits);
    
    println!("{:?}", counts); // {"apple": 3, "banana": 2, "orange": 1}
}

// fn main() -> Result<(), Box<dyn Error>> {
//     let nums = read_numbers("numbers.txt")?;
//     println!("{:?}", nums);
//     Ok(())
// }
