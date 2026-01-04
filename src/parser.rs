use crate::{ast::*, lexer::Lexer, token::*};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Precedence {
    Lowest,
    Equals,
    LessGreater,
    Sum,
    Product,
    Prefix,
    Call,
    Index,
}

impl Precedence {
    fn from_token(token_type: TokenType) -> Self {
        match token_type {
            EQUAL | NOT_EQUAL => Precedence::Equals,
            LESS_THAN | GREATER_THAN => Precedence::LessGreater,
            PLUS | MINUS => Precedence::Sum,
            SLASH | ASTERISK => Precedence::Product,
            LEFT_PAREN => Precedence::Call,
            LEFT_BRACKET => Precedence::Index,
            _ => Precedence::Lowest,
        }
    }
}

pub struct Parser {
    lexer: Lexer,
    errors: Vec<String>,
    current_token: Token,
    peek_token: Token,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let current_token = lexer.next_token();
        let peek_token = lexer.next_token();

        Parser {
            lexer,
            errors: Vec::new(),
            current_token,
            peek_token,
        }
    }

    pub fn parse_program(&mut self) -> Program {
        let mut program = Program {
            statements: Vec::new(),
        };

        while self.current_token.token_type != EOF {
            if let Some(stmt) = self.parse_statement() {
                program.statements.push(stmt);
            }
            self.next_token();
        }

        program
    }

    pub fn errors(&self) -> &[String] {
        &self.errors
    }

    fn parse_statement(&mut self) -> Option<Statement> {
        match self.current_token.token_type {
            LET => self.parse_let_statement(),
            RETURN => self.parse_return_statement(),
            _ => self.parse_expression_statement(),
        }
    }

    fn parse_let_statement(&mut self) -> Option<Statement> {
        let token = self.current_token.clone();

        if !self.expect_peek(IDENTIFIER) {
            return None;
        }

        let name = Identifier {
            token: self.current_token.clone(),
            value: self.current_token.literal.clone(),
        };

        self.next_token();
        let value = self.parse_expression(Precedence::Lowest)?;

        if self.peek_token_is(SEMICOLON) {
            self.next_token();
        }

        Some(LetStatement { token, name, value }.into())
    }

    fn parse_return_statement(&mut self) -> Option<Statement> {
        let token = self.current_token.clone();

        self.next_token();
        let return_value = self.parse_expression(Precedence::Lowest)?;

        if self.peek_token_is(SEMICOLON) {
            self.next_token();
        }

        Some(
            ReturnStatement {
                token,
                return_value,
            }
            .into(),
        )
    }

    fn parse_expression_statement(&mut self) -> Option<Statement> {
        let token = self.current_token.clone();
        let expression = self.parse_expression(Precedence::Lowest)?;

        if self.peek_token_is(SEMICOLON) {
            self.next_token();
        }

        Some(ExpressionStatement { token, expression }.into())
    }

    // Expressions
    fn parse_expression(&mut self, precedence: Precedence) -> Option<Expression> {
        let mut left_exp = match self.current_token.token_type {
            IDENTIFIER => self.parse_identifier(),
            INT => self.parse_integer_literal(),
            BANG | MINUS => self.parse_prefix_expression(),
            TRUE | FALSE => self.parse_boolean(),
            LEFT_PAREN => self.parse_grouped_expression(),
            IF => self.parse_if_expression(),
            FUNCTION => self.parse_function_literal(),
            STRING => self.parse_string_literal(),
            LEFT_BRACKET => self.parse_array_literal(),
            LEFT_BRACE => self.parse_hash_literal(),
            _ => {
                self.no_prefix_parse_fn_error(self.current_token.token_type);
                return None;
            }
        }?;

        while !self.peek_token_is(SEMICOLON) && precedence < self.peek_precedence() {
            let can_parse_infix = matches!(
                self.peek_token.token_type,
                PLUS | MINUS
                    | SLASH
                    | ASTERISK
                    | EQUAL
                    | NOT_EQUAL
                    | LESS_THAN
                    | GREATER_THAN
                    | LEFT_PAREN
                    | LEFT_BRACKET
            );

            if !can_parse_infix {
                return Some(left_exp);
            }

            self.next_token();

            left_exp = match self.current_token.token_type {
                PLUS | MINUS | SLASH | ASTERISK | EQUAL | NOT_EQUAL | LESS_THAN | GREATER_THAN => {
                    self.parse_infix_expression(left_exp)
                }
                LEFT_PAREN => self.parse_call_expression(left_exp),
                LEFT_BRACKET => self.parse_index_expression(left_exp),
                _ => return Some(left_exp),
            }?;
        }

        Some(left_exp)
    }

    // Prefix epxressions
    fn parse_identifier(&self) -> Option<Expression> {
        Some(
            Identifier {
                token: self.current_token.clone(),
                value: self.current_token.literal.clone(),
            }
            .into(),
        )
    }

    fn parse_integer_literal(&mut self) -> Option<Expression> {
        let token = self.current_token.clone();
        let value = match self.current_token.literal.parse::<i64>() {
            Ok(v) => v,
            Err(_) => {
                let msg = format!(
                    "could not parse {:?} as integer",
                    self.current_token.literal
                );
                self.errors.push(msg);
                return None;
            }
        };
        Some(IntegerLiteral { token, value }.into())
    }

    fn parse_prefix_expression(&mut self) -> Option<Expression> {
        let token = self.current_token.clone();
        let operator = self.current_token.literal.clone();

        self.next_token();
        let right = self.parse_expression(Precedence::Prefix)?;

        Some(
            PrefixExpression {
                token,
                operator,
                right,
            }
            .into(),
        )
    }

    fn parse_boolean(&self) -> Option<Expression> {
        Some(
            Boolean {
                token: self.current_token.clone(),
                value: self.current_token_is(TRUE),
            }
            .into(),
        )
    }

    fn parse_grouped_expression(&mut self) -> Option<Expression> {
        self.next_token();
        let exp = self.parse_expression(Precedence::Lowest);

        if !self.expect_peek(RIGHT_PAREN) {
            return None;
        }

        exp
    }

    fn parse_if_expression(&mut self) -> Option<Expression> {
        let token = self.current_token.clone();

        if !self.expect_peek(LEFT_PAREN) {
            return None;
        }

        self.next_token();
        let condition = self.parse_expression(Precedence::Lowest)?;

        if !self.expect_peek(RIGHT_PAREN) {
            return None;
        }

        if !self.expect_peek(LEFT_BRACE) {
            return None;
        }

        let consequence = self.parse_block_statement();

        let alternative = if self.peek_token_is(ELSE) {
            self.next_token();

            if !self.expect_peek(LEFT_BRACE) {
                return None;
            }

            Some(self.parse_block_statement())
        } else {
            None
        };

        Some(
            IfExpression {
                token,
                condition,
                consequence,
                alternative,
            }
            .into(),
        )
    }

    fn parse_block_statement(&mut self) -> BlockStatement {
        let token = self.current_token.clone();
        let mut statements = Vec::new();

        self.next_token();

        while !self.current_token_is(RIGHT_BRACE) && !self.current_token_is(EOF) {
            if let Some(stmt) = self.parse_statement() {
                statements.push(stmt);
            }
            self.next_token();
        }

        BlockStatement { token, statements }
    }

    fn parse_function_literal(&mut self) -> Option<Expression> {
        let token = self.current_token.clone();

        if !self.expect_peek(LEFT_PAREN) {
            return None;
        }

        let parameters = self.parse_function_parameters()?;

        if !self.expect_peek(LEFT_BRACE) {
            return None;
        }

        let body = self.parse_block_statement();

        Some(
            FunctionLiteral {
                token,
                parameters,
                body,
            }
            .into(),
        )
    }

    fn parse_function_parameters(&mut self) -> Option<Vec<Identifier>> {
        let mut identifiers = Vec::new();

        if self.peek_token_is(RIGHT_PAREN) {
            self.next_token();
            return Some(identifiers);
        }

        self.next_token();

        identifiers.push(Identifier {
            token: self.current_token.clone(),
            value: self.current_token.literal.clone(),
        });

        while self.peek_token_is(COMMA) {
            self.next_token();
            self.next_token();
            identifiers.push(Identifier {
                token: self.current_token.clone(),
                value: self.current_token.literal.clone(),
            });
        }

        if !self.expect_peek(RIGHT_PAREN) {
            return None;
        }

        Some(identifiers)
    }

    fn parse_string_literal(&self) -> Option<Expression> {
        Some(
            StringLiteral {
                token: self.current_token.clone(),
                value: self.current_token.literal.clone(),
            }
            .into(),
        )
    }

    fn parse_array_literal(&mut self) -> Option<Expression> {
        let token = self.current_token.clone();
        let elements = self.parse_expression_list(RIGHT_BRACKET)?;

        Some(ArrayLiteral { token, elements }.into())
    }

    fn parse_expression_list(&mut self, end: TokenType) -> Option<Vec<Expression>> {
        let mut list = Vec::new();

        if self.peek_token_is(end) {
            self.next_token();
            return Some(list);
        }

        self.next_token();
        list.push(self.parse_expression(Precedence::Lowest)?);

        while self.peek_token_is(COMMA) {
            self.next_token();
            self.next_token();
            list.push(self.parse_expression(Precedence::Lowest)?);
        }

        if !self.expect_peek(end) {
            return None;
        }

        Some(list)
    }

    fn parse_hash_literal(&mut self) -> Option<Expression> {
        let token = self.current_token.clone();
        let mut pairs: Vec<(Expression, Expression)> = Vec::new();

        while !self.peek_token_is(RIGHT_BRACE) {
            self.next_token();
            let key = self.parse_expression(Precedence::Lowest)?;

            if !self.expect_peek(COLON) {
                return None;
            }

            self.next_token();
            let value = self.parse_expression(Precedence::Lowest)?;

            pairs.push((key, value));

            if !self.peek_token_is(RIGHT_BRACE) && !self.expect_peek(COMMA) {
                return None;
            }
        }

        if !self.expect_peek(RIGHT_BRACE) {
            return None;
        }

        Some(HashLiteral { token, pairs }.into())
    }

    // Infix expressions

    fn parse_infix_expression(&mut self, left: Expression) -> Option<Expression> {
        let token = self.current_token.clone();
        let operator = self.current_token.literal.clone();
        let precedence = self.current_precedence();

        self.next_token();
        let right = self.parse_expression(precedence)?;

        Some(
            InfixExpression {
                token,
                left,
                operator,
                right,
            }
            .into(),
        )
    }

    fn parse_call_expression(&mut self, function: Expression) -> Option<Expression> {
        let token = self.current_token.clone();
        let arguments = self.parse_expression_list(RIGHT_PAREN)?;

        Some(
            CallExpression {
                token,
                function,
                arguments,
            }
            .into(),
        )
    }

    fn parse_index_expression(&mut self, left: Expression) -> Option<Expression> {
        let token = self.current_token.clone();

        self.next_token();
        let index = self.parse_expression(Precedence::Lowest)?;

        if !self.expect_peek(RIGHT_BRACKET) {
            return None;
        }

        Some(IndexExpression { token, left, index }.into())
    }

    // Token helper

    fn next_token(&mut self) {
        self.current_token = self.peek_token.clone();
        self.peek_token = self.lexer.next_token();
    }

    fn expect_peek(&mut self, t: TokenType) -> bool {
        if self.peek_token_is(t) {
            self.next_token();
            true
        } else {
            self.peek_error(t);
            false
        }
    }

    fn current_token_is(&self, t: TokenType) -> bool {
        self.current_token.token_type == t
    }

    fn peek_token_is(&self, t: TokenType) -> bool {
        self.peek_token.token_type == t
    }

    fn peek_precedence(&self) -> Precedence {
        Precedence::from_token(self.peek_token.token_type)
    }

    fn current_precedence(&self) -> Precedence {
        Precedence::from_token(self.current_token.token_type)
    }

    fn peek_error(&mut self, t: TokenType) {
        let msg = format!(
            "expected next token to be {}, got {} instead",
            t, self.peek_token.token_type
        );
        self.errors.push(msg);
    }

    fn no_prefix_parse_fn_error(&mut self, t: TokenType) {
        let msg = format!("no prefix parse function for {} found", t);
        self.errors.push(msg);
    }
}
