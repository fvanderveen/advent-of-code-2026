use crate::util::number::{parse_isize, parse_usize};
use anyhow::{Result, bail, ensure};

pub struct Parser {
    input: String,
    position: usize,
}

impl Parser {
    pub fn new<T>(input: T) -> Self
    where
        T: ToString,
    {
        Parser {
            input: input.to_string(),
            position: 0,
        }
    }

    fn skip_whitespace(&mut self) {
        self.position += self.input[self.position..]
            .chars()
            .take_while(|c| c.is_whitespace())
            .map(|c| c.len_utf8())
            .sum::<usize>()
    }

    pub fn literal(&mut self, literal: &str) -> Result<()> {
        self.skip_whitespace();

        ensure!(
            &self.input[self.position..].starts_with(literal),
            "Expected '…{}' to match '{}' ('{}':{})",
            &self.input[self.position..],
            literal,
            self.input,
            self.position
        );

        self.position += literal.len();
        Ok(())
    }

    pub fn one_of(&mut self, options: Vec<&'static str>) -> Result<&'static str> {
        for option in &options {
            if self.literal(option).is_ok() {
                return Ok(option);
            }
        }

        bail!(
            "Expected one of {} ('{}':{})",
            options
                .iter()
                .map(|o| format!("'{}'", o))
                .collect::<Vec<_>>()
                .join(", "),
            self.input,
            self.position
        )
    }

    /// Number of bytes of consecutive ASCII digits starting at `from`.
    fn digit_bytes(&self, from: usize) -> usize {
        // ASCII digits are always a single byte
        self.input[from..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .count()
    }

    pub fn usize(&mut self) -> Result<usize> {
        self.skip_whitespace();

        // consume at least one numeric character
        let number_bytes = self.digit_bytes(self.position);
        if number_bytes == 0 {
            bail!(
                "Expected to find a number. ('{}':{})",
                self.input,
                self.position
            )
        }

        let result = parse_usize(&self.input[self.position..self.position + number_bytes])?;
        self.position += number_bytes;

        Ok(result)
    }

    pub fn isize(&mut self) -> Result<isize> {
        self.skip_whitespace();

        let sign_bytes = if self.input[self.position..].starts_with('-') {
            1
        } else {
            0
        };

        // consume at least one numeric character (after the optional sign)
        let number_bytes = self.digit_bytes(self.position + sign_bytes);
        if number_bytes == 0 {
            bail!(
                "Expected to find a number. ('{}':{})",
                self.input,
                self.position
            )
        }

        let end = self.position + sign_bytes + number_bytes;
        let result = parse_isize(&self.input[self.position..end])?;
        self.position = end;

        Ok(result)
    }

    pub fn digit(&mut self) -> Result<usize> {
        self.skip_whitespace();

        let result = match self.input[self.position..].chars().next() {
            Some(value) if value.is_ascii_digit() => parse_usize(value.to_string().as_str())?,
            _ => bail!(
                "Expected to find a digit. ('{}':{})",
                self.input,
                self.position
            ),
        };

        // ASCII digits are always a single byte
        self.position += 1;
        Ok(result)
    }

    pub fn str(&mut self, len: usize) -> Result<String> {
        self.skip_whitespace();

        let result: Vec<_> = self.input[self.position..].chars().take(len).collect();
        ensure!(
            result.len() == len,
            "Expected to read {} chars, but only got {}. ('{}':{})",
            len,
            result.len(),
            self.input,
            self.position
        );

        self.position += result.iter().map(|c| c.len_utf8()).sum::<usize>();
        Ok(result.iter().collect())
    }

    pub fn is_exhausted(&self) -> bool {
        let rest = &self.input[self.position..];
        rest.is_empty() || rest.chars().all(|c| c.is_whitespace())
    }

    pub fn ensure_exhausted(&self) -> Result<()> {
        if self.is_exhausted() {
            Ok(())
        } else {
            bail!(
                "Unexpected extra content: '{}'",
                self.input[self.position..].trim()
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::util::parser::Parser;

    #[test]
    fn test_literal() {
        let mut parser = Parser::new("move 3 from 1");
        parser.literal("move").unwrap();
        assert_eq!(parser.usize().unwrap(), 3);
        parser.literal("from").unwrap();
        assert_eq!(parser.usize().unwrap(), 1);
        parser.ensure_exhausted().unwrap();
    }

    #[test]
    fn test_literal_mismatch() {
        let mut parser = Parser::new("foo bar");
        assert!(parser.literal("bar").is_err());
        // A failed literal does not consume input
        parser.literal("foo").unwrap();
        parser.literal("bar").unwrap();
    }

    #[test]
    fn test_literal_skips_leading_whitespace() {
        let mut parser = Parser::new("  \t\n  x");
        parser.literal("x").unwrap();
        assert!(parser.is_exhausted());
    }

    #[test]
    fn test_one_of() {
        let mut parser = Parser::new("up down left");
        let options = || vec!["left", "right", "up", "down"];
        assert_eq!(parser.one_of(options()).unwrap(), "up");
        assert_eq!(parser.one_of(options()).unwrap(), "down");
        assert_eq!(parser.one_of(options()).unwrap(), "left");
        assert!(parser.is_exhausted());
    }

    #[test]
    fn test_one_of_first_match_wins() {
        let mut parser = Parser::new("abc");
        assert_eq!(parser.one_of(vec!["a", "abc"]).unwrap(), "a");
        assert_eq!(parser.str(2).unwrap(), "bc");
    }

    #[test]
    fn test_one_of_no_match() {
        let mut parser = Parser::new("north");
        let err = parser.one_of(vec!["up", "down"]).unwrap_err();
        assert!(format!("{err}").contains("'up', 'down'"));
    }

    #[test]
    fn test_usize() {
        let mut parser = Parser::new("123,45");
        assert_eq!(parser.usize().unwrap(), 123);
        parser.literal(",").unwrap();
        assert_eq!(parser.usize().unwrap(), 45);
        assert!(parser.is_exhausted());
    }

    #[test]
    fn test_usize_errors() {
        assert!(Parser::new("abc").usize().is_err());
        assert!(Parser::new("").usize().is_err());
        assert!(Parser::new("-5").usize().is_err());
    }

    #[test]
    fn test_isize() {
        let mut parser = Parser::new("-12 34 -0");
        assert_eq!(parser.isize().unwrap(), -12);
        assert_eq!(parser.isize().unwrap(), 34);
        assert_eq!(parser.isize().unwrap(), 0);
        assert!(parser.is_exhausted());
    }

    #[test]
    fn test_isize_errors() {
        assert!(Parser::new("-").isize().is_err());
        assert!(Parser::new("x").isize().is_err());
        assert!(Parser::new("--1").isize().is_err());
    }

    #[test]
    fn test_isize_failure_does_not_consume_sign() {
        let mut parser = Parser::new("-x");
        assert!(parser.isize().is_err());
        parser.literal("-x").unwrap();
    }

    #[test]
    fn test_isize_limits() {
        assert_eq!(
            Parser::new("9223372036854775807").isize().unwrap(),
            isize::MAX
        );
        assert_eq!(
            Parser::new("-9223372036854775808").isize().unwrap(),
            isize::MIN
        );
        assert!(Parser::new("9223372036854775808").isize().is_err());
        assert!(Parser::new("-9223372036854775809").isize().is_err());
    }

    #[test]
    fn test_digit() {
        let mut parser = Parser::new("123");
        assert_eq!(parser.digit().unwrap(), 1);
        assert_eq!(parser.digit().unwrap(), 2);
        assert_eq!(parser.digit().unwrap(), 3);
        assert!(parser.digit().is_err());
    }

    #[test]
    fn test_digit_not_a_digit() {
        assert!(Parser::new("a").digit().is_err());
        let mut parser = Parser::new("1a");
        parser.digit().unwrap();
        let err = parser.digit().unwrap_err();
        assert_eq!(format!("{err}"), "Expected to find a digit. ('1a':1)");
    }

    #[test]
    fn test_str() {
        let mut parser = Parser::new("abcdef");
        assert_eq!(parser.str(2).unwrap(), "ab");
        assert_eq!(parser.str(4).unwrap(), "cdef");
        assert!(parser.is_exhausted());
    }

    #[test]
    fn test_str_multibyte() {
        let mut parser = Parser::new("«ab»1");
        assert_eq!(parser.str(4).unwrap(), "«ab»");
        assert_eq!(parser.usize().unwrap(), 1);
    }

    #[test]
    fn test_str_too_short() {
        let mut parser = Parser::new("ab");
        assert!(parser.str(3).is_err());
        // Nothing consumed on failure
        assert_eq!(parser.str(2).unwrap(), "ab");
    }

    #[test]
    fn test_multibyte_literal() {
        let mut parser = Parser::new("→ 5");
        parser.literal("→").unwrap();
        assert_eq!(parser.usize().unwrap(), 5);
    }

    #[test]
    fn test_is_exhausted() {
        assert!(Parser::new("").is_exhausted());
        assert!(Parser::new("  \n ").is_exhausted());
        assert!(!Parser::new(" x ").is_exhausted());
    }

    #[test]
    fn test_ensure_exhausted() {
        let mut parser = Parser::new("1 rest  ");
        parser.usize().unwrap();
        let err = parser.ensure_exhausted().unwrap_err();
        assert_eq!(format!("{err}"), "Unexpected extra content: 'rest'");
        parser.literal("rest").unwrap();
        assert!(parser.ensure_exhausted().is_ok());
    }
}
