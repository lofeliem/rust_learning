// ============================================
// 16.3 最直观的三个小示例：Mutex / Arc 到底在干嘛
// ============================================
// 运行：cargo run --bin mutex_arc_demo
//
// 三个 demo 依次跑：
//   demo1：Mutex 单独用 —— 锁怎么拿、怎么自动还
//   demo2：Arc 单独用 —— 让 4 个线程都够得着同一个值（只读）
//   demo3：Arc + Mutex —— 4 个线程共享计数器，每人 +1
// ============================================

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    demo1_mutex_alone();
    demo2_arc_share();
    demo3_arc_mutex_counter();
}

// 1. Mutex 单独用：看"锁"这个动作
fn demo1_mutex_alone() {
    println!("========== 1. Mutex 单独用 ==========");
    let m = Mutex::new(5);
    println!("创建 Mutex，里面存着 5。直接打印它：{:?}", m);
    println!("注意：它是个箱子，不是数字本身。");

    {
        let mut guard = m.lock().unwrap(); // ① 拿钥匙（阻塞，直到拿到）
        println!("  拿到锁了！通过 guard 看里面：{}", *guard);
        *guard = 6; // ② 通过 guard 改里面的值
        println!("  改成了 {}", *guard);
    } // ③ 离开作用域，guard 被 drop，钥匙自动还回去

    println!("出了作用域，锁自动释放了，再看：{:?}", m);
    println!();
}

// 2. Arc 单独用：让 4 个线程都"够得着"同一个 String
fn demo2_arc_share() {
    println!("========== 2. Arc 单独用：共享（只读）==========");
    let shared = Arc::new(String::from("大白板上的内容"));

    let mut handles = vec![];
    for i in 0..4 {
        let s = Arc::clone(&shared); // 每人发一张"地址卡"，不是复制内容
        handles.push(thread::spawn(move || {
            println!(
                "  线程{} 内容：{}   （地址 {:p}）",
                i, s, s.as_ptr()
            );
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    println!("主线程还有一张卡，照样能读：{}", shared);
    println!("4 个线程打印的【地址】都一样 → 它们读的是同一个 String，不是 4 份。");
    println!("只读所以安全，不需要锁。");
    println!();
}

// 3. Arc + Mutex：4 个线程共享一个计数器，每人 +1
fn demo3_arc_mutex_counter() {
    println!("========== 3. Arc + Mutex：共享且要改 ==========");
    let counter = Arc::new(Mutex::new(0)); // 给 0 上锁，然后发地址卡

    let mut handles = vec![];
    for _ in 0..4 {
        let c = Arc::clone(&counter); // 每人一张卡
        handles.push(thread::spawn(move || {
            let mut num = c.lock().unwrap(); // 拿钥匙，才能碰里面的值
            *num += 1; // 改
            // 出作用域，钥匙自动还
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    println!("4 个线程各 +1，结果：{}", *counter.lock().unwrap());
    println!("如果不是 4，说明加丢了 —— 这正是 Mutex 要防的竞争。");
}
