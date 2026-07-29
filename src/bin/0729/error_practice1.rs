// ============================================
// 错误处理基础：Result + ? 运算符 + 组合子
// ============================================
// 新知识点：
//
// 1. Result<T, E>：Ok(T) 代表成功，Err(E) 代表失败
// 2. ? 运算符：遇到 Err 提前返回，成功则取出 T
// 3. 组合子：map / and_then / unwrap_or / map_err
// 4. Option 的 ?：遇到 None 提前返回
//
// ============================================

use std::fmt::format;
use std::num::ParseIntError;

// ============================================
// 练习1：解析字符串为数字（? 运算符）
// ============================================
// 实现一个函数，接收 &str 数组，把能解析成 i32 的加起来
// 要求只用 ? 运算符，不用 match

fn sum_numbers(strs: &[&str]) -> Result<i32, ParseIntError> {
    let mut sum = 0i32;
    for s in strs {
        // TODO: 用 ? 解析并累加
        let str = s.parse::<i32>()?;
        sum += str;
    }
    Ok(sum)
}

// ============================================
// 练习2：组合子练习（map / unwrap_or）
// ============================================
// 实现函数，尝试解析字符串为 i32，失败则返回默认值 0

fn parse_or_default(s: &str) -> i32 {
    // TODO: 用 s.parse::<i32>().map(???) 或 unwrap_or
    // 不能用 ?，不能用 match，只能用组合子
    let num = s.parse::<i32>().unwrap_or(0);
    num
}

// ============================================
// 练习3：and_then 链式调用
// ============================================
// 先检查字符串是否为空，再解析为 i32
// 空字符串返回 None，非空字符串返回 Some(...)

fn parse_non_empty(s: &str) -> Option<i32> {
    // TODO: 用 and_then 链式调用
    Some(s).and_then(|n| -> Option<i32> {
        if n.is_empty() {
            return None;
        } else {
            // result -> option
            s.parse::<i32>().ok()
        }
    })
    // 提示：先检查 s.is_empty()，然后 parse
    // Option 的 ok_or 可以把 Option 转 Result，但这里用组合子
    // unimplemented!()
}

// ============================================
// 练习4：Option 的 ? 运算符
// ============================================
// 从 HashMap 中嵌套取值：给定 key1 → key2 → 返回最终值

use std::collections::HashMap;

fn get_nested_value<'a>(
    map: &'a HashMap<&str, HashMap<&str, String>>,
    outer_key: &str,
    inner_key: &str,
) -> Option<&'a String> {
    // TODO: 用 ? 从外层 map 取值 → 从内层 map 取值
    let inner_map = map.get(outer_key)?;
    let value = inner_map.get(inner_key)?;
    Some(value)
    // unimplemented!()
}

// ============================================
// 练习5：map_err 转换错误类型
// ============================================
// 把 ParseIntError 转换为友好的字符串错误

fn parse_friendly(s: &str) -> Result<i32, String> {
    // TODO: 用 map_err 把 ParseIntError 转为 String
    s.parse::<i32>().map_err(|e| format!("解析失败: {}", e))
    // unimplemented!()
}

// ============================================
// 练习6：综合练习 — 学生成绩计算
// ============================================
// 给定一组 "姓名:分数" 字符串，计算平均分
// 如果某行格式不对或分数不是数字，用 ? 提前返回错误

#[derive(Debug)]
struct Student {
    name: String,
    score: i32,
}

fn parse_student(line: &str) -> Result<Student, String> {
    // 格式: "张三:85"
    // TODO: 用 ? 拆分字符串、解析分数
    // 提示：split(':') 可能不返回两个元素
    //       split_once(':') 返回 Option<(&str, &str)>
    let (name, score_str) = 
        line.split_once(":")
        .ok_or(format!("解析失败"))?;
    let score = 
        score_str.parse::<i32>()
        .map_err(|_| format!("error"))?;
    Ok(Student { name: name.to_string(), score })
}

fn calculate_average(lines: &[&str]) -> Result<f64, String> {
    // TODO: 遍历每行，parse_student，累加分数，计算平均
    let mut sum = 0i32;
    for item in lines {
        let after_parse = parse_student(item)?;
        sum += after_parse.score;
    }
    // 用 ? 处理错误
    Ok(sum as f64/ lines.len() as f64)
}

// ============================================
// 练习7：Option + Result 混合使用
// ============================================
// 从 HashMap 中读取一个数字字符串，解析为 i32，
// 然后乘以倍数返回。任何一步失败都返回 None。

fn parse_and_multiply(
    map: &HashMap<&str, String>,
    key: &str,
    multiplier: i32,
) -> Option<i32> {
    // TODO: 用 ? 处理 Option（map.get）和 Result（parse）
    // 注意：? 在 Option 函数中遇到 None 返回 None
    //       ? 在 Result 函数中遇到 Err 返回 Err
    //       两者不能混用！你需要转换
    let item = map.get(key)?;
    let res = item.parse::<i32>().ok()?;
    Some(res * multiplier)
}

fn main() {
    println!("=== 练习1：sum_numbers ===");
    // 应该打印 Ok(18)，因为 "4", "6", "8" 加起来是 18
    println!("{:?}", sum_numbers(&["4", "6", "8"]));
    // 应该打印 Err
    println!("{:?}", sum_numbers(&["4", "abc", "8"]));

    println!("\n=== 练习2：parse_or_default ===");
    println!("{}", parse_or_default("42"));  // 42
    println!("{}", parse_or_default("abc")); // 0

    println!("\n=== 练习3：parse_non_empty ===");
    println!("{:?}", parse_non_empty("42"));  // Some(42)
    println!("{:?}", parse_non_empty(""));    // None
    println!("{:?}", parse_non_empty("abc")); // None

    println!("\n=== 练习4：get_nested_value ===");
    let mut outer = HashMap::new();
    let mut inner = HashMap::new();
    inner.insert("age", "25".to_string());
    outer.insert("user", inner);
    println!("{:?}", get_nested_value(&outer, "user", "age"));  // Some("25")
    println!("{:?}", get_nested_value(&outer, "user", "name")); // None
    println!("{:?}", get_nested_value(&outer, "admin", "age")); // None

    println!("\n=== 练习5：map_err ===");
    println!("{:?}", parse_friendly("42"));  // Ok(42)
    println!("{:?}", parse_friendly("abc")); // Err("解析失败: invalid digit found in string")

    println!("\n=== 练习6：calculate_average ===");
    let lines = vec!["张三:85", "李四:92", "王五:78"];
    println!("{:?}", calculate_average(&lines));  // Ok(85.0)

    let bad_lines = vec!["张三:85", "李四:abc", "王五:78"];
    println!("{:?}", calculate_average(&bad_lines)); // Err(...)

    println!("\n=== 练习7：parse_and_multiply ===");
    let mut data = HashMap::new();
    data.insert("count", "10".to_string());
    println!("{:?}", parse_and_multiply(&data, "count", 3)); // Some(30)
    println!("{:?}", parse_and_multiply(&data, "missing", 3)); // None
    data.insert("count", "abc".to_string());
    println!("{:?}", parse_and_multiply(&data, "count", 3)); // None
}
