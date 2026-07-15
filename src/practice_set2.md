# 练习题（第二组）

---

## 题目1：判断成绩等级

```rust
fn grade(score: u32) -> String {
    // 补全
    // score >= 90 → "优秀"
    // score >= 80 → "良好"
    // score >= 60 → "及格"
    // 其他        → "不及格"
    if score >= 90 {
        return String::from("优秀");
    } else if score >= 80 && score < 90 {
        return String::from("良好");
    } else if score >= 60 && score < 80 {
        return String::from("及格");
    } else if score < 60 {
        return String::from("不及格");
    }
}

fn main() {
    // 调用：
    // grade(95)  → "优秀"
    // grade(82)  → "良好"
    // grade(66)  → "及格"
    // grade(42)  → "不及格"
    println!("{}, "grade(95));
    println!("{}, "grade(82));
    println!("{}, "grade(66));
    println!("{}, "grade(42));
}
```

**要求：** 不要用 `match`，用 `if else`。

---

## 题目2：用 match 解包 Option

```rust
fn main() {
    let a: Option<i32> = Some(100);
    let b: Option<i32> = Some(200);
    let c: Option<i32> = None;

    // 分别用 match 处理 a、b、c：
    // a → 打印 "100"
    match a {
        Some(v) => println!("{}", v),
        None => println!("没有值"),
    }
    // b → 打印 "200"
    match b {
        Some(v) => println!("{}", v),
        None => println!("没有值"),
    }
    // c → 打印 "没有值"
    match c {
        Some(v) => println!("{}", v),
        None => println!("没有值"),
    }
}
```

**要求：** 只能用 `match`，不能用 `if`。

---

## 题目3：遍历 + match 组合——找偶数

```rust
fn main() {
    let numbers = [1, 4, 7, 10, 13];
    for num in &numbers.iter() {
        match num % 2 {
            1 => println!("{}是奇数", num),
            0 => println!("{}是偶数", num),
            _ => unreachable!(),
        }
    }
    // 遍历数组，用 match 判断每个元素是奇数还是偶数
    // 输出：
    // 1 是奇数
    // 4 是偶数
    // 7 是奇数
    // 10 是偶数
    // 13 是奇数
}
```

**提示：** `n % 2 == 0` → 偶数，`n % 2 != 0` → 奇数。用 `match` 来判断。

---

## 题目4：函数返回值类型判断

看下面的函数签名，说出每个函数应该返回什么：

```rust
// Q1: 找数组里第一个大于 50 的数字，可能有也可能没有
fn find_big(arr: &[i32]) -> ??? {
    // 补全
}

// Q2: 把一个数字转成中文星期几
fn weekday(n: u32) -> ??? {
    // n: 1 → "周一", 2 → "周二", ... 7 → "周日"
    // 其他 → "未知"
}

// Q3: 把 Option 里的数字加 10，如果是 None 就返回 None
fn add_ten(x: Option<i32>) -> ??? {
    // 补全
}

// Q4: 遍历打印每个元素（不需要返回值）
fn print_all(items: &[String]) -> ??? {
    // 补全
}
```

**要求：** 把 `???` 替换成正确的返回类型，并补全函数体。

---

## 题目5：综合——find 函数

```rust
// 在数组中找第一个大于 threshold 的数
// 参数：
//   arr: &[i32]     → 要查找的数组
//   threshold: i32  → 阈值，要找比这个大的数
// 返回值：
//   找到 → Some(&那个数)
//   没找到 → None
fn first_greater_than(arr: &[i32], threshold: i32) -> Option<&i32> {
    // 补全
}

fn main() {
    let nums = [10, 20, 30, 40, 50];

    // 调用 first_greater_than(&nums, 25)
    //   → 找到 30，打印 "找到了: 30"
    
    // 调用 first_greater_than(&nums, 100)
    //   → 没找到，打印 "没有找到"
}
```

---

## 题目6：把第 3 题改成用 if/else 重写

```rust
fn main() {
    let numbers = [1, 4, 7, 10, 13];

    // 和第 3 题一样的效果，但用 if/else 代替 match
    // 输出：
    // 1 是奇数
    // 4 是偶数
    // ...
}
```

做完后对比一下，看看 `match` 和 `if/else` 在判断奇偶上哪种更简洁。