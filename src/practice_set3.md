# 练习题（第三组）— 综合强化

---

## 题目1：解析用户输入

用户输入可能是数字，也可能是无效内容。解析成 `i32` 后判断。

```rust
// 解析字符串为数字，如果成功且 > 0 返回 Some(数字)，否则返回 None
fn parse_positive(s: &str) -> Option<i32> {
    // 补全：用 s.parse::<i32>() 解析，解析失败返回 None，成功且 >0 返回 Some，否则 None
}

fn main() {
    let inputs = ["42", "-5", "hello", "0", "100"];
    // 遍历 inputs，对每个元素：
    //   调用 parse_positive
    //   用 match 处理：
    //     Some(n) => 打印 "{n} 是正数"
    //     None    => 打印 "不是正数"
}
```

**涉及：** Option、match、类型转换

---

## 题目2：找最大值（加强版）

```rust
// 找数组里最大的数，返回 Option<&i32>
// 空数组返回 None
fn find_max(arr: &[i32]) -> Option<&i32> {
    // 补全
}

fn main() {
    let arr1 = [3, 7, 2, 9, 5];
    let arr2: [i32; 0] = [];
    
    // 调用 find_max，用 match 打印结果
    // arr1 → "最大值是: 9"
    // arr2 → "数组是空的"
}
```

**涉及：** 遍历、比较、&、*、Option

---

## 题目3：嵌套 match

```rust
fn describe_number(n: i32) -> String {
    // 用 match 判断：
    // n == 0 → "零"
    // n > 0 且是偶数 → "正偶数"
    // n > 0 且是奇数 → "正奇数"
    // n < 0 且是偶数 → "负偶数"
    // n < 0 且是奇数 → "负奇数"
    // 提示：可以用 (n > 0, n % 2 == 0) 做 match 的元组匹配
    match (n > 0, n % 2 == 0) {
      // 补全四种情况
    }
}

fn main() {
    let nums = [0, 4, -3, -6, 7];
    // 遍历 nums，对每个元素调用 describe_number 并打印
    // 输出：
    // 0 → 零
    // 4 → 正偶数
    // -3 → 负奇数
    // -6 → 负偶数
    // 7 → 正奇数
}
```

**涉及：** match 元组匹配、模式嵌套

---

## 题目4：借书系统

```rust
struct Book {
    title: String,
    available: bool,
}

struct Library {
    books: Vec<Book>,
}

impl Library {
    // 根据书名借书：
    //   参数：book_name: &str
    //   返回值：Option<&str> — 借到返回 Some("借书成功")，否则 None
    //   逻辑：
    //     1. 遍历 books
    //     2. 找到书名匹配的且 available == true 的书
    //     3. 把 available 设为 false
    //     4. 返回 Some("借书成功")
    //     5. 没找到返回 None
    fn borrow_book(&mut self, book_name: &str) -> Option<&str> {
      for book in self.books.iter_mut() {
        if book.title == boo_name && book.available {
          book.available = false;
          return Some("借书成功");
        }
      }
    }
}

fn main() {
    let mut lib = Library {
        books: vec![
            Book { title: String::from("Rust编程"), available: true },
            Book { title: String::from("算法导论"), available: false },
            Book { title: String::from("设计模式"), available: true },
        ],
    };

    // 依次借 "Rust编程"、"算法导论"、"设计模式"、"不存在"
    for name in ["Rust编程", "算法导论", "设计模式", "不存在"] {
      match lib.borrow_book(name) {
        Some(v) => 
        None =>
      }
    }
    // 用 match 处理每次借书结果：
    //   Some(msg) => println!("{}", msg)
    //   None => println!("无法借出")
    //
    // 然后再输出一次当前书籍状态（书名 可借/已借出）
}
```

**涉及：** struct、引用、可变引用、Option、遍历 + 条件判断

---

## 题目5：成绩统计器

```rust
fn analyze_scores(scores: &[i32]) -> (Option<&i32>, Option<&i32>, f64) {
    // 返回一个元组：(最高分, 最低分, 平均分)
    // 空数组返回 (None, None, 0.0)
    // 提示：分数可能为负数，找到真正的最高最低
}

fn main() {
    let scores = [85, 92, 78, 65, 100, 88];

    let (max, min, avg) = analyze_scores(&scores);

    // 用 match 处理 max 和 min：
    //   Some(v) => 打印
    //   None => 打印 "无数据"
    // 平均分直接打印

    // 输出：
    // 最高分: 100
    // 最低分: 65
    // 平均分: 84.67
}
```

**涉及：** 元组返回、Option、遍历、类型转换（i32 → f64）

---

## 题目6：综合大作业 — 宠物管理系统（重写）

回到最初的宠物题目，这次不用枚举，用 String，但结合所有概念：

```rust
struct Pet {
    name: String,
    age: u32,
    pet_type: String,
}

impl Pet {
    fn can_compete(&self) -> bool {
        // 只有 Dog 和 Cat 能参赛，年龄在 1~10 之间（包含）
    }

    fn description(&self) -> String {
        // 返回 "名字 - 类型（年龄岁）"
    }
}

fn find_oldest(pets: &[Pet]) -> Option<&Pet> {
    // 找年龄最大的宠物，空数组返回 None
}

fn find_by_type(pets: &[Pet], pet_type: &str) -> Vec<&Pet> {
    // 返回所有指定类型的宠物引用
}

fn main() {
    let pets = vec![
        Pet { name: String::from("旺财"), age: 3, pet_type: String::from("Dog") },
        Pet { name: String::from("咪咪"), age: 5, pet_type: String::from("Cat") },
        Pet { name: String::from("小金"), age: 1, pet_type: String::from("Fish") },
        Pet { name: String::from("老黄"), age: 12, pet_type: String::from("Dog") },
        Pet { name: String::from("小黑"), age: 2, pet_type: String::from("Dog") },
    ];

    // 1. 遍历打印所有宠物的 description
    println!("=== 宠物列表 ===");

    // 2. 遍历打印每只宠物能否参赛
    println!("\n=== 参赛资格 ===");

    // 3. 找最年长的宠物并打印
    println!("\n=== 最年长的宠物 ===");

    // 4. 找所有 Dog 并打印它们的名字
    println!("\n=== 所有狗 ===");
}
```

**涉及：** 结构体、方法、&self、遍历、Option、match、条件判断