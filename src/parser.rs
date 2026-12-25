use crate::ast::Ast;
use crate::token::Token;
use libparsing::lexer::Lexeme;
use libparsing::parse_error::ParseResult;
use libparsing::parser::prelude::*;

const TOP_LEVEL_KEYWORDS: [Token; 5] = [
    Token::KwUse,
    Token::KwDoc,
    Token::KwTyp,
    Token::KwDef,
    Token::KwLet,
];

pub fn parse<'l>(tokens: &'l [Lexeme<Token>]) -> ParseResult<'l, Token, Vec<()>> {
    let parser = split(
        &TOP_LEVEL_KEYWORDS,
        branching(Token::KwUse, todo())
            .or(Token::KwDoc, todo())
            .or(Token::KwTyp, todo())
            .or(Token::KwDef, todo())
            .or(Token::KwLet, todo())
            .otherwise("invalid top-level statement"),
    );

    parser.run(tokens)
}
