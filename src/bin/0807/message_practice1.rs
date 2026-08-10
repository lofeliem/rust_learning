// ============================================
// 16.2 消息传递：channel 综合练习
// ============================================
// 综合运用：mpsc::channel + tx.send + rx.recv +
// for received in rx + tx.clone() + 所有权转移（E0382）
//
// 只用 16.2 学过的内容，不许用 Arc / Mutex（那是 16.3 的内容）
//
// 运行：cargo run --bin message_practice1
// 注意：这个文件【没有】答案文件，做完贴给教练核对
// ============================================

use core::num;
use std::slice::Chunks;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

// ============================================
// 练习1：发一条消息，主线程接收（官网示例 16-7 / 16-8）
// ============================================
// 1. mpsc::channel() 创建通道，得到 (tx, rx)
// 2. 新线程 move 拿走 tx，发一条 String::from("hi")
// 3. 主线程用 rx.recv().unwrap() 接收并打印
//
// 预期输出：Got: hi
//
// 做完回答：
//   a. send 返回 Result<T, E> —— 什么时候会 Err？
//   b. recv 是【阻塞】的 —— 阻塞是什么意思？
fn main() {
    // TODO 练习1：在这里实现
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        // thread::sleep(Duration::from_secs(2));
        tx.send("hi").unwrap();
    });

    let res = rx.recv().unwrap();
    println!("11{}", res);


    // ============================================
    // 练习2：发多个值 + 把 rx 当迭代器（官网示例 16-10）
    // ============================================
    // 新线程发 4 条消息（hi / from / the / thread），
    // 每条之间 sleep 1 秒；主线程用 for received in rx 全收。
    //
    // 预期输出：每秒一行，一共 4 行
    //   Got: hi
    //   Got: from
    //   Got: the
    //   Got: thread
    //
    // 做完回答：
    //   a. 主线程的 for 循环凭什么会【结束】？通道什么时候关闭？
    //   b. 把 sleep 去掉，输出会变成什么样？为什么？
    // TODO 练习2：在这里实现
    // let (tx, rx) = mpsc::channel();
    // let tx1 = tx.clone();
    // thread::spawn(move || {
    //     let vec: Vec<String> = vec!["hi".into(), "from".into(), "the".into(), "thread".into()];
    //     for string in vec {
    //         let s = string.clone();
    //         tx1.send(s).unwrap();
    //         thread::sleep(Duration::from_secs(1));
    //     }
    // });

    // for received in rx {
    //     println!("-{}", received);
    // }

    // ============================================
    // 练习3：所有权转移实验（官网示例 16-9）
    // ============================================
    // 新线程里：send(val) 发完之后，再 println!("{}", val) 试试。
    // 编译，把报错贴给教练。
    //
    // 思考：
    //   a. 错误码是什么？
    //   b. send 对传进去的参数做了什么？（Hint：所有权）
    //   c. Rust 为什么【故意】不让你发完再用？它在防什么？
    // TODO 练习3：动手试，贴报错

    // ============================================
    // 练习4：多生产者（官网示例 16-11）
    // ============================================
    // 两个新线程，各发 4 条消息到【同一个】接收端。
    // 用 tx.clone() 复制出第二个发送端。
    //
    // 预期：一共收到 8 条，顺序【不确定】
    //
    // 做完回答：
    //   a. mpsc 是哪个词的缩写？为什么叫这个名字？
    //   b. 通道什么时候才关闭？只有一个发送端被丢下行不行？
    // TODO 练习4：在这里实现
    let (tx, rx) = mpsc::channel();
    let tx1 = tx.clone();
    thread::spawn(move || {
        for i in 0..4 {
            let str = format!("times1-{}", i);
            println!("loop for {} {:?}", i, str);
            tx1.send(str).unwrap();
        }
    });
    thread::spawn(move || {
        for i in 0..4 {
            let str = format!("times2-{}", i);
            println!("loop2 for {} {:?}", i, str);
            tx.send(str).unwrap();
        }
    });

    for received in rx {
        println!("received--{:?}", received);
    }

    // ============================================
    // 练习5：综合 —— 并行求和，channel 版
    // ============================================
    // 把 thread_practice4 的练习1（并行求和）用 channel 重写：
    //   1. numbers = 1..=100，chunks(25) 切成 4 段
    //   2. 4 个线程各算一段的和，把和【send】给主线程
    //   3. 主线程从 rx 收 4 个和，加总打印
    //
    // 预期输出：total: 5050
    //
    // 提示：
    //   - chunks(25) 返回 &[i32]，是借用 → 不能直接 move 进线程
    //     （thread_practice4 练习1 的坑，to_vec() 还记得吗）
    //   - 每个线程都要有自己的 tx？想想 mpsc 怎么创建多个生产者
    //   - 收的时候：用 for received in rx，还是收固定 4 次？
    //     想想两者各自什么时候结束、有什么区别
    //
    // 做完对比：
    //   a. thread_practice4 练习1 的 join 版和这里的 channel 版，代码差在哪？
    //   b. 如果 4 段【不是同时算完】，join 版和 channel 版各要等谁？
    // TODO 练习5：在这里实现
    let (tx, rx) = mpsc::channel();
    let numbers: Vec<i32> = (1..=100).collect();
    let chunks = numbers.chunks(25);
    for chunk in chunks {
        let cur_chunk = chunk.to_vec();
        let tx = tx.clone();
        thread::spawn(move || {
            let mut sum = 0;
            for i in cur_chunk { sum += i; }
            tx.send(sum).unwrap();
        });
    }
    drop(tx);
    let mut total1 = 0;
    for received in rx {
        total1 += received;
        println!("aaa---{}", received)
    };
    println!("toto {}", total1);
}
