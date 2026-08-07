// ============================================
// 16.1 综合挑战：多线程并行计算
// ============================================
// 综合运用：spawn + move + join + join 的返回值 + Vec / slice
// 只用 16.1 学过的内容，不许用 Arc / Mutex（那是 16.3 的内容）
//
// 运行：cargo run --bin thread_practice4
// 注意：这个文件【没有】答案文件，做完贴给教练核对
// ============================================

use core::num;
use std::thread;

// ============================================
// 练习1：多线程并行求和（join 拿回返回值）
// ============================================
// 给一个 Vec<i32>（1..=100），分成 4 段，每段开一个线程求和，
// 每个线程把和【作为闭包返回值】交回来，主线程把 4 个和加总打印。
//
// 要求：
//   1. 用 .chunks(25) 把 100 个数切成 4 段（返回的是 &[i32] 切片）
//   2. 每个线程用 move 闭包，各自拿走自己那一段
//   3. 用 handle.join().unwrap() 拿回每段的和
//      —— join() 返回 Result<T, _>，Ok 里的 T 就是闭包的返回值！
//   4. 不许把整个 vec move 进闭包（想想为什么）
//
// 预期输出：总数 = 5050（1+2+...+100）
//
// 做完后口头回答：
//   a. 为什么每段用切片（&[i32]），而不是把整个 vec move 进 4 个闭包？
//      move 进第一个闭包之后，剩下的闭包还能用 vec 吗？
//   b. 闭包的最后一行表达式就是返回值，你写的是什么？
fn main() {
    let numbers: Vec<i32> = (1..=100).collect();
    // TODO 练习1：在这里实现多线程并行求和
    let chunks = numbers.chunks(25);
    let mut handles = vec![];
    for chunk in chunks {
        let cur_chunk = chunk.to_vec();
        handles.push(thread::spawn(move || {
            let mut sum = 0;
            for i in cur_chunk {
                sum += i;
            }
            sum
        }))
    }

    let mut total = 0;
    for spawn in handles {
        let res = spawn.join().unwrap();
        println!("res-{}", res);
        total += res;
    }
    println!("total:{}", total);

    // ============================================
    // 练习2：多线程找最大值（处理空段）
    // ============================================
    // 还是 numbers，分 4 段，每段找最大值返回，主线程汇总出全局最大值。
    //
    // 要求：
    //   1. 每段返回 Option<i32>（段是空的就返回 None）
    //   2. join().unwrap() 拿回 Option，再处理
    //   3. 思考：为什么这里要返回 Option？chunks 分出来的段可能为空吗？
    //   4. 你能不能让每段返回 i32 而不是 Option？代价是什么？
    //
    // 预期输出：全局最大值 = 100
    // TODO 练习2：在这里实现
    let chunks1 = numbers.chunks(25);
    let mut handles1 = vec![];
    for chunk in chunks1 {
        let cur_chunk = chunk.to_vec();
        handles1.push(thread::spawn(move || {
            let mut largest = 0;
            for i in cur_chunk {
                if largest < i {
                    largest = i;
                }
            }
            Some(largest)
        }))
    }
    let mut largest = 0;
    for spawn in handles1 {
        if let Some(res) = spawn.join().unwrap() {
            println!("largest-{}", res);
            if largest < res {
                largest = res;
            }
        }
    }
    println!("total:{}", largest);

    // ============================================
    // 练习3：所有权思考题（动手试 + 读报错）
    // ============================================
    // 想象你要开 4 个线程【共享同一个】计数器，每个线程都往里面 +1。
    //
    // 步骤：
    //   1. 先猜：用 16.1 学的 move，能做到"4 个线程共享一个变量"吗？为什么？
    //      （Hint：move 是"转让所有权"，转给第一个线程后，第二、三、四个还能用吗？）
    //   2. 动手写出来，编译，把第一个报错贴给教练（错误码是什么？）
    //   3. Rust 这样拒绝，是在保护你防什么？
    //      提示：两个线程同时读-改-写同一个数，会发生什么？（回顾 16.1 开头讲的"竞争状态"）
    //   4. 你预感到：需要一个"多个线程都能访问同一份数据"的机制——
    //      这正是 16.3 的 Arc + Mutex 要解决的问题。先在这里踩个坑，后面学起来更香。
    // TODO 练习3：动手试，把编译错误贴给教练
}
