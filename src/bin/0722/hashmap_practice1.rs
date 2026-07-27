// ============================================
// HashMap 入门
// ============================================
// 先看几个基础用法：
//
// 创建：HashMap::new()
// 插入：map.insert(key, value)
// 读取：map.get(&key)       → Option<&V>
// 遍历：for (k, v) in &map {}
//
// 重点：entry + or_insert
//   let entry = map.entry(key).or_insert(0);  // 没有就插入0
//   *entry += 1;                              // 有就在原值上加
//
// ============================================

use std::collections::HashMap;

// ============================================
// 练习1：单词本
// ============================================
// 创建一个中英对照表，插入几个单词，然后查询
//
// 要求：
// 1. 创建一个 HashMap<&str, &str>
// 2. 插入至少 3 对英中单词（比如 apple→苹果）
// 3. 用 get() 查询几个词并打印结果
//
// 提示：查不到时 get() 返回 None

fn ex1_wordbook() {
    // TODO: 创建一个 HashMap，插入单词，查询并打印
    let mut map: HashMap<&str, &str> = HashMap::new();
    map.insert("apple1", "苹果1");
    map.insert("apple2", "苹果2");
    map.insert("apple3", "苹果3");
    match map.get("apple1") {
        Some(v) => println!("{}", v),
        None => println!("无数据")
    }
    match map.get("apple3") {
        Some(v) => println!("{}", v),
        None => println!("无数据")
    }
    match map.get("apple2") {
        Some(v) => println!("{}", v),
        None => println!("无数据")
    }
}

// ============================================
// 练习2：成绩累加
// ============================================
// 同一个学生多次考试，用 HashMap 统计每个学生的总分。
//
// 数据是一个 Vec，每项是 (名字, 分数)：
//   [("张三", 85), ("李四", 72), ("张三", 90), ...]
// 张三出现多次，要把他的分数累加起来。
//
// 提示：用 entry(name).or_insert(0) 拿到一个 &mut u32，
//       然后 *entry += score

fn ex2_score_sum() {
    let records = vec![
        ("张三", 85),
        ("李四", 72),
        ("张三", 90),
        ("王五", 60),
        ("李四", 88),
        ("张三", 78),
        ("王五", 95),
    ];

    // TODO: 统计总分并打印
    let mut map = HashMap::new();
    for record in records {
        let entry = map.entry(record.0).or_insert(0);
        *entry += record.1;
    }
    let mut total = 0;
    for (key, value) in &map {
        println!("{}-{}", key, value);
    }
}

// ============================================
// 练习3：投票统计
// ============================================
// 从 Vec 中统计每个选项得票数，并找出最高票。
//
// 数据：
//   ["rust", "python", "rust", "java", "python",
//    "rust", "go", "java", "rust", "python"]
//
// 要求：
// 1. 用 HashMap 统计每个语言多少票
// 2. 用 for 遍历打印结果
// 3. 用 iter().max_by_key(|(_, c)| *c) 找最高票
//
// 提示：
//   count.entry(lang).or_insert(0)  ← lang 是 &&str（因为遍历 &Vec）
//   如果报类型错误，试试 count.entry(*lang).or_insert(0)

fn ex3_vote() {
    let votes = vec![
        "rust", "python", "rust", "java", "python",
        "rust", "go", "java", "rust", "python",
    ];

    // TODO: 统计票数、打印、找最高票
    let mut map = HashMap::new();
    for vote in votes {
        let entry = map.entry(vote).or_insert(0);
        *entry += 1;
    }
    let mut biggest = 0;
    let mut cur = "";
    for (key, value) in &map {
        if *value > biggest {
            biggest = *value;
            cur = key;
        }
    }
    println!("最多票是-{},{}", cur, biggest);
}

// ============================================
// 主函数
// ============================================
fn main() {
    println!("=== 练习1：单词本 ===");
    ex1_wordbook();

    println!("\n=== 练习2：成绩累加 ===");
    ex2_score_sum();

    println!("\n=== 练习3：投票统计 ===");
    ex3_vote();
}
