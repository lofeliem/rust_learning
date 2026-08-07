// ============================================
// 16.1 综合挑战：三个线程各算各的（编码题）
// ============================================
// 用到 16.1 的全部知识点：spawn + join + move 闭包
//
// 任务：sums 里有三个数，为每个数开一个线程，
//       每个线程算 1 + 2 + ... + n 的和并打印。
//
// 运行：cargo run --bin thread_practice3
// 要求输出类似：
//   sum of 1..=10 = 55
//   sum of 1..=20 = 210
//   sum of 1..=30 = 465
// ============================================

use std::thread;

fn main() {
    let sums = vec![10, 20, 30];
    let mut handles = vec![];
    for n in sums {
        handles.push(thread::spawn(move|| {
            let mut sum = 0;
            for i in 1..=n {
                sum += i;
            }
            println!("sum of 1..={} = {}", n, sum);
        }))        
    }

    for spawn in handles {
        spawn.join().unwrap()
    }

    // TODO 1：为 sums 里的每个数各 spawn 一个线程
    //   每个闭包要打印 "sum of 1..=n = xxx"
    //   提示：for 循环里 spawn，注意闭包捕获方式

    // TODO 2：每个线程都要 join，保证三个都跑完

    // 三个坑（都得用 16.1 的知识解决）：
    //   a. 闭包里要用 n，但 n 来自主线程的 sums —— 不处理就是 E0373
    //   b. 三个线程各自拿各自的 n，怎么让每个闭包拿到自己的那份？
    //      （想想所有权：把每个 n 都 move 进闭包，主线程还要继续用 sums 怎么办？）
    //   c. 主线程凭什么保证它们都跑完？
}

// 实在做不出来时再看：src/bin/0807/thread_practice3_answer.rs
