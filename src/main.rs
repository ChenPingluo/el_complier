mod interp;
mod ir;
mod lexer;
mod parser;

use interp::interpret;
use ir::generate_ir;
use lexer::{token_kind_to_class, token_text, Lexer, TokenKind};
use parser::Parser;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("用法:");
        println!("  cargo run -- lex <file.el>     # 实验一：词法分析");
        println!("  cargo run -- parse <file.el>   # 实验二：语法分析");
        println!("  cargo run -- ir <file.el>      # 实验三：四元式生成");
        println!("  cargo run -- run <file.el>     # 实验四：解释执行");
        println!("  cargo run -- <file.el>         # 默认：解释执行");
        return;
    }

    let mode = if args.len() >= 3 {
        &args[1]
    } else {
        "run" // 默认解释执行
    };

    let file_arg = if args.len() >= 3 { &args[2] } else { &args[1] };

    let input = if let Ok(content) = fs::read_to_string(file_arg) {
        content
    } else {
        file_arg.clone()
    };

    match mode {
        "lex" => run_lexer(&input),
        "parse" => run_parser(&input),
        "ir" => run_ir_gen(&input),
        "run" => run_interpreter(&input),
        _ => {
            println!("未知模式: {}，使用 'lex'、'parse'、'ir' 或 'run'", mode);
        }
    }
}

fn run_lexer(input: &str) {
    println!("=== 实验一：词法分析 ===\n");
    println!("源程序:");
    println!("{}", input);
    println!("\n=== 词法分析结果 ===");
    println!("{:<6} {:<20} {:<8}", "行号", "单词", "类别号");
    println!("{}", "-".repeat(40));

    let lexer = Lexer::new(input);
    let tokens = lexer.tokenize();

    for token in &tokens {
        if token.kind == TokenKind::Eof {
            break;
        }
        let text = token_text(&token.kind);
        let class = token_kind_to_class(&token.kind);
        println!("{:<6} {:<20} {:<8}", token.line, text, class);
    }

    println!("\n词法分析完成！共识别 {} 个Token", tokens.len() - 1);
}

fn run_parser(input: &str) {
    println!("=== 实验二：语法分析 ===\n");
    println!("源程序:");
    println!("{}", input);
    println!("\n=== 开始语法分析 ===\n");

    // 词法分析
    let lexer = Lexer::new(input);
    let tokens = lexer.tokenize();

    println!("词法分析完成，共 {} 个Token", tokens.len() - 1);

    // 语法分析
    let mut parser = Parser::new(tokens);
    match parser.parse() {
        Ok(program) => {
            println!("\n✓ 语法分析成功！");
            println!("\n程序名: {}", program.name);
            println!("\n语法结构:");
            println!("  - 常量声明: {} 个", program.block.consts.len());
            println!("  - 变量声明: {} 组", program.block.vars.len());
            println!("  - 函数声明: {} 个", program.block.funcs.len());

            // 打印详细信息
            if !program.block.consts.is_empty() {
                println!("\n常量:");
                for c in &program.block.consts {
                    println!("    {} = {}", c.name, c.value);
                }
            }

            if !program.block.vars.is_empty() {
                println!("\n变量:");
                for v in &program.block.vars {
                    println!("    {:?}", v.names);
                }
            }

            if !program.block.funcs.is_empty() {
                println!("\n函数:");
                for f in &program.block.funcs {
                    println!("    {}({})", f.name, f.param);
                }
            }

            println!("\n该语法已被分析完成 / This syntax has been completed");
        }
        Err(e) => {
            println!("\n✗ 语法分析失败:");
            println!("  {}", e);
        }
    }
}

fn run_ir_gen(input: &str) {
    println!("=== 实验三/四：四元式生成 ===\n");
    println!("源程序:");
    println!("{}", input);
    println!("\n=== 开始编译 ===\n");

    // 词法分析
    let lexer = Lexer::new(input);
    let tokens = lexer.tokenize();
    println!("✓ 词法分析完成，共 {} 个Token", tokens.len() - 1);

    // 语法分析
    let mut parser = Parser::new(tokens);
    let program = match parser.parse() {
        Ok(p) => {
            println!("✓ 语法分析完成");
            p
        }
        Err(e) => {
            println!("\n✗ 语法分析失败:");
            println!("  {}", e);
            return;
        }
    };

    // 生成四元式
    println!("✓ 开始生成中间代码...\n");
    let (quads, symbol_table, func_entries, _func_params) = generate_ir(&program);

    // 打印符号表
    symbol_table.print();

    // 打印函数入口表
    if !func_entries.is_empty() {
        println!("\n=== 函数入口表 ===");
        for (name, entry) in &func_entries {
            println!("  {} -> 第 {} 条四元式", name, entry);
        }
    }

    // 打印四元式
    println!("\n=== 四元式序列 ===");
    println!(
        "{:5} {:8} {:12} {:12} {:12}",
        "序号", "操作", "arg1", "arg2", "result"
    );
    println!("{}", "-".repeat(60));
    for (i, quad) in quads.iter().enumerate() {
        println!("{}", quad.to_string(i));
    }

    println!("\n✓ 中间代码生成完成！共生成 {} 条四元式", quads.len());
}

fn run_interpreter(input: &str) {
    println!("=== 实验四：解释执行 ===\n");
    println!("源程序:");
    println!("{}", input);
    println!("\n=== 开始编译和执行 ===\n");

    // 词法分析
    let lexer = Lexer::new(input);
    let tokens = lexer.tokenize();
    println!("✓ 词法分析完成");

    // 语法分析
    let mut parser = Parser::new(tokens);
    let program = match parser.parse() {
        Ok(p) => {
            println!("✓ 语法分析完成");
            p
        }
        Err(e) => {
            println!("\n✗ 语法分析失败:");
            println!("  {}", e);
            return;
        }
    };

    // 生成四元式
    println!("✓ 生成中间代码");
    let (quads, _symbol_table, func_entries, func_params) = generate_ir(&program);
    println!("✓ 共生成 {} 条四元式", quads.len());

    // 解释执行
    interpret(quads, func_entries, func_params);
}

// 单元测试
#[cfg(test)]
mod tests {
    use super::*;
    use lexer::Lexer;
    use parser::Parser;

    #[test]
    fn test_simple_ir() {
        let input = r#"
program test;
var x, y: integer;
begin
    x := 10;
    y := x + 5;
    write(y)
end.
        "#;

        let lexer = Lexer::new(input);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().unwrap();

        let (quads, _, _, _) = generate_ir(&program);

        // 应该生成至少3条四元式
        assert!(quads.len() >= 3);
    }

    #[test]
    fn test_function_ir() {
        let input = r#"
program test;
var n, result: integer;
function double(x): integer;
begin
    double := x + x
end;
begin
    n := 5;
    result := double(n);
    write(result)
end.
        "#;

        let lexer = Lexer::new(input);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().unwrap();

        let (quads, _, func_entries, func_params) = generate_ir(&program);

        // 应该有函数入口
        assert!(!func_entries.is_empty());
        assert!(func_entries.contains_key("double"));

        // 应该有参数信息
        assert!(!func_params.is_empty());
        assert_eq!(func_params.get("double").unwrap(), "x");

        // 应该包含call和ret指令
        assert!(quads.iter().any(|q| matches!(q.op, ir::Op::Call)));
        assert!(quads.iter().any(|q| matches!(q.op, ir::Op::Ret)));
    }
}
