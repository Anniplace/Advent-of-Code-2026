use std::collections::HashMap;
use std::fs;

pub fn day1() {
    let input_file_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("input");
    let input = fs::read_to_string(&input_file_path)
        .expect("Failed to read input")
        .split("\n")
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<&str>>()
        .iter()
        .map(|line| u32::from_str_radix(line.trim(), 10).expect("Failed to parse number"))
        .collect::<Vec<u32>>();

    let mut counts = HashMap::new();
    for &id in &input {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut most_common = counts.iter().collect::<Vec<(&u32, &u32)>>();
    most_common.sort_by(|a, b| b.1.cmp(a.1));

    let top_three = &most_common[..3];
    let top_three_product = top_three.iter().fold(1, |acc, (id, _)| acc * *id);

    println!(
        "Product of top three most common ids: {}",
        top_three_product
    );

    let least_three = &most_common[most_common.len() - 3..];
    let least_three_product = least_three.iter().fold(1, |acc, (id, _)| acc * *id);

    println!(
        "Product of least three most common ids: {}",
        least_three_product
    );
}
