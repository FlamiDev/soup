use crate::lexer::Lexeme;
use crate::parse_error::ParseResult;
use crate::parser::{ParseToken, Parser};
use crate::walker::Walker;

pub fn todo() -> ParseTodo {
    ParseTodo
}

pub struct ParseTodo;

impl<'l, 's: 'l, Token: ParseToken> Parser<'l, 's, Token, ()> for ParseTodo {
    fn parse(&self, walker: &mut Walker<'l, Lexeme<'s, Token>>) -> ParseResult<'s, Token, ()> {
        walker.next();
        Ok(())
    }
}
