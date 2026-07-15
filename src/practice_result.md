# Result<T, E> 错误处理 — 新知识点

## 一、先理解 Result 是什么

`Result` 跟 `Option` 非常像，但多了一个"错误信息"：

```rust
// Option：有值 或 没有
enum Option<T> {
    Some(T),
    None,
}

// Result：成功 或 失败（带错误信息）
enum Result<T, E> {
    Ok(T),      // 成功，里面有值
    Err(E),     // 失败，里面有错误信息
}
```

**记忆口诀：Option 是"有或没有"，Result 是"成了还是错了"**

---

## 二、最常用的场景：解析字符串为数字

```rust
fn main() {
    let num = "42".parse::<i32>();   // 返回 Result<i32, ParseIntError>
    
    // 用 match 处理
    match num {
        Ok(n) => println!("解析成功：{}", n),
        Err(e) => println!("解析失败：{}", e),
    }
    
    // 试试解析失败的
    let bad = "hello".parse::<i32>();
    match bad {
        Ok(n) => println!("解析成功：{}", n),
        Err(e) => println!("解析失败：{}", e),  // 会走到这里
    }
}
```

---

## 三、自己写返回 Result 的函数

```rust
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("不能除以零！"));
    }
    Ok(a / b)
}

fn main() {
    let r1 = divide(10, 2);
    let r2 = divide(10, 0);
    
    println!("{:?}", r1);  // Ok(5)
    println!("{:?}", r2);  // Err("不能除以零！")
}
```

---

## 四、练习时间

### 题目1：年龄验证器

写一个函数，检查年龄是否合法：

```rust
fn check_age(age: i32) -> Result<i32, String> {
    // 如果 age < 0，返回 Err("年龄不能为负数")
    // 如果 age > 150，返回 Err("年龄超过上限")
    // 否则返回 Ok(age)
}

fn main() {
    // 测试以下输入：
    let ages = [25, -5, 200, 0, 100];
    // 遍历 ages，对每个 age 调用 check_age
    // 用 match 处理结果：
    //   Ok(n) => println!("{n} 岁，合法")
    //   Err(msg) => println!("{msg}")
}
```

---

### 题目2：从文件读取配置（模拟）

```rust
// 用 Result 模拟读取配置
// 配置格式："key=value"
fn parse_config_line(line: &str) -> Result<(&str, &str), String> {
    // 1. 用 find("=") 找等号位置
    //    提示：line.find('=') 返回 Option<usize>
    // 2. 如果没找到等号，返回 Err("缺少等号")
    // 3. 用 split_at 切分成 key 和 value
    //    提示：line.split_at(pos) 返回 (&str, &str)
    //    注意：split_at 是按字节索引切的，等号本身要跳过
    // 4. 如果 key 或 value 为空，返回 Err("key或value为空")
    // 5. 成功返回 Ok((key, value))
}

fn main() {
    let lines = ["name=旺财", "age=3", "badline", "=empty", "key="];
    
    for line in lines {
        // 调用 parse_config_line，用 match 打印结果
        // 成功格式： "解析成功: name → 旺财"
        // 失败格式： "解析失败: 缺少等号"
    }
}
```

---

### 题目3：文件操作模拟 — Result 链式调用

```rust
struct User {
    name: String,
    age: u32,
}

// 第1步：解析 "name,age" 格式的字符串
fn parse_user_line(line: &str) -> Result<(&str, &str), String> {
    // 用 find(',') 找逗号
    // 没找到返回 Err
    // 切分出 name 和 age_str
    // 检查是否为空
}

// 第2步：把 age 部分解析为 u32
fn parse_age(age_str: &str) -> Result<u32, String> {
    // 用 age_str.parse::<u32>()
    // 失败时返回 Err("年龄格式错误")
}

// 第3步：组合上面的步骤，创建 User
fn create_user(line: &str) -> Result<User, String> {
    let (name, age_str) = parse_user_line(line)?;     // ? 是啥？往下看！
    let age = parse_age(age_str)?;
    Ok(User {
        name: String::from(name),
        age,
    })
}

fn main() {
    let inputs = ["旺财,3", "咪咪,五岁", "小黄", "小黑,", ",5"];
    
    for input in inputs {
        match create_user(input) {
            Ok(user) => println!("创建用户: {} {}岁", user.name, user.age),
            Err(msg) => println!("创建失败: {}", msg),
        }
    }
}
```

---

## 五、重磅新语法：`?` 运算符

看到上面 `create_user` 里的 `?` 了吗？

```rust
fn example() -> Result<i32, String> {
    let a = risky_operation()?;  // 如果 risky_operation() 返回 Err，直接 return 这个 Err
    let b = another_risk()?;     // 同上
    Ok(a + b)
}
```

**`?` 的作用：**
- 如果结果是 `Ok(v)` → 取出 v，继续往下执行
- 如果结果是 `Err(e)` → 直接 return 这个 Err，函数提前结束

**等价于：**
```rust
let value = match result {
    Ok(v) => v,
    Err(e) => return Err(e),
};
```

**`?` 只能在返回 Result（或 Option）的函数里用！**

---

## 六、Result 的常用方法

```rust
fn main() {
    let r: Result<i32, &str> = Ok(42);
    
    // unwrap — 成功直接取值，失败就 panic（程序崩溃）
    let n = r.unwrap();           // 42
    // 如果 r 是 Err，直接 panic! 崩溃
    
    // expect — 跟 unwrap 一样，但可以自定义错误信息
    let n = r.expect("出错了！");
    
    // unwrap_or — 失败时给个默认值
    let n = r.unwrap_or(0);       // 成功取 Ok 的值，失败取 0
    
    // is_ok / is_err — 判断
    println!("{}", r.is_ok());    // true
    println!("{}", r.is_err());   // false
    
    // ok() — 把 Result 转成 Option
    let opt: Option<i32> = r.ok();  // Some(42)
}
```

---

## 七、重点对比：Option vs Result

| 场景 | 用 Option | 用 Result |
|------|-----------|-----------|
| 找东西，可能有也可能没有 | ✅ `Option<T>` | ❌ |
| 解析数字，可能成功也可能失败 | ❌ | ✅ `Result<T, E>` |
| 数组为空时返回"没有" | ✅ `Option<T>` | ❌ |
| 打开文件，可能成功或文件不存在 | ❌ | ✅ `Result<T, E>` |
| 有明确错误原因要说清楚 | ❌ | ✅ `Result<T, E>` |

**简单规则：** 
- 只有"有或没有"两种状态 → `Option`
- 需要说明"为什么失败" → `Result`

---

做完这些题，你就掌握了 Rust 最常用的错误处理方式！