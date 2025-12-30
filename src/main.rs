mod ir;
mod lexer;
mod parser;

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
        println!("  cargo run -- <file.el>         # 默认：四元式生成");
        return;
    }

    let mode = if args.len() >= 3 {
        &args[1]
    } else {
        "ir" // 默认四元式生成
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
        _ => {
            println!("未知模式: {}，使用 'lex'、'parse' 或 'ir'", mode);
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
            println!("\n=== AST抽象语法树 ===");
            println!("{:#?}", program);
        }
        Err(e) => {
            println!("\n✗ 语法分析失败:");
            println!("  {}", e);
        }
    }
}

fn run_ir_gen(input: &str) {
    println!("源程序:");
    println!("{}", input);

    // 词法分析
    let lexer = Lexer::new(input);
    let tokens = lexer.tokenize();
    println!("词法分析完成，共 {} 个Token", tokens.len() - 1);

    // 语法分析
    let mut parser = Parser::new(tokens);
    let program = match parser.parse() {
        Ok(p) => {
            println!("语法分析完成");
            p
        }
        Err(e) => {
            println!("\n✗ 语法分析失败:");
            println!("  {}", e);
            return;
        }
    };

    // 检查是否包含函数（实验三不支持）
    if !program.block.funcs.is_empty() {
        println!("\n实验三不支持函数声明，将只处理主程序部分");
    }

    // 生成四元式
    println!("开始生成中间代码\n");
    let (quads, symbol_table) = generate_ir(&program);

    // 打印符号表
    symbol_table.print();

    // 打印四元式
    println!(
        "{:5} {:8} {:12} {:12} {:12}",
        "序号", "操作", "arg1", "arg2", "result"
    );
    println!("{}", "-".repeat(60));
    for (i, quad) in quads.iter().enumerate() {
        println!("{}", quad.to_string(i));
    }

    println!("\n中间代码生成完成！共生成 {} 条四元式", quads.len());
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

        let (quads, _) = generate_ir(&program);

        // 应该生成至少3条四元式
        assert!(quads.len() >= 3);
    }

    #[test]
    fn test_if_ir() {
        let input = r#"
program test;
var x: integer;
begin
    read(x);
    if x > 0 then
        write(x)
    else
        write(0)
end.
        "#;

        let lexer = Lexer::new(input);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().unwrap();

        let (quads, _) = generate_ir(&program);

        // if语句应该包含条件跳转
        assert!(quads.iter().any(|q| matches!(q.op, ir::Op::Jz)));
    }

    #[test]
    fn test_while_ir() {
        let input = r#"
program test;
var i: integer;
begin
    i := 0;
    while i < 10 do
        i := i + 1
end.
        "#;

        let lexer = Lexer::new(input);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let program = parser.parse().unwrap();

        let (quads, _) = generate_ir(&program);

        // while循环应该包含跳转指令
        assert!(quads.iter().any(|q| matches!(q.op, ir::Op::Jmp)));
    }
}
