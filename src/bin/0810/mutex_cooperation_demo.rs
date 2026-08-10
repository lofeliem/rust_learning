// ============================================
// 16.3 线程怎么和 Arc<Mutex> 配合 —— 看得见的排队
// ============================================
// 运行：cargo run --bin mutex_cooperation_demo
//
// 4 个线程抢一把锁,打印每一步,让你亲眼看到：
//   "想改"可以同时出现(大家都在排队)
//   "拿到锁了"永远只有一个(同一时刻只有一个人)
// ============================================

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // 第0步:主线程造"上锁的箱子",手里第一张卡
    let counter = Arc::new(Mutex::new(0));

    let mut handles = vec![];

    // 第1步:循环 4 次,发卡 + move 送进线程
    for i in 0..4 {
        let c = Arc::clone(&counter); // 发一张新卡
        handles.push(thread::spawn(move || {
            // 第2步:线程拿着卡,想改,先 lock() 排队
            println!("线程{}：想改，排队等锁……", i);
            let mut guard = c.lock().unwrap();

            // 第3步:拿到锁,改,故意拖 300ms 让排队看得见
            println!("线程{}：拿到锁了！开始改", i);
            *guard += 1;
            thread::sleep(Duration::from_millis(300));
            println!("线程{}：改完，自动还锁", i);
            // 出作用域,guard 被丢,钥匙自动还 → 下一个人才能进
        }));
    }

    // 第4步:主线程 join,等所有人干完
    for h in handles {
        h.join().unwrap();
    }

    // 第5步:主线程自己拿锁,读最终结果
    println!(
        "全部干完，主线程拿锁看结果：{}",
        *counter.lock().unwrap()
    );
}
