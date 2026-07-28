// ============================================
// HashMap 进阶：删除操作 — 答案
// ============================================

use std::collections::HashMap;

// ============================================
// 练习1：基本删除
// ============================================

fn ex1_remove_basic() {
    let mut map = HashMap::new();
    map.insert("苹果", 10);
    map.insert("香蕉", 5);
    map.insert("西瓜", 3);
    map.insert("葡萄", 8);

    // 1. 删除"西瓜"，打印返回值
    let old = map.remove("西瓜");
    println!("删除西瓜: {:?}", old); // Some(3)

    // 2. 再删一次"西瓜"
    let old2 = map.remove("西瓜");
    println!("再删西瓜: {:?}", old2); // None

    // 3. remove_entry 删除"香蕉"
    if let Some(entry) = map.remove_entry("香蕉") {
        println!("删除: {} = {}", entry.0, entry.1);
    }

    println!("剩下: {:?}", map);
}

// ============================================
// 练习2：购物车
// ============================================

fn ex2_shopping_cart() {
    let mut cart: HashMap<&str, u32> = HashMap::new();

    // 上架商品
    cart.insert("苹果", 5);
    cart.insert("香蕉", 3);
    cart.insert("牛奶", 2);
    cart.insert("面包", 1);

    // 苹果加购 3 个
    if let Some(v) = cart.get_mut("苹果") {
        *v += 3;
    }

    // 牛奶 remove 掉
    cart.remove("牛奶");

    // 遍历打印
    for (item, qty) in &cart {
        println!("{} -> {}", item, qty);
    }
}

// ============================================
// 练习3：过期商品清理 — retain
// ============================================

fn ex3_retain() {
    let mut inventory = HashMap::new();
    inventory.insert("苹果", 10);
    inventory.insert("香蕉", 0);
    inventory.insert("西瓜", 3);
    inventory.insert("葡萄", 0);
    inventory.insert("面包", 1);

    // retain: 保留库存 > 0 的（即删除 = 0 的）
    inventory.retain(|_, &mut quantity| quantity > 0);

    println!("retain 后剩下的: {:?}", inventory);
    // 应该只剩下：苹果、西瓜、面包
}

// ============================================
// 练习4：单词频率清理
// ============================================

fn ex4_cleanup() {
    let words = vec![
        "apple", "banana", "apple", "cherry", "banana",
        "apple", "date", "elderberry", "cherry",
    ];

    // 1. 统计出现次数
    let mut map: HashMap<&str, u32> = HashMap::new();
    for word in &words {
        *map.entry(word).or_insert(0) += 1;
    }
    println!("统计结果: {:?}", map);

    // 2. 删除次数 <= 1 的
    map.retain(|_, &mut count| count > 1);

    // 3. 打印结果
    println!("出现多次的: {:?}", map);
    // apple: 3, banana: 2, cherry: 2
}

fn main() {
    println!("=== 练习1：基本删除 ===");
    ex1_remove_basic();

    println!("\n=== 练习2：购物车 ===");
    ex2_shopping_cart();

    println!("\n=== 练习3：过期商品清理 ===");
    ex3_retain();

    println!("\n=== 练习4：单词频率清理 ===");
    ex4_cleanup();
}
