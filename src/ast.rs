use crate::token::Token;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
}

impl Program {
    pub fn token_literal(&self) -> String {
        if self.statements.len() > 0 {
            return self.statements[0].token_literal().clone();
        }
        String::new()
    }

    pub fn string(&self) -> String {
        self.statements.iter().map(|s| s.string()).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Let(LetStatement),
    Return(ReturnStatement),
    Expression(ExpressionStatement),
    Block(BlockStatement),
}

impl Statement {
    pub fn token_literal(&self) -> String {
        match self {
            Statement::Let(s) => s.token.literal.clone(),
            Statement::Return(s) => s.token.literal.clone(),
            Statement::Expression(s) => s.token.literal.clone(),
            Statement::Block(s) => s.token.literal.clone(),
        }
    }

    pub fn string(&self) -> String {
        match self {
            Statement::Let(s) => s.string(),
            Statement::Return(s) => s.string(),
            Statement::Expression(s) => s.string(),
            Statement::Block(s) => s.string(),
        }
    }
}

impl From<LetStatement> for Statement {
    fn from(stmt: LetStatement) -> Self {
        Statement::Let(stmt)
    }
}

impl From<ReturnStatement> for Statement {
    fn from(stmt: ReturnStatement) -> Self {
        Statement::Return(stmt)
    }
}

impl From<ExpressionStatement> for Statement {
    fn from(stmt: ExpressionStatement) -> Self {
        Statement::Expression(stmt)
    }
}

impl From<BlockStatement> for Statement {
    fn from(stmt: BlockStatement) -> Self {
        Statement::Block(stmt)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Identifier(Identifier),
    IntegerLiteral(IntegerLiteral),
    StringLiteral(StringLiteral),
    Boolean(Boolean),
    Prefix(Box<PrefixExpression>),
    Infix(Box<InfixExpression>),
    If(Box<IfExpression>),
    Function(Box<FunctionLiteral>),
    Call(Box<CallExpression>),
    Array(ArrayLiteral),
    Index(Box<IndexExpression>),
    Hash(HashLiteral),
}

impl Expression {
    pub fn token_literal(&self) -> String {
        match self {
            Expression::Identifier(e) => e.token.literal.clone(),
            Expression::IntegerLiteral(e) => e.token.literal.clone(),
            Expression::StringLiteral(e) => e.token.literal.clone(),
            Expression::Boolean(e) => e.token.literal.clone(),
            Expression::Prefix(e) => e.token.literal.clone(),
            Expression::Infix(e) => e.token.literal.clone(),
            Expression::If(e) => e.token.literal.clone(),
            Expression::Function(e) => e.token.literal.clone(),
            Expression::Call(e) => e.token.literal.clone(),
            Expression::Array(e) => e.token.literal.clone(),
            Expression::Index(e) => e.token.literal.clone(),
            Expression::Hash(e) => e.token.literal.clone(),
        }
    }

    pub fn string(&self) -> String {
        match self {
            Expression::Identifier(e) => e.string(),
            Expression::IntegerLiteral(e) => e.string(),
            Expression::StringLiteral(e) => e.string(),
            Expression::Boolean(e) => e.string(),
            Expression::Prefix(e) => e.string(),
            Expression::Infix(e) => e.string(),
            Expression::If(e) => e.string(),
            Expression::Function(e) => e.string(),
            Expression::Call(e) => e.string(),
            Expression::Array(e) => e.string(),
            Expression::Index(e) => e.string(),
            Expression::Hash(e) => e.string(),
        }
    }
}

impl From<Identifier> for Expression {
    fn from(expr: Identifier) -> Self {
        Expression::Identifier(expr)
    }
}

impl From<IntegerLiteral> for Expression {
    fn from(expr: IntegerLiteral) -> Self {
        Expression::IntegerLiteral(expr)
    }
}

impl From<StringLiteral> for Expression {
    fn from(expr: StringLiteral) -> Self {
        Expression::StringLiteral(expr)
    }
}

impl From<Boolean> for Expression {
    fn from(expr: Boolean) -> Self {
        Expression::Boolean(expr)
    }
}

impl From<PrefixExpression> for Expression {
    fn from(expr: PrefixExpression) -> Self {
        Expression::Prefix(Box::new(expr))
    }
}

impl From<InfixExpression> for Expression {
    fn from(expr: InfixExpression) -> Self {
        Expression::Infix(Box::new(expr))
    }
}

impl From<IfExpression> for Expression {
    fn from(expr: IfExpression) -> Self {
        Expression::If(Box::new(expr))
    }
}

impl From<FunctionLiteral> for Expression {
    fn from(expr: FunctionLiteral) -> Self {
        Expression::Function(Box::new(expr))
    }
}

impl From<CallExpression> for Expression {
    fn from(expr: CallExpression) -> Self {
        Expression::Call(Box::new(expr))
    }
}

impl From<ArrayLiteral> for Expression {
    fn from(expr: ArrayLiteral) -> Self {
        Expression::Array(expr)
    }
}

impl From<IndexExpression> for Expression {
    fn from(expr: IndexExpression) -> Self {
        Expression::Index(Box::new(expr))
    }
}

impl From<HashLiteral> for Expression {
    fn from(expr: HashLiteral) -> Self {
        Expression::Hash(expr)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockStatement {
    pub token: Token,
    pub statements: Vec<Statement>,
}

impl BlockStatement {
    pub fn string(&self) -> String {
        self.statements.iter().map(|s| s.string()).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LetStatement {
    pub token: Token,
    pub name: Identifier,
    pub value: Expression,
}

impl LetStatement {
    pub fn string(&self) -> String {
        format!(
            "{} {} = {};",
            self.token.literal,
            self.name.string(),
            self.value.string(),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReturnStatement {
    pub token: Token,
    pub return_value: Expression,
}

impl ReturnStatement {
    pub fn string(&self) -> String {
        format!("{} {};", self.token.literal, self.return_value.string())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExpressionStatement {
    pub token: Token,
    pub expression: Expression,
}

impl ExpressionStatement {
    pub fn string(&self) -> String {
        self.expression.string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identifier {
    pub token: Token,
    pub value: String,
}

impl Identifier {
    pub fn string(&self) -> String {
        self.value.clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IntegerLiteral {
    pub token: Token,
    pub value: i64,
}

impl IntegerLiteral {
    pub fn string(&self) -> String {
        self.token.literal.clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StringLiteral {
    pub token: Token,
    pub value: String,
}

impl StringLiteral {
    pub fn string(&self) -> String {
        self.token.literal.clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Boolean {
    pub token: Token,
    pub value: bool,
}

impl Boolean {
    pub fn string(&self) -> String {
        self.token.literal.clone()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PrefixExpression {
    pub token: Token, // The prefix token, e.g. !
    pub operator: String,
    pub right: Expression,
}

impl PrefixExpression {
    pub fn string(&self) -> String {
        format!("({}{})", self.operator, self.right.string())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InfixExpression {
    pub token: Token, // The operator token, e.g. +
    pub left: Expression,
    pub operator: String,
    pub right: Expression,
}

impl InfixExpression {
    pub fn string(&self) -> String {
        format!(
            "({} {} {})",
            self.left.string(),
            self.operator,
            self.right.string()
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfExpression {
    pub token: Token, // The IF token
    pub condition: Expression,
    pub consequence: BlockStatement,
    pub alternative: Option<BlockStatement>,
}

impl IfExpression {
    pub fn string(&self) -> String {
        let mut out = format!(
            "if{} {}",
            self.condition.string(),
            self.consequence.string()
        );

        if let Some(alt) = &self.alternative {
            out.push_str(&format!("else {}", alt.string()));
        }

        out
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionLiteral {
    pub token: Token, // The FUNCTION token
    pub parameters: Vec<Identifier>,
    pub body: BlockStatement,
}

impl FunctionLiteral {
    pub fn string(&self) -> String {
        let params: Vec<String> = self.parameters.iter().map(|p| p.string()).collect();
        format!(
            "{}({}){}",
            self.token.literal,
            params.join(", "),
            self.body.string()
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallExpression {
    pub token: Token, // LEFT_PAREN token
    pub function: Expression,
    pub arguments: Vec<Expression>,
}

impl CallExpression {
    pub fn string(&self) -> String {
        let args: Vec<String> = self.arguments.iter().map(|a| a.string()).collect();
        format!("{}({})", self.function.string(), args.join(", "))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrayLiteral {
    pub token: Token, // LEFT_BRACKET token
    pub elements: Vec<Expression>,
}

impl ArrayLiteral {
    pub fn string(&self) -> String {
        let elements: Vec<String> = self.elements.iter().map(|s| s.string()).collect();
        format!("[{}]", elements.join(", "))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexExpression {
    pub token: Token,
    pub left: Expression,
    pub index: Expression,
}

impl IndexExpression {
    pub fn string(&self) -> String {
        format!("({}[{}])", self.left.string(), self.index.string())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HashLiteral {
    pub token: Token,
    pub pairs: Vec<(Expression, Expression)>,
}

impl HashLiteral {
    pub fn string(&self) -> String {
        let pairs: Vec<String> = self
            .pairs
            .iter()
            .map(|(k, v)| format!("{}, {}", k.string(), v.string()))
            .collect();
        format!("{{{}}}", pairs.join(", "))
    }
}
