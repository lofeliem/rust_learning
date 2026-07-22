// ============================================
// HashMap 入门 — 答案
// ============================================

// use std::collections::HashMap;
use std::collections::HashMap;
// ============================================
// 练习1：单词本
// ============================================
// 创建一个中英对照表，查询英文对应的中文

#[allow(dead_code)]
fn lookup(map: &HashMap<&str, &str>, english: &str) {
    match map.get(english) {
        Some(chinese) => println!("{} → {}", english, chinese),
        None => println!("没找到 {}", english),
    }
}

// --- 答案 ---
#[allow(dead_code)]
fn ex1_wordbook() {
    let mut book = HashMap::new();
    book.insert("apple", "苹果");
    book.insert("book", "书");
    book.insert("cat", "猫");
    book.insert("dog", "狗");

    lookup(&book, "apple");
    lookup(&book, "cat");
    lookup(&book, "hello");
}

// ============================================
// 练习2：成绩累加
// ============================================
// 同一个学生多次考试，用 HashMap 统计总分
// 数据：[(名字, 分数), ...]

// --- 答案 ---
#[allow(dead_code)]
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

    let mut total: HashMap<&str, u32> = HashMap::new();

    for (name, score) in &records {
        let entry = total.entry(name).or_insert(0);
        *entry += score;
    }

    for (name, score) in &total {
        println!("{} 总分: {}", name, score);
    }
    // 预期：张三 253, 李四 160, 王五 155
}

// ============================================
// 练习3：投票统计
// ============================================
// 从投票列表统计每个选项得票数

// --- 答案 ---
#[allow(dead_code)]
fn ex3_vote() {
    let votes = vec![
        "rust", "python", "rust", "java", "python",
        "rust", "go", "java", "rust", "python",
    ];

    let mut count: HashMap<&str, u32> = HashMap::new();

    for lang in &votes {
        let entry = count.entry(lang).or_insert(0);
        *entry += 1;
    }

    println!("=== 投票结果 ===");
    // 用 for 遍历打印（无序）
    for (lang, c) in &count {
        println!("{}: {} 票", lang, c);
    }

    // 找最高票
    let winner = count.iter().max_by_key(|(_, c)| *c);
    if let Some((lang, c)) = winner {
        println!("🏆 最高票: {} ({} 票)", lang, c);
    }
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
