/// Parser - Construction d'une représentation structurée de la commande
use crate::lexer::{Token, RedirectType};

#[derive(Debug, Clone)]
pub struct Redirect {
    pub redirect_type: RedirectType,
    pub target: String,
}

#[derive(Debug, Clone)]
pub struct SimpleCommand {
    pub program: String,
    pub args: Vec<String>,
    pub redirects: Vec<Redirect>,
    pub background: bool,
}

#[derive(Debug, Clone)]
pub struct Pipeline {
    pub commands: Vec<SimpleCommand>,
}

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            position: 0,
        }
    }

    fn current_token(&self) -> &Token {
        self.tokens.get(self.position).unwrap_or(&Token::Eof)
    }

    fn peek_token(&self) -> &Token {
        self.tokens.get(self.position + 1).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
    }

    fn expect_word(&mut self) -> Result<String, String> {
        match self.current_token() {
            Token::Word(s) => {
                let word = s.clone();
                self.advance();
                Ok(word)
            }
            _ => Err("Expected word".to_string()),
        }
    }

    fn parse_simple_command(&mut self) -> Result<SimpleCommand, String> {
        let program = self.expect_word()?;
        let mut args = Vec::new();
        let mut redirects = Vec::new();

        while !matches!(
            self.current_token(),
            Token::Pipe | Token::Semicolon | Token::Background | Token::Eof
        ) {
            match self.current_token() {
                Token::Word(s) => {
                    args.push(s.clone());
                    self.advance();
                }
                Token::Redirect(rtype) => {
                    let redirect_type = rtype.clone();
                    self.advance();
                    let target = self.expect_word()?;
                    redirects.push(Redirect {
                        redirect_type,
                        target,
                    });
                }
                _ => break,
            }
        }

        let background = if self.current_token() == &Token::Background {
            self.advance();
            true
        } else {
            false
        };

        Ok(SimpleCommand {
            program,
            args,
            redirects,
            background,
        })
    }

    pub fn parse_pipeline(&mut self) -> Result<Pipeline, String> {
        let mut commands = Vec::new();

        loop {
            let cmd = self.parse_simple_command()?;
            commands.push(cmd);

            if self.current_token() == &Token::Pipe {
                self.advance();
            } else {
                break;
            }
        }

        if commands.is_empty() {
            return Err("No command".to_string());
        }

        Ok(Pipeline { commands })
    }

    pub fn parse(&mut self) -> Result<Vec<Pipeline>, String> {
        let mut pipelines = Vec::new();

        while self.current_token() != &Token::Eof {
            let pipeline = self.parse_pipeline()?;
            pipelines.push(pipeline);

            if self.current_token() == &Token::Semicolon {
                self.advance();
            } else if self.current_token() != &Token::Eof {
                break;
            }
        }

        if pipelines.is_empty() {
            return Err("No pipeline".to_string());
        }

        Ok(pipelines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    #[test]
    fn test_parse_simple() {
        let mut lexer = Lexer::new("ls -la");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let pipelines = parser.parse().unwrap();
        assert_eq!(pipelines.len(), 1);
        assert_eq!(pipelines[0].commands[0].program, "ls");
    }

    #[test]
    fn test_parse_with_redirect() {
        let mut lexer = Lexer::new("cat file > output.txt");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let pipelines = parser.parse().unwrap();
        assert_eq!(pipelines[0].commands[0].redirects.len(), 1);
    }
}
