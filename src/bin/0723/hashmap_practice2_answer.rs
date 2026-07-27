// ============================================
// HashMap 进阶 — 答案
// ============================================

use std::collections::HashMap;

// ============================================
// 练习1：通讯录 — HashMap 的值是 Vec
// ============================================
// 一个人可以有多个电话号码

fn ex1_contacts() {
    let mut contacts: HashMap<&str, Vec<String>> = HashMap::new();

    // 给张三加两个号码
    let entry = contacts.entry("张三").or_insert(Vec::new());
    entry.push("13800138001".to_string());
    entry.push("13800138002".to_string());

    // 给李四加一个号码（简写：链式调用）
    contacts
        .entry("李四")
        .or_insert(Vec::new())
        .push("13900139001".to_string());

    // 给张三再加一个号码
    contacts
        .entry("张三")
        .or_insert(Vec::new())
        .push("13800138003".to_string());

    // 打印
    for (name, phones) in &contacts {
        println!("{}: {:?}", name, phones);
    }
}

// ============================================
// 练习2：库存管理 — insert 覆盖 vs entry 累加
// ============================================
// 出入库操作：
// - 补货 → 数量增加（累加）
// - 调价 → 价格覆盖（不是累加）

#[derive(Debug)]
struct Product {
    quantity: u32,   // 库存数量
    price: u32,      // 单价（分）
}

fn ex2_inventory() {
    let mut inventory: HashMap<&str, Product> = HashMap::new();

    // 入库：新商品 → insert
    inventory.insert("苹果", Product { quantity: 100, price: 500 });
    inventory.insert("香蕉", Product { quantity: 50, price: 300 });

    // 补货：苹果到货 30 箱 → 累加 quantity，不覆盖 price
    if let Some(p) = inventory.get_mut("苹果") {
        p.quantity += 30;
    }

    // 调价：苹果涨价 → 覆盖 price
    if let Some(p) = inventory.get_mut("苹果") {
        p.price = 550;
    }

    // 补货：香蕉到货 20 箱
    if let Some(p) = inventory.get_mut("香蕉") {
        p.quantity += 20;
    }

    // 打印
    for (name, product) in &inventory {
        println!("{}: {:?}", name, product);
    }
}

// ============================================
// 练习3：单词分组 — 按首字母分类
// ============================================
// 给一组单词，按首字母分组

fn ex3_group_words() {
    let words = vec![
        "apple", "banana", "avocado", "blueberry", "cherry",
        "cranberry", "apricot", "blackberry", "grape",
    ];

    let mut groups: HashMap<char, Vec<&str>> = HashMap::new();

    for word in &words {
        // 取首字母
        let first = word.chars().next().unwrap();
        // 分组：如果该字母组不存在就建空 Vec，然后把单词 push 进去
        groups.entry(first).or_insert(Vec::new()).push(*word);
    }

    // 打印结果（按字母排序）
    let mut letters: Vec<_> = groups.keys().collect();
    letters.sort();
    for letter in letters {
        println!("{}: {:?}", letter, groups[letter]);
    }
}

fn main() {
    println!("=== 练习1：通讯录 ===");
    ex1_contacts();

    println!("\n=== 练习2：库存管理 ===");
    ex2_inventory();

    println!("\n=== 练习3：单词分组 ===");
    ex3_group_words();
}
