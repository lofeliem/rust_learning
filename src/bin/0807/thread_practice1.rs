// ============================================
// 16.1 线程基础：spawn + join（观察型练习）
// ============================================
// 新知识点：
//
// 1. thread::spawn(闭包) — 创建新线程，闭包里是新线程的代码
// 2. 主线程结束时，spawn 的线程也会结束（不管有没有跑完）
// 3. thread::sleep(Duration::from_millis(1)) — 睡 1 毫秒，给别的线程机会
// 4. JoinHandle::join() — 阻塞当前线程，直到该线程结束
// 5. join 放在哪里，决定了线程是否真的"同时"运行
//
// 运行：cargo run --bin thread_practice1
// ============================================

use std::thread;
use std::time::Duration;

// ============================================
// 练习1：主线程结束会杀掉新线程（官网示例 16-1）
// ============================================
// 这段代码没有调用 join。
// 运行它，然后回答：
//   Q1. 新线程实际打印到了几？它想打印到几？
//   Q2. 官网说这个程序的输出"每次可能略有不同"。为什么？
// 提示：多跑几次（cargo run），看输出是否变化。

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    // handle.join().unwrap();

    for i in 1..5 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }

    // ============================================
    // 练习2：join 放在不同位置（官网示例 16-2）
    // ============================================
    // 第一步：把下面的 join 取消注释，跑一次（版本 A：join 在循环之后）
    // 第二步：把 join 那行移到主线程 for 循环的【前面】，跑一次（版本 B）
    // 回答：
    //   Q3. 哪个版本的两个线程真正"同时"运行？ A:放在后面的时候
    //   Q4. 版本 B 的输出为什么不交替？ 
    //       用官网原话里的"阻塞（Blocking）"这个词来解释。
    //. A: 阻塞当前新进程了吧，但是主线程还没执行
    handle.join().unwrap();
}

// 参考：练习2 版本 B 长这样（自己改 main 里代码，不要照抄）
//
// fn main_b_version() {
//     let handle = thread::spawn(|| {
//         for i in 1..10 {
//             println!("hi number {} from the spawned thread!", i);
//             thread::sleep(Duration::from_millis(1));
//         }
//     });
//
//     handle.join().unwrap();  // ← join 放到了循环【前面】
//
//     for i in 1..5 {
//         println!("hi number {} from the main thread!", i);
//         thread::sleep(Duration::from_millis(1));
//     }
// }
