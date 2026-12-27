pub const NAME: &str = "Invalru";

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_is_valid() {
        assert_eq!(NAME, "Invalru");
        assert!(!VERSION.is_empty());
    }
}
