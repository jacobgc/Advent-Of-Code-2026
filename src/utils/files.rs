pub fn convert_asci_to_integer_array(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|s| s.parse().expect("Invalid Number"))
        .collect()
}
