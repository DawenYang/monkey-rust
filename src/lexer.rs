use crate::token::*;

pub struct Lexer {
    input: String,
    position: usize,
    next_position: usize,
    ch: u8,
}

#[allow(dead_code)]
impl Lexer {
    pub fn new(input: String) -> Self {
        let mut lexer = Lexer {
            input,
            position: 0,
            next_position: 0,
            ch: 0,
        };
        lexer.read_char();
        lexer
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let token = match self.ch {
            b'=' => {
                if self.peek_char() == b'=' {
                    let ch = self.ch;
                    self.read_char();
                    let literal = format!("{}{}", ch as char, self.ch as char);
                    Token {
                        token_type: EQUAL,
                        literal,
                    }
                } else {
                    new_token(ASSIGN, self.ch)
                }
            }
            b'+' => new_token(PLUS, self.ch),
            b'-' => new_token(MINUS, self.ch),
            b'!' => {
                if self.peek_char() == b'=' {
                    let ch = self.ch;
                    self.read_char();
                    let literal = format!("{}{}", ch as char, self.ch as char);
                    Token {
                        token_type: NOT_EQUAL,
                        literal,
                    }
                } else {
                    new_token(BANG, self.ch)
                }
            }
            b'*' => new_token(ASTERISK, self.ch),
            b'/' => new_token(SLASH, self.ch),
            b'<' => new_token(LESS_THAN, self.ch),
            b'>' => new_token(GREATER_THAN, self.ch),
            b',' => new_token(COMMA, self.ch),
            b';' => new_token(SEMICOLON, self.ch),
            b':' => new_token(COLON, self.ch),
            b'(' => new_token(LEFT_PAREN, self.ch),
            b')' => new_token(RIGHT_PAREN, self.ch),
            b'{' => new_token(LEFT_BRACE, self.ch),
            b'}' => new_token(RIGHT_BRACE, self.ch),
            b'[' => new_token(LEFT_BRACKET, self.ch),
            b']' => new_token(RIGHT_BRACKET, self.ch),
            b'"' => {
                let literal = self.read_string();
                Token {
                    token_type: STRING,
                    literal,
                }
            }
            0 => Token {
                token_type: EOF,
                literal: String::new(),
            },
            _ => {
                if is_letter(self.ch) {
                    let literal = self.read_identifier();
                    let token_type = lookup_identifier_type(&literal);
                    return Token {
                        token_type,
                        literal,
                    };
                } else if is_digit(self.ch) {
                    let literal = self.read_number();
                    return Token {
                        token_type: INT,
                        literal,
                    };
                } else {
                    new_token(ILLEAGAL, self.ch)
                }
            }
        };

        // move position cursor to next chararcter after tokenzied current char
        self.read_char();
        token
    }

    fn read_char(&mut self) {
        self.ch = self.peek_char();
        self.position = self.next_position;
        self.next_position += 1;
    }

    fn read_string(&mut self) -> String {
        let pos = self.position + 1;
        loop {
            self.read_char();
            if self.ch == b'"' || self.ch == 0 {
                break;
            }
        }
        self.input[pos..self.position].to_string()
    }

    fn read_number(&mut self) -> String {
        let pos = self.position;
        while is_digit(self.ch) {
            self.read_char();
        }
        self.input[pos..self.position].to_string()
    }

    fn read_identifier(&mut self) -> String {
        let pos = self.position;
        while is_letter(self.ch) {
            self.read_char();
        }
        self.input[pos..self.position].to_string()
    }

    fn skip_whitespace(&mut self) {
        while self.ch == b' ' || self.ch == b'\t' || self.ch == b'\n' || self.ch == b'\r' {
            self.read_char();
        }
    }

    fn peek_char(&self) -> u8 {
        if self.next_position >= self.input.len() {
            0
        } else {
            self.input.as_bytes()[self.next_position]
        }
    }
}

fn new_token(token_type: TokenType, ch: u8) -> Token {
    Token {
        token_type,
        literal: (ch as char).to_string(),
    }
}

fn is_letter(ch: u8) -> bool {
    (b'a' <= ch && ch <= b'z') || (b'A' <= ch && b'Z' <= ch) || ch == b'_'
}

fn is_digit(ch: u8) -> bool {
    b'0' <= ch && ch <= b'9'
}

mod tests {
    use super::*;

    #[test]
    fn test_next_token() {
        let input = r#"
            let five = 5;
            let ten = 10;

            let add = fn(x, y) {
              x + y;
            };

            let result = add(five, ten);
            !-/*5;
            5 < 10 > 5;

            if (5 < 10) {
                return true;
            } else {
                return false;
            }

            10 == 10;
            10 != 9;
            "foobar"
            "foo bar"
            [1, 2];
            {"foo": "bar"}
            "#;
        let tests = vec![
            (LET, "let"),
            (IDENTIFIER, "five"),
            (ASSIGN, "="),
            (INT, "5"),
            (SEMICOLON, ";"),
            (LET, "let"),
            (IDENTIFIER, "ten"),
            (ASSIGN, "="),
            (INT, "10"),
            (SEMICOLON, ";"),
            (LET, "let"),
            (IDENTIFIER, "add"),
            (ASSIGN, "="),
            (FUNCTION, "fn"),
            (LEFT_PAREN, "("),
            (IDENTIFIER, "x"),
            (COMMA, ","),
            (IDENTIFIER, "y"),
            (RIGHT_PAREN, ")"),
            (LEFT_BRACE, "{"),
            (IDENTIFIER, "x"),
            (PLUS, "+"),
            (IDENTIFIER, "y"),
            (SEMICOLON, ";"),
            (RIGHT_BRACE, "}"),
            (SEMICOLON, ";"),
            (LET, "let"),
            (IDENTIFIER, "result"),
            (ASSIGN, "="),
            (IDENTIFIER, "add"),
            (LEFT_PAREN, "("),
            (IDENTIFIER, "five"),
            (COMMA, ","),
            (IDENTIFIER, "ten"),
            (RIGHT_PAREN, ")"),
            (SEMICOLON, ";"),
            (BANG, "!"),
            (MINUS, "-"),
            (SLASH, "/"),
            (ASTERISK, "*"),
            (INT, "5"),
            (SEMICOLON, ";"),
            (INT, "5"),
            (LESS_THAN, "<"),
            (INT, "10"),
            (GREATER_THAN, ">"),
            (INT, "5"),
            (SEMICOLON, ";"),
            (IF, "if"),
            (LEFT_PAREN, "("),
            (INT, "5"),
            (LESS_THAN, "<"),
            (INT, "10"),
            (RIGHT_PAREN, ")"),
            (LEFT_BRACE, "{"),
            (RETURN, "return"),
            (TRUE, "true"),
            (SEMICOLON, ";"),
            (RIGHT_BRACE, "}"),
            (ELSE, "else"),
            (LEFT_BRACE, "{"),
            (RETURN, "return"),
            (FALSE, "false"),
            (SEMICOLON, ";"),
            (RIGHT_BRACE, "}"),
            (INT, "10"),
            (EQUAL, "=="),
            (INT, "10"),
            (SEMICOLON, ";"),
            (INT, "10"),
            (NOT_EQUAL, "!="),
            (INT, "9"),
            (SEMICOLON, ";"),
            (STRING, "foobar"),
            (STRING, "foo bar"),
            (LEFT_BRACKET, "["),
            (INT, "1"),
            (COMMA, ","),
            (INT, "2"),
            (RIGHT_BRACKET, "]"),
            (SEMICOLON, ";"),
            (LEFT_BRACE, "{"),
            (STRING, "foo"),
            (COLON, ":"),
            (STRING, "bar"),
            (RIGHT_BRACE, "}"),
            (EOF, ""),
        ];

        let mut lexer = Lexer::new(input.to_string());

        for (i, (expected_type, expected_literal)) in tests.iter().enumerate() {
            let token = lexer.next_token();

            assert_eq!(
                token.token_type, *expected_type,
                "tests[{}] - token type wrong. expected={}, got={}",
                i, expected_type, token.token_type
            );

            assert_eq!(
                token.literal, *expected_literal,
                "tests[{}] - literal wrong. expected={}, got={}",
                i, expected_literal, token.literal
            );
        }
    }
}
