use crate::lexer::Lexeme;
use crate::parse_error::{ParseError, ParseResult};
use crate::parser::{ParseToken, Parser};
use crate::walker::Walker;

pub fn sequence<Token: ParseToken, Combine, T, const LEN: usize>(
    items: [Token; LEN],
    combine: Combine,
) -> ParseSequence<Token, Combine, LEN>
where
    Combine: (Fn(&[Lexeme<Token>; LEN]) -> T) + Clone,
{
    ParseSequence { items, combine }
}

pub struct ParseSequence<Token: ParseToken, Combine, const LEN: usize> {
    items: [Token; LEN],
    combine: Combine,
}

impl<'l, 's: 'l, Token: ParseToken, T, Combine, const LEN: usize> Parser<'l, 's, Token, T>
    for ParseSequence<Token, Combine, LEN>
where
    Combine: (Fn(&[Lexeme<Token>; LEN]) -> T) + Clone,
{
    fn parse(&self, walker: &mut Walker<'l, Lexeme<'s, Token>>) -> ParseResult<'s, Token, T> {
        let mut collected: Vec<Lexeme<'s, Token>> = Vec::with_capacity(LEN);
        for i in 0..LEN {
            let expected = self.items[i].clone();
            let Some(cur) = walker.current() else {
                return ParseError::none_unhelpful(vec![expected]);
            };
            if cur.token != expected {
                return cur.clone().error_unhelpful(vec![expected]);
            }
            collected.push(cur.clone());
            walker.next();
        }
        Ok((self.combine)(collected.as_array().unwrap()))
    }
}

pub struct ParseAnd<P1, P2> {
    p1: P1,
    p2: P2,
}

impl<'l, 's: 'l, Token: ParseToken, A, B, P1, P2> Parser<'l, 's, Token, (A, B)> for ParseAnd<P1, P2>
where
    P1: Parser<'l, 's, Token, A>,
    P2: Parser<'l, 's, Token, B>,
{
    fn parse(&self, walker: &mut Walker<'l, Lexeme<'s, Token>>) -> ParseResult<'s, Token, (A, B)> {
        let res1 = match self.p1.parse(walker) {
            Ok(res) => res,
            Err(err) => return Err(err),
        };
        let res2 = match self.p2.parse(walker) {
            Ok(res) => res,
            Err(err) => return Err(err),
        };
        Ok((res1, res2))
    }
}
