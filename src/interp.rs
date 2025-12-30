use crate::ir::{Op, Quad};
use std::collections::HashMap;
use std::io::{self, Write};

// ========== 运行时栈帧 ==========

#[derive(Debug, Clone)]
struct Frame {
    locals: HashMap<String, i64>, // 局部变量 + 参数
    ret_ip: usize,                // 返回地址
    ret_var: String,              // 返回值存储位置
}

impl Frame {
    fn new(ret_ip: usize, ret_var: String) -> Self {
        Self {
            locals: HashMap::new(),
            ret_ip,
            ret_var,
        }
    }

    fn set(&mut self, name: &str, value: i64) {
        self.locals.insert(name.to_string(), value);
    }

    fn get(&self, name: &str) -> Option<i64> {
        self.locals.get(name).copied()
    }
}

// ========== 解释器 ==========

pub struct Interpreter {
    quads: Vec<Quad>,
    func_entries: HashMap<String, usize>,
    func_params: HashMap<String, String>, // 函数名 -> 参数名
    stack: Vec<Frame>,                    // 运行时栈
    ip: usize,                            // 指令指针
}

impl Interpreter {
    pub fn new(
        quads: Vec<Quad>,
        func_entries: HashMap<String, usize>,
        func_params: HashMap<String, String>,
    ) -> Self {
        // 创建全局帧（主程序）
        let global_frame = Frame::new(0, String::new());

        Self {
            quads,
            func_entries,
            func_params,
            stack: vec![global_frame],
            ip: 0,
        }
    }

    // ========== 主执行循环 ==========

    pub fn run(&mut self) {
        // 跳过函数定义，从主程序开始
        // 假设函数都在前面，主程序在后面
        // 或者通过特殊标记来识别主程序入口

        while self.ip < self.quads.len() {
            let quad = self.quads[self.ip].clone();

            // 调试输出（可选）
            // println!("[{}] {:?}", self.ip, quad);

            self.execute_quad(&quad);
        }
    }

    // ========== 执行单条四元式 ==========

    fn execute_quad(&mut self, quad: &Quad) {
        match &quad.op {
            // 算术运算
            Op::Add => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, left + right);
                self.ip += 1;
            }
            Op::Sub => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, left - right);
                self.ip += 1;
            }
            Op::Mul => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, left * right);
                self.ip += 1;
            }
            Op::Div => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                if right == 0 {
                    panic!("运行时错误：除数为零");
                }
                self.set_var(&quad.result, left / right);
                self.ip += 1;
            }

            // 关系运算
            Op::Lt => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, if left < right { 1 } else { 0 });
                self.ip += 1;
            }
            Op::Le => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, if left <= right { 1 } else { 0 });
                self.ip += 1;
            }
            Op::Gt => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, if left > right { 1 } else { 0 });
                self.ip += 1;
            }
            Op::Ge => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, if left >= right { 1 } else { 0 });
                self.ip += 1;
            }
            Op::Eq => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, if left == right { 1 } else { 0 });
                self.ip += 1;
            }
            Op::Ne => {
                let left = self.eval(&quad.arg1);
                let right = self.eval(&quad.arg2);
                self.set_var(&quad.result, if left != right { 1 } else { 0 });
                self.ip += 1;
            }

            // 赋值
            Op::Assign => {
                let value = self.eval(&quad.arg1);
                self.set_var(&quad.result, value);
                self.ip += 1;
            }

            // 跳转
            Op::Jmp => {
                let target = quad.result.parse::<usize>().unwrap();
                self.ip = target;
            }
            Op::Jz => {
                let cond = self.eval(&quad.arg1);
                if cond == 0 {
                    let target = quad.result.parse::<usize>().unwrap();
                    self.ip = target;
                } else {
                    self.ip += 1;
                }
            }
            Op::Jnz => {
                let cond = self.eval(&quad.arg1);
                if cond != 0 {
                    let target = quad.result.parse::<usize>().unwrap();
                    self.ip = target;
                } else {
                    self.ip += 1;
                }
            }

            // 输入输出
            Op::Read => {
                print!("请输入 {}: ", quad.result);
                io::stdout().flush().unwrap();

                let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();

                let value = input.trim().parse::<i64>().expect("输入必须是整数");

                self.set_var(&quad.result, value);
                self.ip += 1;
            }
            Op::Write => {
                let value = self.eval(&quad.arg1);
                println!("{}", value);
                self.ip += 1;
            }

            // 函数调用
            Op::Call => {
                let func_name = &quad.arg1;
                let arg_value = self.eval(&quad.arg2);
                let ret_var = &quad.result;

                // 查找函数入口
                let entry = *self
                    .func_entries
                    .get(func_name)
                    .expect(&format!("未定义的函数: {}", func_name));

                // 查找函数的参数名
                let param_name = self
                    .func_params
                    .get(func_name)
                    .expect(&format!("函数 {} 没有参数信息", func_name));

                // 创建新栈帧
                let mut new_frame = Frame::new(self.ip + 1, ret_var.clone());

                // 使用实际的参数名传递参数
                new_frame.set(param_name, arg_value);

                // 压栈
                self.stack.push(new_frame);

                // 跳转到函数入口
                self.ip = entry;
            }

            // 函数返回
            Op::Ret => {
                let ret_value = self.eval(&quad.arg1);

                // 弹出当前栈帧
                let frame = self.stack.pop().expect("栈帧不应为空");

                // 如果还有栈帧（不是全局帧），则返回
                if !self.stack.is_empty() {
                    // 将返回值存储到调用者的返回变量中
                    if !frame.ret_var.is_empty() {
                        self.set_var(&frame.ret_var, ret_value);
                    }

                    // 返回到调用点
                    self.ip = frame.ret_ip;
                } else {
                    // 已经是全局帧，程序结束
                    self.ip = self.quads.len();
                }
            }

            Op::Param => {
                // 传参指令（可选，当前实现中在Call中直接处理）
                self.ip += 1;
            }
        }
    }

    // ========== 辅助函数 ==========

    // 求值：可能是常量、变量或临时变量
    fn eval(&self, name: &str) -> i64 {
        // 尝试解析为常量
        if let Ok(n) = name.parse::<i64>() {
            return n;
        }

        // 从当前栈帧查找变量
        if let Some(value) = self.current_frame().get(name) {
            return value;
        }

        // 如果不在当前帧，从全局帧查找
        if self.stack.len() > 1 {
            if let Some(value) = self.stack[0].get(name) {
                return value;
            }
        }

        panic!("未定义的变量或临时变量: {}", name);
    }

    // 设置变量值
    fn set_var(&mut self, name: &str, value: i64) {
        let idx = self.stack.len() - 1;
        self.stack[idx].set(name, value);
    }

    // 获取当前栈帧
    fn current_frame(&self) -> &Frame {
        self.stack.last().expect("栈不应为空")
    }
}

// ========== 公共接口 ==========

pub fn interpret(
    quads: Vec<Quad>,
    func_entries: HashMap<String, usize>,
    func_params: HashMap<String, String>,
) {
    // 找到主程序的起始位置（跳过所有函数定义）
    let main_start = if func_entries.is_empty() {
        0
    } else {
        // 主程序应该在所有函数定义之后
        // 找到最大的函数入口地址
        let max_func_end = func_entries
            .values()
            .map(|&entry| {
                // 找到该函数的ret指令位置
                for i in entry..quads.len() {
                    if matches!(quads[i].op, Op::Ret) {
                        return i + 1;
                    }
                }
                entry
            })
            .max()
            .unwrap_or(0);

        max_func_end
    };

    let mut interp = Interpreter::new(quads, func_entries, func_params);
    interp.ip = main_start;

    println!("\n=== 开始执行程序 ===\n");
    interp.run();
    println!("\n=== 程序执行完毕 ===");
}
