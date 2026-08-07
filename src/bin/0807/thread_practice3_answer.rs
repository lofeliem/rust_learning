// ============================================
// 16.1 综合挑战：三个线程各算各的 —— 参考答案
// ============================================
// 运行：cargo run --bin thread_practice3_answer
// ============================================

use std::thread;

fn main() {
    let sums = vec![10, 20, 30];

    // 关键：for 循环里把 n【move】进闭包。
    // 每次循环都产生一个新的 n（迭代出的值），
    // 所以三个闭包各自拥有自己的 n，互不冲突，也不会借用 sums。
    let mut handles = vec![];
    for n in sums {
        handles.push(thread::spawn(move || {
            // n 在这里是闭包自己的，可以安全使用
            let sum: i32 = (1..=n).sum();
            println!("sum of 1..={} = {}", n, sum);
        }));
    }

    // 逐个 join，保证三个线程都跑完，主线程才结束
    for handle in handles {
        handle.join().unwrap();
    }
}
