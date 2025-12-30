use crate::parser::{BinOp, Block, ConstDecl, Expr, Program, Stmt, VarDecl};
use std::collections::HashMap;

// ========== 四元式操作码 ==========

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    // 算术运算
    Add, // +
    Sub, // -
    Mul, // *
    Div, // /

    // 关系运算
    Lt, // <
    Le, // <=
    Gt, // >
    Ge, // >=
    Eq, // =
    Ne, // <>

    // 赋值
    Assign, // :=

    // 跳转
    Jmp, // 无条件跳转
    Jz,  // 为0时跳转（假则跳转）
    Jnz, // 不为0时跳转（真则跳转）

    // 输入输出
    Read,  // 读
    Write, // 写

    // 函数调用（实验四新增）
    Call,  // 函数调用
    Ret,   // 函数返回
    Param, // 传递参数（可选）
}

impl Op {
    pub fn to_string(&self) -> &str {
        match self {
            Op::Add => "+",
            Op::Sub => "-",
            Op::Mul => "*",
            Op::Div => "/",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
            Op::Eq => "=",
            Op::Ne => "<>",
            Op::Assign => ":=",
            Op::Jmp => "j",
            Op::Jz => "jz",
            Op::Jnz => "jnz",
            Op::Read => "read",
            Op::Write => "write",
            Op::Call => "call",
            Op::Ret => "ret",
            Op::Param => "param",
        }
    }
}

// ========== 四元式结构 ==========

#[derive(Debug, Clone)]
pub struct Quad {
    pub op: Op,
    pub arg1: String,
    pub arg2: String,
    pub result: String,
}

impl Quad {
    pub fn new(op: Op, arg1: String, arg2: String, result: String) -> Self {
        Self {
            op,
            arg1,
            arg2,
            result,
        }
    }

    pub fn to_string(&self, index: usize) -> String {
        format!(
            "({:3}) ({:6}, {:10}, {:10}, {:10})",
            index,
            self.op.to_string(),
            self.arg1,
            self.arg2,
            self.result
        )
    }
}

// ========== 符号表 ==========

pub struct SymbolTable {
    // 变量名 -> 是否已声明
    vars: HashMap<String, bool>,
    // 常量名 -> 值
    consts: HashMap<String, i64>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self {
            vars: HashMap::new(),
            consts: HashMap::new(),
        }
    }

    pub fn add_var(&mut self, name: String) {
        self.vars.insert(name, true);
    }

    pub fn add_const(&mut self, name: String, value: i64) {
        self.consts.insert(name, value);
    }

    pub fn is_const(&self, name: &str) -> bool {
        self.consts.contains_key(name)
    }

    pub fn get_const(&self, name: &str) -> Option<i64> {
        self.consts.get(name).copied()
    }

    pub fn print(&self) {
        println!("\n=== 符号表 ===");
        println!("常量:");
        for (name, value) in &self.consts {
            println!("  {} = {}", name, value);
        }
        println!("\n变量:");
        for name in self.vars.keys() {
            println!("  {}", name);
        }
    }
}

// ========== 代码生成器 ==========

pub struct CodeGen {
    quads: Vec<Quad>,
    temp_count: usize,
    symbol_table: SymbolTable,
    func_entries: HashMap<String, usize>, // 函数名 -> 入口地址
    func_params: HashMap<String, String>, // 函数名 -> 参数名
}

impl CodeGen {
    pub fn new() -> Self {
        Self {
            quads: Vec::new(),
            temp_count: 0,
            symbol_table: SymbolTable::new(),
            func_entries: HashMap::new(),
            func_params: HashMap::new(),
        }
    }

    // 生成新的临时变量
    fn new_temp(&mut self) -> String {
        self.temp_count += 1;
        format!("t{}", self.temp_count)
    }

    // 发出一条四元式
    fn emit(&mut self, op: Op, arg1: String, arg2: String, result: String) -> usize {
        let quad = Quad::new(op, arg1, arg2, result);
        self.quads.push(quad);
        self.quads.len() - 1
    }

    // 获取下一条四元式的地址
    fn next_quad(&self) -> usize {
        self.quads.len()
    }

    // 回填：修改指定四元式的result字段
    fn backpatch(&mut self, quad_index: usize, target: usize) {
        if quad_index < self.quads.len() {
            self.quads[quad_index].result = target.to_string();
        }
    }

    // ========== 主入口 ==========

    pub fn generate(
        mut self,
        program: &Program,
    ) -> (
        Vec<Quad>,
        SymbolTable,
        HashMap<String, usize>,
        HashMap<String, String>,
    ) {
        self.gen_program(program);
        (
            self.quads,
            self.symbol_table,
            self.func_entries,
            self.func_params,
        )
    }

    // 处理整个程序（实验四：包含函数）
    fn gen_program(&mut self, program: &Program) {
        // 先处理所有函数声明
        for func in &program.block.funcs {
            self.gen_function(func);
        }

        // 再处理主程序
        self.gen_block_main(&program.block);
    }

    // 生成函数代码
    fn gen_function(&mut self, func: &crate::parser::FuncDecl) {
        // 记录函数入口地址
        let entry = self.next_quad();
        self.func_entries.insert(func.name.clone(), entry);

        // 记录函数参数名
        self.func_params
            .insert(func.name.clone(), func.param.clone());

        // 为函数添加局部符号
        self.symbol_table.add_var(func.param.clone());

        // 生成函数体
        self.gen_block(&func.block);

        // 函数末尾自动添加 ret，返回函数名对应的值
        // 在EL语言中，通过 "function_name := value" 来设置返回值
        self.emit(Op::Ret, func.name.clone(), "-".to_string(), "-".to_string());
    }

    // 处理主程序块（不处理函数声明）
    fn gen_block_main(&mut self, block: &Block) {
        // 处理常量声明
        for const_decl in &block.consts {
            self.gen_const_decl(const_decl);
        }

        // 处理变量声明
        for var_decl in &block.vars {
            self.gen_var_decl(var_decl);
        }

        // 处理语句（主程序体）
        self.gen_stmt(&block.stmt);
    }

    // ========== 块处理 ==========

    fn gen_block(&mut self, block: &Block) {
        // 处理常量声明
        for const_decl in &block.consts {
            self.gen_const_decl(const_decl);
        }

        // 处理变量声明
        for var_decl in &block.vars {
            self.gen_var_decl(var_decl);
        }

        // 处理语句（主程序体）
        self.gen_stmt(&block.stmt);
    }

    fn gen_const_decl(&mut self, decl: &ConstDecl) {
        self.symbol_table.add_const(decl.name.clone(), decl.value);
    }

    fn gen_var_decl(&mut self, decl: &VarDecl) {
        for name in &decl.names {
            self.symbol_table.add_var(name.clone());
        }
    }

    // ========== 语句处理 ==========

    fn gen_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Assign { var, expr } => {
                let place = self.gen_expr(expr);
                self.emit(Op::Assign, place, "-".to_string(), var.clone());
            }

            Stmt::Read { var } => {
                self.emit(Op::Read, "-".to_string(), "-".to_string(), var.clone());
            }

            Stmt::Write { expr } => {
                let place = self.gen_expr(expr);
                self.emit(Op::Write, place, "-".to_string(), "-".to_string());
            }

            Stmt::If {
                cond,
                then_stmt,
                else_stmt,
            } => {
                self.gen_if(cond, then_stmt, else_stmt);
            }

            Stmt::While { cond, body } => {
                self.gen_while(cond, body);
            }

            Stmt::Compound { stmts } => {
                for s in stmts {
                    self.gen_stmt(s);
                }
            }

            Stmt::Empty => {}
        }
    }

    // if-then-else 语句生成
    fn gen_if(&mut self, cond: &Expr, then_stmt: &Stmt, else_stmt: &Option<Box<Stmt>>) {
        // 生成条件表达式
        let cond_place = self.gen_expr(cond);

        // 生成条件跳转（假则跳转）
        let jz_quad = self.emit(Op::Jz, cond_place, "-".to_string(), "0".to_string());

        // 生成then部分
        self.gen_stmt(then_stmt);

        if let Some(else_s) = else_stmt {
            // 有else分支
            // then部分结束后跳过else
            let jmp_quad = self.emit(Op::Jmp, "-".to_string(), "-".to_string(), "0".to_string());

            // 回填jz的目标（跳到else）
            let else_start = self.next_quad();
            self.backpatch(jz_quad, else_start);

            // 生成else部分
            self.gen_stmt(else_s);

            // 回填jmp的目标（跳到if语句后）
            let if_end = self.next_quad();
            self.backpatch(jmp_quad, if_end);
        } else {
            // 没有else分支
            // 回填jz的目标（跳到if语句后）
            let if_end = self.next_quad();
            self.backpatch(jz_quad, if_end);
        }
    }

    // while 语句生成
    fn gen_while(&mut self, cond: &Expr, body: &Stmt) {
        // 记录循环开始位置
        let loop_start = self.next_quad();

        // 生成条件表达式
        let cond_place = self.gen_expr(cond);

        // 生成条件跳转（假则跳出循环）
        let jz_quad = self.emit(Op::Jz, cond_place, "-".to_string(), "0".to_string());

        // 生成循环体
        self.gen_stmt(body);

        // 跳回循环开始
        self.emit(
            Op::Jmp,
            "-".to_string(),
            "-".to_string(),
            loop_start.to_string(),
        );

        // 回填jz的目标（跳到循环后）
        let loop_end = self.next_quad();
        self.backpatch(jz_quad, loop_end);
    }

    // ========== 表达式处理 ==========

    fn gen_expr(&mut self, expr: &Expr) -> String {
        match expr {
            Expr::Number(n) => n.to_string(),

            Expr::Ident(name) => {
                // 如果是常量，返回常量值
                if let Some(value) = self.symbol_table.get_const(name) {
                    value.to_string()
                } else {
                    name.clone()
                }
            }

            Expr::BinOp { op, left, right } => {
                let left_place = self.gen_expr(left);
                let right_place = self.gen_expr(right);
                let result = self.new_temp();

                let quad_op = match op {
                    BinOp::Add => Op::Add,
                    BinOp::Sub => Op::Sub,
                    BinOp::Mul => Op::Mul,
                    BinOp::Div => Op::Div,
                    BinOp::Lt => Op::Lt,
                    BinOp::Le => Op::Le,
                    BinOp::Gt => Op::Gt,
                    BinOp::Ge => Op::Ge,
                    BinOp::Eq => Op::Eq,
                    BinOp::Ne => Op::Ne,
                };

                self.emit(quad_op, left_place, right_place, result.clone());
                result
            }

            Expr::Call { name, arg } => {
                // 实验四：处理函数调用
                let arg_place = self.gen_expr(arg);
                let result = self.new_temp();

                // 生成调用四元式: (call, func_name, arg_place, result)
                self.emit(Op::Call, name.clone(), arg_place, result.clone());
                result
            }
        }
    }

    // ========== 辅助函数：打印四元式 ==========

    pub fn print_quads(&self) {
        println!("\n=== 四元式序列 ===");
        println!(
            "{:5} {:8} {:12} {:12} {:12}",
            "序号", "操作", "arg1", "arg2", "result"
        );
        println!("{}", "-".repeat(60));
        for (i, quad) in self.quads.iter().enumerate() {
            println!("{}", quad.to_string(i));
        }
        println!("\n共生成 {} 条四元式", self.quads.len());
    }
}

// ========== 公共接口 ==========

pub fn generate_ir(
    program: &Program,
) -> (
    Vec<Quad>,
    SymbolTable,
    HashMap<String, usize>,
    HashMap<String, String>,
) {
    let codegen = CodeGen::new();
    codegen.generate(program)
}
