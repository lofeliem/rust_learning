// ============================================
// HashMap 进阶：删除操作 + 购物车
// ============================================
// 新知识点：
//
// remove(&key)       → Option<V>       删除 key，返回旧值
// remove_entry(&key) → Option<(K, V)>  删除并返回 (key, value)
// retain(|k, v| bool)                  批量保留符合条件的元素
//
// ============================================

use std::collections::HashMap;

// ============================================
// 练习1：基本删除
// ============================================
// 有一个 HashMap<&str, i32>，内容如下：
//
//   {"苹果": 10, "香蕉": 5, "西瓜": 3, "葡萄": 8}
//
// 要求：
// 1. 删除"西瓜"，打印返回值
// 2. 再删一次"西瓜"，看看返回值变成什么
// 3. 删除"香蕉"，用 remove_entry 删除并同时拿到 key 和 value
// 4. 打印剩下所有的商品

fn ex1_remove_basic() {
    let mut map = HashMap::new();
    map.insert("苹果", 10);
    map.insert("香蕉", 5);
    map.insert("西瓜", 3);
    map.insert("葡萄", 8);

    // TODO
    if let Some(v) = map.remove("西瓜") {
        println!("{:?}", v);
    }

    if let Some(v) = map.remove("西瓜") {
        println!("{:?}", v);
    }

    if let Some((k, v)) = map.remove_entry("香蕉") {
        println!("{}, {}", k, v);
    }

    println!("{:?}", map);
}

// ============================================
// 练习2：购物车
// ============================================
// 一个购物车系统，用 HashMap<&str, u32> 存商品名和数量。
//
// 要求：
// 1. 上架商品：苹果×5, 香蕉×3, 牛奶×2, 面包×1
// 2. 苹果加购 3 个（拿到 &mut 再改）
// 3. 顾客不要牛奶了，remove 掉
// 4. 遍历打印购物车（打印时格式化：商品名 -> 数量）

fn ex2_shopping_cart() {
    let mut cart: HashMap<&str, u32> = HashMap::new();

    // TODO: insert 商品
    cart.insert("苹果", 5);
    cart.insert("香蕉", 3);
    cart.insert("牛奶", 2);
    cart.insert("面包", 1);


    // TODO: 苹果加购 3 个（用 get_mut）
    if let Some(item) = cart.get_mut("苹果") {
        *item += 3;
    }

    // TODO: 移除牛奶
    cart.remove("牛奶");

    // TODO: 遍历打印
    for (k, v) in cart {
        println!("商品名：{}-数量{}", k, v);
    }

}

// ============================================
// 练习3：过期商品清理
// ============================================
// retain 可以一次性删除所有符合条件的元素。
//
// 有一个 HashMap<&str, u32> 存商品库存。
// 要求用 retain 批量删除：
//   库存为 0 的商品 → 删除
//   库存 > 0 的 → 保留
//
// 数据：
//   {"苹果": 10, "香蕉": 0, "西瓜": 3, "葡萄": 0, "面包": 1}

fn ex3_retain() {
    let mut inventory = HashMap::new();
    inventory.insert("苹果", 10);
    inventory.insert("香蕉", 0);
    inventory.insert("西瓜", 3);
    inventory.insert("葡萄", 0);
    inventory.insert("面包", 1);

    // TODO: 用 retain 删除库存为 0 的商品
    // 提示：inventory.retain(|_, &mut quantity| 条件);
    inventory.retain(|_, &mut quantity| quantity > 0);

    println!("retain 后剩下的: {:?}", inventory);
}

// ============================================
// 练习4：单词频率清理
// ============================================
// 统计下列单词出现的次数，删除出现次数 <= 1 的。
//
// 单词列表：
//   "apple", "banana", "apple", "cherry", "banana",
//   "apple", "date", "elderberry", "cherry"
//
// 要求：
// 1. 统计每个单词出现次数
// 2. 用 retain 删除次数 <= 1 的单词
// 3. 遍历打印剩下的

fn ex4_cleanup() {
    let words = vec![
        "apple", "banana", "apple", "cherry", "banana",
        "apple", "date", "elderberry", "cherry",
    ];

    // TODO: 统计出现次数
    let mut map: HashMap<&str, u32> = HashMap::new();
    for word in words {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    // TODO: 删除次数 <= 1 的

    map.retain(|_, &mut count| count > 1);

    // TODO: 打印结果
    for (k, v) in &map {
        println!("word: {} - {}", k ,v);
    }
    println!("{:?}", &map);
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
