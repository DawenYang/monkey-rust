pub type TokenType = &'static str;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Token {
    pub token_type: TokenType,
    pub literal: String,
}

pub const ILLEAGAL: TokenType = "Illegal";
pub const EOF: TokenType = "EOF";
pub const IDENTIFIER: TokenType = "Identifier";
pub const INT: TokenType = "Int";
pub const STRING: TokenType = "String";

pub const ASSIGN: TokenType = "=";
pub const PLUS: TokenType = "+";
pub const MINUS: TokenType = "-";
pub const BANG: TokenType = "!";
pub const ASTERISK: TokenType = "*";

pub const SLASH: TokenType = "/";
pub const EQUAL: TokenType = "==";
pub const NOT_EQUAL: TokenType = "!=";
pub const LESS_THAN: TokenType = "<";
pub const GREATER_THAN: TokenType = ">";

pub const COMMA: TokenType = ",";
pub const SEMICOLON: TokenType = ";";
pub const COLON: TokenType = ":";

pub const LEFT_PAREN: TokenType = "(";
pub const RIGHT_PAREN: TokenType = ")";
pub const LEFT_BRACE: TokenType = "{";
pub const RIGHT_BRACE: TokenType = "}";
pub const LEFT_BRACKET: TokenType = "[";
pub const RIGHT_BRACKET: TokenType = "]";

pub const FUNCTION: TokenType = "Function";
pub const LET: TokenType = "Let";
pub const TRUE: TokenType = "True";
pub const FALSE: TokenType = "False";
pub const IF: TokenType = "If";
pub const ELSE: TokenType = "Else";
pub const RETURN: TokenType = "Return";

pub fn lookup_identifier_type(identifier: &str) -> TokenType {
    match identifier {
        "fn" => FUNCTION,
        "let" => LET,
        "true" => TRUE,
        "false" => FALSE,
        "if" => IF,
        "else" => ELSE,
        "return" => RETURN,
        _ => IDENTIFIER,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lookup_identifier_type() {
        assert_eq!(lookup_identifier_type("fn"), FUNCTION);
        assert_eq!(lookup_identifier_type("let"), LET);
    }

    #[test]
    fn test_token_creation() {
        let token = Token {
            token_type: INT,
            literal: String::from("42"),
        };
        assert_eq!(token.token_type, INT);
        assert_eq!(token.literal, "42");
    }
}
