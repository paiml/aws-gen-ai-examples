//! Course 1, Module 1: minimal Rust hello-world demo.
//!
//! `greeting(x)` returns the same human-readable string the original
//! Codeberg demo printed, so the binary becomes a thin shim around a
//! pure, testable function.

/// Format the canonical Module 1 greeting for `x`.
#[must_use]
pub fn greeting(x: i32) -> String {
    format!("The value of x is: {x}")
}

#[cfg(test)]
mod tests {
    use super::greeting;

    #[test]
    fn formats_positive_value() {
        assert_eq!(greeting(5), "The value of x is: 5");
    }

    #[test]
    fn formats_zero() {
        assert_eq!(greeting(0), "The value of x is: 0");
    }

    #[test]
    fn formats_negative_value() {
        assert_eq!(greeting(-1), "The value of x is: -1");
    }

    #[test]
    fn formats_extremes() {
        assert_eq!(
            greeting(i32::MAX),
            format!("The value of x is: {}", i32::MAX)
        );
        assert_eq!(
            greeting(i32::MIN),
            format!("The value of x is: {}", i32::MIN)
        );
    }
}
