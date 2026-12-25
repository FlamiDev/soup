use crate::lexer::Lexeme;
use crate::parse_error::ParseResult;
use crate::parser::{ParseToken, Parser};
use crate::walker::Walker;

pub fn split<'l, 's: 'l, Token: ParseToken, Then, T>(
    on: &'static [Token],
    then: Then,
) -> ParseSplit<Token, Then>
where
    Then: Parser<'l, 's, Token, T>,
{
    ParseSplit { on, then }
}

pub struct ParseSplit<Token: ParseToken, Then> {
    on: &'static [Token],
    then: Then,
}

impl<'l, 's: 'l, Token: ParseToken, T, Then> Parser<'l, 's, Token, Vec<T>>
    for ParseSplit<Token, Then>
where
    Then: Parser<'l, 's, Token, T>,
{
    fn parse(&self, walker: &mut Walker<'l, Lexeme<'s, Token>>) -> ParseResult<'s, Token, Vec<T>> {
        let mut parsed = vec![];
        loop {
            parsed.push(self.then.parse(walker));
            let Some(current) = walker.current() else {
                break;
            };
            if !self.on.contains(&current.token) {
                // todo: test ways a parser could end not on a split token
                // also todo: keep all parser errors except the ones created by
                // encountering a split token (need ParseResult to contain both ok and err for that)
                return current.clone().error_unhelpful(self.on.to_vec());
            }
            walker.next();
        }
        if parsed.iter().any(|it| it.is_err()) {
            return Err(parsed
                .into_iter()
                .filter_map(|it| it.err())
                .flatten()
                .collect());
        }
        Ok(parsed
            .into_iter()
            .filter_map(|it| it.ok())
            .collect::<Vec<T>>())
    }
}
