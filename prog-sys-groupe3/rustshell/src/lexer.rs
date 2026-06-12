/// Lexer - Tokenisation de la ligne de commande
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Word(String),
    Pipe,
    Redirect(RedirectType),
    Background,
    Semicolon,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RedirectType {
    Input,        // <
    Output,       // >
    Append,       // >>
    ErrorOutput,  // 2>
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Token::Word(s) => write!(f, "Word({})", s),
            Token::Pipe => write!(f, "|"),
            Token::Redirect(r) => write!(f, "{:?}", r),
            Token::Background => write!(f, "&"),
            Token::Semicolon => write!(f, ";"),
            Token::Eof => write!(f, "EOF"),
        }
    }
}

pub struct Lexer {
    input: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            position: 0,
        }
    }

    fn current_char(&self) -> Option<char> {
        if self.position < self.input.len() {
            Some(self.input[self.position])
        } else {
            None
        }
    }

    fn peek_char(&self) -> Option<char> {
        if self.position + 1 < self.input.len() {
            Some(self.input[self.position + 1])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_word(&mut self) -> String {
        let mut word = String::new();
        let mut in_quotes = false;
        let mut quote_char = ' ';

        while let Some(ch) = self.current_char() {
            match ch {
                '"' | '\'' => {
                    if !in_quotes {
                        in_quotes = true;
                        quote_char = ch;
                        self.advance();
                    } else if ch == quote_char {
                        in_quotes = false;
                        self.advance();
                    } else {
                        word.push(ch);
                        self.advance();
                    }
                }
                '\\' => {
                    self.advance();
                    if let Some(escaped) = self.current_char() {
                        word.push(escaped);
                        self.advance();
                    }
                }
                ' ' | '\t' | '\n' | '\r' if !in_quotes => break,
                '|' | '>' | '<' | '&' | ';' if !in_quotes => break,
                _ => {
                    word.push(ch);
                    self.advance();
                }
            }
        }

        word
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        match self.current_char() {
            None => Token::Eof,
            Some('|') => {
                self.advance();
                Token::Pipe
            }
            Some('<') => {
                self.advance();
                Token::Redirect(RedirectType::Input)
            }
            Some('>') => {
                self.advance();
                if self.current_char() == Some('>') {
                    self.advance();
                    Token::Redirect(RedirectType::Append)
                } else {
                    Token::Redirect(RedirectType::Output)
                }
            }
            Some('&') => {
                self.advance();
                Token::Background
            }
            Some(';') => {
                self.advance();
                Token::Semicolon
            }
            Some(_) => Token::Word(self.read_word()),
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token();
            if token == Token::Eof {
                tokens.push(token);
                break;
            }
            tokens.push(token);
        }
        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_command() {
        let mut lexer = Lexer::new("ls -la");
        let tokens = lexer.tokenize();
        assert_eq!(tokens.len(), 3);
        assert!(matches!(tokens[0], Token::Word(ref s) if s == "ls"));
        assert!(matches!(tokens[1], Token::Word(ref s) if s == "-la"));
    }

    #[test]
    fn test_pipe() {
        let mut lexer = Lexer::new("cat file | grep pattern");
        let tokens = lexer.tokenize();
        assert!(tokens.iter().any(|t| t == &Token::Pipe));
    }

    #[test]
    fn test_redirections() {
        let mut lexer = Lexer::new("ls > output.txt");
        let tokens = lexer.tokenize();
        assert!(tokens.iter().any(|t| matches!(t, Token::Redirect(RedirectType::Output))));
    }
}
