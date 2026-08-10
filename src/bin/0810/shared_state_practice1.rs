// ============================================
// 16.3 共享状态并发：Mutex / Arc 练习
// ============================================
// 综合运用：Mutex::new + lock + MutexGuard + Arc::new +
// Arc::clone + Arc<Mutex<T>> 三件套
//
// 只用 16.3 学过的内容
//
// 运行：cargo run --bin shared_state_practice1
// 注意：这个文件【没有】答案文件，做完贴给教练核对
// ============================================

use std::sync::{Arc, Mutex, mpsc};
use std::thread;

// ============================================
// 练习1：单线程用 Mutex（对应官网示例 16-12）
// ============================================
// 1. Mutex::new(42) 造一个装 42 的箱子
// 2. 在 { } 作用域里 lock().unwrap() 拿锁，打印里面的值
// 3. 改成 100，走出作用域后再打印整个 Mutex
//
// 预期输出：
//   锁里是：42
//   出了作用域：Mutex { data: 100, poisoned: false, .. }
//
// 做完回答：
//   a. lock() 返回 Result —— 什么时候会 Err？
//   b. 解锁是你写的吗？谁在帮你解锁？
// TODO 练习1：在这里实现
fn test1() {
    let a = Mutex::new(42);
    let val = a.lock().unwrap();
    println!("a-{}", val);
}

// ============================================
// 练习2：Arc 只读共享（demo2 那版）
// ============================================
// 1. Arc::new(String::from("共享的消息")) 造一个共享值
// 2. 开 3 个线程，各 Arc::clone 一张卡，都打印这个字符串
// 3. 主线程最后再打印一次（主线程也有卡）
//
// 预期输出：3 行一样的字符串 + 主线程 1 行
//
// 做完回答：
//   a. Arc::clone 复制的是什么？复制值了吗？
//   b. 为什么只读共享不用 Mutex？什么时候才必须加 Mutex？
// TODO 练习2：在这里实现
fn test2() {
    let share = Arc::new(String::from("共享消息"));
    let mut handles = vec![];
    for i in 0..3 {
        let s: Arc<String> = Arc::clone(&share);
        handles.push(thread::spawn(move || {
            println!("线程{} {}", i, s);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("主线程 {}", share);
}


// ============================================
// 练习3：Arc<Mutex<i32>> 计数器（thread_practice4 练习3 翻案）
// ============================================
// 你当初练习3 想干的事：4 个线程共享一个计数器，各 +1。
// 现在用 16.3 的三件套把它写成能跑的：
//   1. Arc::new(Mutex::new(0))
//   2. 循环 4 次：Arc::clone + thread::spawn(move || ...)
//   3. 线程里 lock().unwrap()，*guard += 1，出作用域自动解锁
//   4. join 所有句柄，主线程 lock 打印最终值
//
// 预期输出：result: 4
//
// 做完回答：
//   a. 只包 Mutex（不用 Arc）为什么不行？只包 Arc（不用 Mutex）为什么也不行？
//   b. 把 += 换成"读出来、+1、写回去"三步，中间 sleep 一下，会发生什么？
//      为什么有了 Mutex 就没事？
// TODO 练习3：在这里实现
fn test3() {
    let mut count = Mutex::new(100);
    let share = Arc::new(count);
    let mut handles = vec![];
    for i in 0..4 {
        let s = Arc::clone(&share);
        handles.push(thread::spawn(move || {
            let mut c = s.lock().unwrap();
            *c += 100;
            println!("thread-{}-change--{}", i, *c);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
}

// ============================================
// 练习4：综合 —— 共享求和（对比 join 版 / channel 版）
// ============================================
// 还是 1..=100 切 4 段，4 个线程各算一段的和。
// 但这次【不】用 join 拿返回值，也【不】用 channel 传消息，
// 而是共享一个 total，每个线程把自己那段的和累加进去：
//   *total.lock().unwrap() += 这段的和
//
// 预期输出：total: 5050
//
// 提示：
//   - chunks(25) 返回 &[i32]，老坑了，to_vec() 记得吗
//   - total 要先 Arc::new(Mutex::new(0))
//   - 每个线程 Arc::clone 一张卡 + move
//   - 最后 join 完，主线程 lock 打印 total
//
// 做完对比（重点）：
//   a. 同样是并行求和：join 版、channel 版、这版共享版，三版差在哪？
//   b. 如果这版【忘了加锁】（比如不用 Mutex 直接共享），Rust 会怎样？
//      这恰恰说明 Mutex 在防什么？
// TODO 练习4：在这里实现
fn test4() {
    let numbers: Vec<i32> = (1..=100).collect();
    let chunks = numbers.chunks(25);
    let mut total = Mutex::new(0);
    let shared = Arc::new(total);
    let mut handles = vec![];
    for chunk in chunks {
        let s = Arc::clone(&shared);
        let cur_chunk = chunk.to_vec();
        handles.push(thread::spawn(move || {
            let mut total = s.lock().unwrap();
            let mut sum = 0;
            for i in cur_chunk {
                sum += i;
            }
            *total += sum;
            println!("total=={}", total);
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("total--{:?}", *shared);
}

fn main() {
    // 四个练习按顺序写在这里（或者拆成函数也行，怎么顺怎么来）
    // test1();
    // test2();
    // test3();
    test4();
}
