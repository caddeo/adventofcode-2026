fn banner() -> &'static str {
    "Advent of Code 2026 (Rust)"
}

fn main() {
    println!("{}", banner());
}

#[cfg(test)]
mod tests {
    use super::banner;

    #[test]
    fn banner_mentions_year_and_language() {
        let text = banner();
        assert!(text.contains("2026"));
        assert!(text.contains("Rust"));
    }
}
