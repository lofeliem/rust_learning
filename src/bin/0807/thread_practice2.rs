// ============================================
// 16.1 线程与 move 闭包：复现 E0373 错误链（观察型练习）
// ============================================
// 新知识点：
//
// 1. 闭包捕获主线程的变量时，Rust 默认【借用】，不会拿走所有权
// 2. thread::spawn 的闭包跑在另一个线程，Rust 无法保证引用一直有效 → E0373
// 3. move 关键字强制闭包【拿走所有权】→ 编译通过
// 4. move 之后主线程再想用该变量 → E0382（use of moved value）
//
// 编译：cargo build --bin thread_practice2
// ============================================

use std::thread;

// 当前代码：闭包用了主线程的 v，但【没有】 move。
// 按步骤操作（每一步都在当前文件上改）：
//
//   step1：直接 cargo build，把报错贴出来
//          （错误码是多少？E0373 的 help 提示怎么说的？）
//
//   step2：给闭包加上 move，改成 thread::spawn(move || { ... })，
//          编译应该通过。
//          然后【在 handle.join().unwrap(); 之后】加一行：
//              println!("{:?}", v);
//          再编译，把新报错贴出来（错误码带 E0382）。
//
//   step3：总结：为什么 Rust 第一次拒绝、第二次也拒绝，
//          但两次拒绝的理由不一样？（Hint：借用 vs 所有权）
fn main() {
    let v = vec![1, 2, 3];

    let handle = thread::spawn(move || {
        println!("Here's a vector: {:?}", v);
    });

    handle.join().unwrap();
}
