// My lib file

use std::error::Error;
use std::fs;

use std::collections::HashMap;
use std::hash::Hash;

pub fn read_numbers_from_file(filepath: &str) -> Result<Vec<i64>, Box<dyn Error>> {
    let contents = fs::read_to_string(filepath)?;
  
    let numbers: Vec<i64> = contents
        .lines()
        .filter(|line| !line.trim().is_empty()) // Skip blank lines
        .map(|line| line.trim().parse::<i64>())
        .collect::<Result<_, _>>()?;
        
    Ok(numbers)
}

pub fn count_elements<T: Eq + Hash>(list: &[T]) -> HashMap<&T, usize> {
    let mut counts = HashMap::new();
    for item in list {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}
