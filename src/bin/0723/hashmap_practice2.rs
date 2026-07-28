// ============================================
// HashMap 进阶
// ============================================
// 新知识点：
//
// 1. HashMap<&str, Vec<String>> — 值也可以是 Vec
//    entry(name).or_insert(Vec::new()).push(value)
// q1:entry到底返回的是什么，不是&吗，为什么可以直接push

// 2. get_mut(&key) → Option<&mut V>
//    拿到 &mut 引用后可以直接改 HashMap 里面的值
//    用于"只更新部分字段，不覆盖整个值"
//
// 3. 用 chars().next() 取字符串的首字母
//    "hello".chars().next() → Some('h')
//
// ============================================

use core::fmt;
use std::{collections::{HashMap, btree_map::Values}, fmt::write};

// ============================================
// 练习1：通讯录
// ============================================
// 每个人可以有多个电话号码。
// 用 HashMap<&str, Vec<String>> 来存。
//
// 要求：
// 1. 给张三加 2 个号码
// 2. 给李四加 1 个号码
// 3. 给张三再加 1 个号码（验证同一个 key 能追加）
// 4. 遍历打印
//
// 提示：
//   let entry = contacts.entry("张三").or_insert(Vec::new());
//   entry.push("138xxx".to_string());
//
//   也可以链式调用：
//   contacts.entry("李四").or_insert(Vec::new()).push("139xxx".to_string());
// impl std::fmt::Display for HashMap {
//     fn Display(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         for (key, value) in self {
//             write!(f, "key-{}, value-{}", key, value)
//         }
//     }
// }
fn ex1_contacts() {
    // TODO: 创建通讯录，添加号码，遍历打印
    let mut map = HashMap::new();
    // map.entry("张三").or_insert(Vec:: new()).push("13826".to_string());
    let vec1 = vec!["13826".to_string(), "13836".to_string()];
    let vec2 = vec!["13326".to_string()];
    map.insert("张三", vec1);
    map.insert("李四", vec2);
    map.entry("张三").or_insert(Vec::new()).push("123".to_string());
    println!("{:?}", map);
}

// ============================================
// 练习2：库存管理
// ============================================
// 用 HashMap<&str, Product> 管理商品库存。
// 不同操作方式不同：
//   - 新商品上架 → insert（第一次）
//   - 补货 → get_mut 拿引用，只改 quantity（累加）
//   - 调价 → get_mut 拿引用，只改 price（覆盖）
//
// 要求：
// 1. insert 苹果 (100箱, 500分) 和 香蕉 (50箱, 300分)
// 2. 苹果补货 30 箱（只改 quantity）
// 3. 苹果调价为 550 分（只改 price）
// 4. 香蕉补货 20 箱
// 5. 遍历打印

#[derive(Debug)]
struct Product {
    quantity: u32,
    price: u32,
}

fn ex2_inventory() {
    let mut inventory: HashMap<&str, Product> = HashMap::new();

    // TODO: 上架 → insert
    inventory.insert("apple", Product { quantity: 100, price: 500 });
    inventory.insert("banana", Product { quantity: 50, price: 300 });
    // TODO: 补货 → get_mut + 改 quantity
    if let Some(v) = inventory.get_mut("apple") {
        v.quantity += 30;
    }
    // TODO: 调价 → get_mut + 改 price
    if let Some(v) = inventory.get_mut("apple") {
        v.price = 550;
    }
    // TODO: 补货 → get_mut + 改 quantity
    if let Some(v) = inventory.get_mut("banana") {
        v.quantity += 20;
    }
    // TODO: 遍历打印
    for (key, value) in inventory {
        println!("{}-{}-{}", key, value.quantity, value.price);
    }
}

// ============================================
// 练习3：单词分组
// ============================================
// 给一组单词，按首字母分组。
// 用 HashMap<char, Vec<&str>> 来存。
//
// 要求：
// 1. 遍历单词列表
// 2. 对每个单词取首字母
// 3. 按首字母分组
// 4. 遍历打印，按字母顺序
//
// 提示：
//   取首字母：word.chars().next().unwrap()
//   排序 key：let mut letters: Vec<_> = groups.keys().collect(); letters.sort();

fn ex3_group_words() {
    let words = vec![
        "apple", "banana", "avocado", "blueberry", "cherry",
        "cranberry", "apricot", "blackberry", "grape",
    ];

    // TODO: 创建 groups: HashMap<char, Vec<&str>>
    let mut hash: HashMap<char, Vec<&str>> = HashMap::new();
    for word in words {
        let char = word.chars().next().unwrap();
        hash.entry(char).or_insert(Vec::new()).push(word);
    }
    // TODO: 按首字母分组
    // TODO: 按字母排序后打印
    for (key, value) in hash {
        println!("{}--{:?}", key, value);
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
