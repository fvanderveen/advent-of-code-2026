use anyhow::{Context, Result, anyhow, bail};
use num_traits::Num;

macro_rules! parse_int_impl {
    ($($t:ty, $name: ident, $name_radix: ident)*) => {$(
        pub fn $name(input: &str) -> Result<$t> {
            input.to_string().parse().with_context(|| format!("'{input}'"))
        }

        pub fn $name_radix(input: &str, radix: u32) -> Result<$t> {
            <$t>::from_str_radix(input, radix).with_context(|| format!("'{input}' (base {radix})"))
        }
    )*}
}

parse_int_impl! {
    u8, parse_u8, parse_u8_radix
    u16, parse_u16, parse_u16_radix
    u32, parse_u32, parse_u32_radix
    u64, parse_u64, parse_u64_radix
    u128, parse_u128, parse_u128_radix
    usize, parse_usize, parse_usize_radix
    i8, parse_i8, parse_i8_radix
    i16, parse_i16, parse_i16_radix
    i32, parse_i32, parse_i32_radix
    i64, parse_i64, parse_i64_radix
    i128, parse_i128, parse_i128_radix
    isize, parse_isize, parse_isize_radix
}

/// Parses a string of `0`s and `1`s. An empty string parses to `0`.
pub fn parse_binary(binary: &str) -> Result<usize> {
    let mut result: usize = 0;

    for char in binary.chars() {
        let bit = match char {
            '1' => 1,
            '0' => 0,
            _ => bail!("Invalid binary character '{}' in '{}'", char, binary),
        };
        result = result
            .checked_mul(2)
            .and_then(|r| r.checked_add(bit))
            .ok_or_else(|| anyhow!("Binary value '{}' does not fit in a usize", binary))?;
    }

    Ok(result)
}

fn abs<T: Num + Copy + PartialOrd>(value: T) -> T {
    if value < T::zero() {
        T::zero() - value
    } else {
        value
    }
}

/// Least common multiple, always non-negative. `lcm(0, x)` is `0`.
pub fn lcm<T: Num + Copy + PartialOrd>(left: T, right: T) -> T {
    if left.is_zero() || right.is_zero() {
        return T::zero();
    }

    abs(left / gcd(left, right) * right)
}

/// Greatest common divisor, always non-negative. `gcd(0, 0)` is `0`.
pub fn gcd<T: Num + Copy + PartialOrd>(a: T, b: T) -> T {
    if b.is_zero() {
        return abs(a);
    }

    gcd(b, a % b)
}

pub trait NumberExtensions<T> {
    fn lcm(&self) -> T;
    fn gcd(&self) -> T;
}
impl<T> NumberExtensions<T> for [T]
where
    T: Num + Copy + PartialOrd,
{
    /// The lcm of an empty slice is `1` (the identity of lcm).
    fn lcm(&self) -> T {
        self.iter().fold(T::one(), |acc, &v| lcm(acc, v))
    }

    /// The gcd of an empty slice is `0` (the identity of gcd).
    fn gcd(&self) -> T {
        self.iter().fold(T::zero(), |acc, &v| gcd(acc, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_int() {
        assert_eq!(parse_usize("42").unwrap(), 42);
        assert_eq!(parse_isize("-42").unwrap(), -42);
        assert_eq!(parse_i64("9223372036854775807").unwrap(), i64::MAX);
        assert_eq!(parse_u8("255").unwrap(), 255);
        assert_eq!(parse_i8("-128").unwrap(), -128);
    }

    #[test]
    fn test_parse_int_errors() {
        assert!(parse_usize("").is_err());
        assert!(parse_usize("abc").is_err());
        assert!(parse_usize("-1").is_err());
        assert!(parse_usize(" 1").is_err());
        assert!(parse_u8("256").is_err());
        assert!(parse_i8("128").is_err());
    }

    #[test]
    fn test_parse_int_error_mentions_input() {
        let err = parse_usize("abc").unwrap_err();
        assert!(format!("{err}").contains("'abc'"));
    }

    #[test]
    fn test_parse_int_radix() {
        assert_eq!(parse_usize_radix("ff", 16).unwrap(), 255);
        assert_eq!(parse_usize_radix("FF", 16).unwrap(), 255);
        assert_eq!(parse_u32_radix("101", 2).unwrap(), 5);
        assert_eq!(parse_u8_radix("777", 8).ok(), None);
        assert!(parse_usize_radix("12", 2).is_err());

        let err = parse_usize_radix("12", 2).unwrap_err();
        assert!(format!("{err}").contains("(base 2)"));
    }

    #[test]
    fn test_parse_binary_invalid() {
        let err = parse_binary("0102").unwrap_err();
        assert!(format!("{err}").contains("Invalid binary character '2'"));
        assert!(parse_binary("+101").is_err());
    }

    #[test]
    fn test_parse_binary_empty() {
        assert_eq!(parse_binary("").unwrap(), 0);
    }

    #[test]
    fn test_parse_binary_overflow() {
        let max = "1".repeat(usize::BITS as usize);
        assert_eq!(parse_binary(&max).unwrap(), usize::MAX);
        assert_eq!(parse_binary(&format!("000{max}")).unwrap(), usize::MAX);
        assert!(parse_binary(&format!("1{max}")).is_err());
    }

    #[test]
    fn test_empty_slice_extensions() {
        let empty: [usize; 0] = [];
        assert_eq!(empty.lcm(), 1);
        assert_eq!(empty.gcd(), 0);
        assert_eq!([7usize].lcm(), 7);
        assert_eq!([7usize].gcd(), 7);
    }

    #[test]
    fn test_parse_binary() {
        assert_eq!(parse_binary("0101").unwrap(), 5);
        assert_eq!(parse_binary("1111").unwrap(), 15);
        assert_eq!(parse_binary("1000000").unwrap(), 64);
    }

    #[test]
    fn test_lcm() {
        assert_eq!(4, lcm(1, 4));
        assert_eq!(12, lcm(4, 6));
        assert_eq!(96, lcm(6, 32));

        assert_eq!(12, [4, 6, 3].lcm());
    }

    #[test]
    fn test_lcm_with_zero() {
        assert_eq!(0, lcm(0, 0));
        assert_eq!(0, lcm(0, 5));
        assert_eq!(0, lcm(5, 0));
        assert_eq!(0, [4, 0, 3].lcm());
    }

    #[test]
    fn test_lcm_negative() {
        assert_eq!(12, lcm(-4, 6));
        assert_eq!(12, lcm(4, -6));
        assert_eq!(12, lcm(-4, -6));
    }

    #[test]
    fn test_gcd() {
        assert_eq!(1, gcd(32, 5));
        assert_eq!(12, gcd(36, 12));
        assert_eq!(4, gcd(36, 32));

        assert_eq!(4, [36, 32, 48].gcd())
    }

    #[test]
    fn test_gcd_with_zero() {
        assert_eq!(0, gcd(0, 0));
        assert_eq!(5, gcd(0, 5));
        assert_eq!(5, gcd(5, 0));
    }

    #[test]
    fn test_gcd_negative() {
        assert_eq!(2, gcd(4, -6));
        assert_eq!(2, gcd(-4, 6));
        assert_eq!(2, gcd(-4, -6));
        assert_eq!(5, gcd(-5, 0));
        assert_eq!(2, [-4, 6, -8].gcd());
    }
}
