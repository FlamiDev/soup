pub mod branching;
pub mod sequence;
pub mod split;
pub mod todo;

pub mod prelude {
    pub use super::branching::*;
    pub use super::sequence::*;
    pub use super::split::*;
    pub use super::todo::*;
    pub use super::*;
}

use crate::lexer::Lexeme;
use crate::parse_error::{ParseErrorToken, ParseResult};
use crate::walker::Walker;

pub trait ParseToken = 'static + ParseErrorToken + Eq + Clone + Copy;

pub trait Parser<'l, 's: 'l, Token: ParseToken, T> {
    fn parse(&self, walker: &mut Walker<'l, Lexeme<'s, Token>>) -> ParseResult<'s, Token, T>;
    fn run(&self, tokens: &'l [Lexeme<'s, Token>]) -> ParseResult<'s, Token, T> {
        let mut tokens = Walker::new(&tokens);
        self.parse(&mut tokens)
    }
}
