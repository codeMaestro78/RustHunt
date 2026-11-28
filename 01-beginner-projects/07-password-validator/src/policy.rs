#[derive(Debug, PartialEq, Eq)]
pub enum Issue {
    TooShort,
    MissingLetter,
    MissingDigit,
    Whitespace,
}

#[derive(Default)]
pub struct Policy;
