use crate::lexer::Lexeme;

pub trait ParseErrorToken {
    fn as_text(&self) -> &'static str;
}

pub type ParseResult<'l, Token, T> = Result<T, Vec<ParseError<'l, Token>>>;

#[derive(Debug)]
pub struct ParseError<'l, Token: ParseErrorToken> {
    expected: Vec<Token>,
    got: Option<Lexeme<'l, Token>>,
    message: Option<&'static str>,
}

impl<'l, Token: ParseErrorToken> ParseError<'l, Token> {
    pub fn none<T>(expected: Vec<Token>, message: &'static str) -> Result<T, Vec<Self>> {
        Err(vec![ParseError {
            expected,
            got: None,
            message: Some(message),
        }])
    }
    pub fn none_unhelpful<T>(expected: Vec<Token>) -> Result<T, Vec<Self>> {
        Err(vec![ParseError {
            expected,
            got: None,
            message: None,
        }])
    }
    pub fn fancy_print(&self, file_name: String) -> String {
        let loaction = match self.got {
            None => file_name,
            Some(ref got) => format!("{}:{}:{}`", file_name, got.line.0, got.column.0),
        };
        let unexpected = match self.got {
            None => "unexpected end of input".to_string(),
            Some(ref got) => format!("unexpected `{}`", got.source),
        };
        format!(
            "syntax error in {}\n\t{}, expected {}{}",
            loaction,
            unexpected,
            self.expected
                .iter()
                .map(|it| it.as_text())
                .collect::<Vec<&str>>()
                .join(", "),
            self.message
                .map_or("".to_string(), |m| format!("\n\t{}", m)),
        )
    }
}

impl<'l, Token: ParseErrorToken> Lexeme<'l, Token> {
    pub fn error<T>(
        self,
        expected: Vec<Token>,
        message: &'static str,
    ) -> Result<T, Vec<ParseError<'l, Token>>> {
        Err(vec![ParseError {
            expected,
            got: Some(self),
            message: Some(message),
        }])
    }
    pub fn error_unhelpful<T>(self, expected: Vec<Token>) -> Result<T, Vec<ParseError<'l, Token>>> {
        Err(vec![ParseError {
            expected,
            got: Some(self),
            message: None,
        }])
    }
}
