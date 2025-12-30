use crate::lexer::{Token, TokenKind};

// ========== AST 定义 ==========

#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub block: Block,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub consts: Vec<ConstDecl>,
    pub vars: Vec<VarDecl>,
    pub funcs: Vec<FuncDecl>,
    pub stmt: Stmt,
}

#[derive(Debug, Clone)]
pub struct ConstDecl {
    pub name: String,
    pub value: i64,
}

#[derive(Debug, Clone)]
pub struct VarDecl {
    pub names: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct FuncDecl {
    pub name: String,
    pub param: String,
    pub block: Block,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Assign {
        var: String,
        expr: Expr,
    },
    Read {
        var: String,
    },
    Write {
        expr: Expr,
    },
    If {
        cond: Expr,
        then_stmt: Box<Stmt>,
        else_stmt: Option<Box<Stmt>>,
    },
    While {
        cond: Expr,
        body: Box<Stmt>,
    },
    Compound {
        stmts: Vec<Stmt>,
    },
    Empty,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Number(i64),
    Ident(String),
    BinOp {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        name: String,
        arg: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
}

// ========== Parser ==========

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &TokenKind {
        &self
            .tokens
            .get(self.pos)
            .unwrap_or(&Token {
                kind: TokenKind::Eof,
                line: 0,
                col: 0,
            })
            .kind
    }

    fn current_line(&self) -> usize {
        self.tokens.get(self.pos).map(|t| t.line).unwrap_or(0)
    }

    fn bump(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    fn expect(&mut self, expected: TokenKind) -> Result<(), String> {
        if self.peek() == &expected {
            self.bump();
            Ok(())
        } else {
            let line = self.current_line();
            Err(format!(
                "Expected {:?}, found {:?} at line {}",
                expected,
                self.peek(),
                line
            ))
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.peek() {
            TokenKind::Ident(name) => {
                let name = name.clone();
                self.bump();
                Ok(name)
            }
            _ => {
                let line = self.current_line();
                Err(format!("Expected identifier at line {}", line))
            }
        }
    }

    fn expect_number(&mut self) -> Result<i64, String> {
        match self.peek() {
            TokenKind::Number(n) => {
                let n = *n;
                self.bump();
                Ok(n)
            }
            _ => {
                let line = self.current_line();
                Err(format!("Expected number at line {}", line))
            }
        }
    }

    // 错误处理（按教材错误表）
    fn error(&self, code: u16, msg: &str) -> ! {
        let line = self.current_line();
        panic!("语法错误[code={}]：{}，在第 {} 行附近", code, msg, line);
    }

    // ========== 语法分析主程序 ==========

    pub fn parse(&mut self) -> Result<Program, String> {
        self.parse_program()
    }

    // P -> program id ; BLK .
    fn parse_program(&mut self) -> Result<Program, String> {
        self.expect(TokenKind::Program)?;
        let name = self.expect_ident()?;
        self.expect(TokenKind::Semi)?;
        let block = self.parse_block()?;
        self.expect(TokenKind::Dot)?;

        if self.peek() != &TokenKind::Eof {
            self.error(12, "程序结束后有多余内容");
        }

        Ok(Program { name, block })
    }

    // BLK -> [const id = num {, id = num}; ]
    //        [var id {, id} : integer; ]
    //        [function id(id) : integer; BLK; ]
    //        CS
    fn parse_block(&mut self) -> Result<Block, String> {
        let mut consts = Vec::new();
        let mut vars = Vec::new();
        let mut funcs = Vec::new();

        // 常量说明
        if self.peek() == &TokenKind::Const {
            self.bump();
            loop {
                let name = self.expect_ident()?;
                self.expect(TokenKind::Equal)?;
                let value = self.expect_number()?;
                consts.push(ConstDecl { name, value });

                if self.peek() == &TokenKind::Comma {
                    self.bump();
                } else {
                    break;
                }
            }
            self.expect(TokenKind::Semi)?;
        }

        // 变量说明
        if self.peek() == &TokenKind::Var {
            self.bump();
            let mut names = Vec::new();
            loop {
                names.push(self.expect_ident()?);
                if self.peek() == &TokenKind::Comma {
                    self.bump();
                } else {
                    break;
                }
            }

            self.expect(TokenKind::Colon)?;
            self.expect(TokenKind::Integer)?;
            self.expect(TokenKind::Semi)?;
            vars.push(VarDecl { names });
        }

        // 函数说明
        while self.peek() == &TokenKind::Function {
            self.bump();
            let name = self.expect_ident()?;
            self.expect(TokenKind::LParen)?;
            let param = self.expect_ident()?;
            self.expect(TokenKind::RParen)?;
            self.expect(TokenKind::Colon)?;
            self.expect(TokenKind::Integer)?;
            self.expect(TokenKind::Semi)?;
            let block = self.parse_block()?;
            self.expect(TokenKind::Semi)?;

            funcs.push(FuncDecl { name, param, block });
        }

        // 复合语句
        let stmt = self.parse_compound_stmt()?;

        Ok(Block {
            consts,
            vars,
            funcs,
            stmt,
        })
    }

    // CS -> begin S {; S} end
    fn parse_compound_stmt(&mut self) -> Result<Stmt, String> {
        if self.peek() != &TokenKind::Begin {
            self.error(5, "期望 'begin'");
        }
        self.bump();

        let mut stmts = Vec::new();
        loop {
            stmts.push(self.parse_stmt()?);

            if self.peek() == &TokenKind::Semi {
                self.bump();
                // 如果下一个是 end，结束
                if self.peek() == &TokenKind::End {
                    break;
                }
            } else if self.peek() == &TokenKind::End {
                break;
            } else {
                self.error(2, "期望 ';' 或 'end'");
            }
        }

        if self.peek() != &TokenKind::End {
            self.error(6, "期望 'end'");
        }
        self.bump();

        Ok(Stmt::Compound { stmts })
    }

    // S -> id := ET | read(id) | write(ET) | if ET then S [else S] | while ET do S | CS
    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        match self.peek() {
            TokenKind::Ident(name) => {
                let var = name.clone();
                self.bump();
                self.expect(TokenKind::Assign)?;
                let expr = self.parse_expr()?;
                Ok(Stmt::Assign { var, expr })
            }
            TokenKind::Read => {
                self.bump();
                self.expect(TokenKind::LParen)?;
                let var = self.expect_ident()?;
                self.expect(TokenKind::RParen)?;
                Ok(Stmt::Read { var })
            }
            TokenKind::Write => {
                self.bump();
                self.expect(TokenKind::LParen)?;
                let expr = self.parse_expr()?;
                if self.peek() != &TokenKind::RParen {
                    self.error(0, "期望 ')'");
                }
                self.bump();
                Ok(Stmt::Write { expr })
            }
            TokenKind::If => {
                self.bump();
                let cond = self.parse_expr()?;
                if self.peek() != &TokenKind::Then {
                    self.error(3, "期望 'then'");
                }
                self.bump();
                let then_stmt = Box::new(self.parse_stmt()?);

                let else_stmt = if self.peek() == &TokenKind::Else {
                    self.bump();
                    Some(Box::new(self.parse_stmt()?))
                } else {
                    None
                };

                Ok(Stmt::If {
                    cond,
                    then_stmt,
                    else_stmt,
                })
            }
            TokenKind::While => {
                self.bump();
                let cond = self.parse_expr()?;
                if self.peek() != &TokenKind::Do {
                    self.error(7, "期望 'do'");
                }
                self.bump();
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::While { cond, body })
            }
            TokenKind::Begin => self.parse_compound_stmt(),
            _ => {
                self.error(8, "期望语句");
            }
        }
    }

    // ET -> E [relop E]
    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_simple_expr()?;

        if let Some(op) = self.parse_relop() {
            self.bump();
            let right = self.parse_simple_expr()?;
            left = Expr::BinOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_relop(&self) -> Option<BinOp> {
        match self.peek() {
            TokenKind::Less => Some(BinOp::Lt),
            TokenKind::LessEq => Some(BinOp::Le),
            TokenKind::Greater => Some(BinOp::Gt),
            TokenKind::GreaterEq => Some(BinOp::Ge),
            TokenKind::Equal => Some(BinOp::Eq),
            TokenKind::NotEq => Some(BinOp::Ne),
            _ => None,
        }
    }

    // E -> T {addop T}
    fn parse_simple_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;

        while let Some(op) = self.parse_addop() {
            self.bump();
            let right = self.parse_term()?;
            left = Expr::BinOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_addop(&self) -> Option<BinOp> {
        match self.peek() {
            TokenKind::Plus => Some(BinOp::Add),
            TokenKind::Minus => Some(BinOp::Sub),
            _ => None,
        }
    }

    // T -> F {mulop F}
    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_factor()?;

        while let Some(op) = self.parse_mulop() {
            self.bump();
            let right = self.parse_factor()?;
            left = Expr::BinOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_mulop(&self) -> Option<BinOp> {
        match self.peek() {
            TokenKind::Star => Some(BinOp::Mul),
            TokenKind::Slash => Some(BinOp::Div),
            _ => None,
        }
    }

    // F -> id | num | (ET) | id(ET)
    fn parse_factor(&mut self) -> Result<Expr, String> {
        match self.peek().clone() {
            TokenKind::Number(n) => {
                self.bump();
                Ok(Expr::Number(n))
            }
            TokenKind::Ident(name) => {
                self.bump();
                // 检查是否是函数调用
                if self.peek() == &TokenKind::LParen {
                    self.bump();
                    let arg = self.parse_expr()?;
                    self.expect(TokenKind::RParen)?;
                    Ok(Expr::Call {
                        name,
                        arg: Box::new(arg),
                    })
                } else {
                    Ok(Expr::Ident(name))
                }
            }
            TokenKind::LParen => {
                self.bump();
                let expr = self.parse_expr()?;
                if self.peek() != &TokenKind::RParen {
                    self.error(0, "期望 ')'");
                }
                self.bump();
                Ok(expr)
            }
            _ => {
                self.error(1, "期望因子（标识符、数字或括号表达式）");
            }
        }
    }
}
