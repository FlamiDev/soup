use crate::lexer::Lexeme;
use crate::parse_error::{ParseError, ParseResult};
use crate::parser::{ParseToken, Parser};
use crate::walker::Walker;

pub fn branching<'l, 's: 'l, Token: ParseToken, T, P: Parser<'l, 's, Token, T>>(
    token: Token,
    parser: P,
) -> BranchingParserStart<Token, P> {
    BranchingParserStart {
        on: token,
        run: parser,
    }
}

pub struct BranchingParserStart<Token, P> {
    on: Token,
    run: P,
}

pub struct BranchingParserOption<Token, P, Prev> {
    previous: Prev,
    on: Token,
    run: P,
}

pub struct BranchingParser<B> {
    branches: B,
    error_message: &'static str,
}

pub trait BranchingParserBranch<'l, 's: 'l, Token: ParseToken, T>: Sized {
    fn parse_branch(
        &self,
        walker: &mut Walker<'l, Lexeme<'s, Token>>,
    ) -> Option<ParseResult<'s, Token, T>>;
    fn tokens(&self) -> Vec<Token>;

    fn or<P: Parser<'l, 's, Token, T>>(
        self,
        token: Token,
        parser: P,
    ) -> BranchingParserOption<Token, P, Self> {
        BranchingParserOption {
            previous: self,
            on: token,
            run: parser,
        }
    }
    fn otherwise(self, error_message: &'static str) -> BranchingParser<Self> {
        BranchingParser {
            branches: self,
            error_message,
        }
    }
}

impl<'l, 's: 'l, Token: ParseToken, T, P: Parser<'l, 's, Token, T>>
    BranchingParserBranch<'l, 's, Token, T> for BranchingParserStart<Token, P>
{
    fn parse_branch(
        &self,
        walker: &mut Walker<'l, Lexeme<'s, Token>>,
    ) -> Option<ParseResult<'s, Token, T>> {
        if walker.current()?.token != self.on {
            return None;
        }
        Some(self.run.parse(walker))
    }
    fn tokens(&self) -> Vec<Token> {
        vec![self.on]
    }
}

impl<
    'w,
    'l: 'w,
    's: 'l,
    Token: ParseToken,
    T,
    P: Parser<'l, 's, Token, T>,
    Prev: BranchingParserBranch<'l, 's, Token, T>,
> BranchingParserBranch<'l, 's, Token, T> for BranchingParserOption<Token, P, Prev>
{
    fn parse_branch(
        &self,
        walker: &mut Walker<'l, Lexeme<'s, Token>>,
    ) -> Option<ParseResult<'s, Token, T>> {
        // early return if there is no token
        let current_token = walker.current()?.token;

        let prev_res = self.previous.parse_branch(walker);
        if prev_res.is_some() {
            return prev_res;
        }

        if current_token != self.on {
            return None;
        }
        Some(self.run.parse(walker))
    }
    fn tokens(&self) -> Vec<Token> {
        let mut prev_tokens = self.previous.tokens();
        prev_tokens.push(self.on);
        prev_tokens
    }
}

impl<'l, 's: 'l, Token: ParseToken, T, B: BranchingParserBranch<'l, 's, Token, T>>
    Parser<'l, 's, Token, T> for BranchingParser<B>
{
    fn parse(&self, walker: &mut Walker<'l, Lexeme<'s, Token>>) -> ParseResult<'s, Token, T> {
        match self.branches.parse_branch(walker) {
            Some(result) => result,
            None => match walker.current() {
                Some(lexeme) => lexeme
                    .clone()
                    .error(self.branches.tokens(), self.error_message),
                None => ParseError::none(self.branches.tokens(), self.error_message),
            },
        }
    }
}
