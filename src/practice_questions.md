# &（引用）和 Option 练习题

## 题目1：引用基础

```rust
fn main() {
    let name = String::from("旺财");
    let r = &name;       // r 是什么类型？
    println!("{}", r);   // 这能打印吗？打印出来是什么？
    
    let age = 3;
    let a = &age;
    *a = 4;              // 这行能编译通过吗？为什么？
}
```
答案：
我也不知道r是什么类型，不太懂能不能打印
不太懂啊，还有这个*是干嘛的


**问：** 逐行分析，哪行会报错？为什么？

---

## 题目2：函数参数用不用 &

```rust
struct Pet {
    name: String,
    age: u32,
}

fn show_name(p: Pet) {      // 这里没加 &
    println!("{}", p.name);
}

fn main() {
    let pet = Pet { name: String::from("旺财"), age: 3 };
    show_name(pet);          // 第一次调用
    show_name(pet);          // 第二次调用，报错！为什么？
}
```

**问：** 
1. 为什么第二次调用报错？
2. 怎么改 `show_name` 的参数，让两次调用都能通过？

---

## 题目3：Option 基础

补全下面的函数，让它返回数组第 `index` 个元素的引用，如果索引越界就返回 `None`：

```rust
fn get_item(arr: &[i32], index: usize) -> Option<&i32> {
    // 补全代码
    if index < arr.len() {
        println!("{}", arr[index]);
        return Some(&arr[index]);
    } else {
        return None;
    }
    
}

fn main() {
    let numbers = [10, 20, 30, 40];
    
    // 分别调用 get_item 获取索引 0、2、5
    let item1 = get_item(&numbers, 0);
    let item2 = get_item(&numbers, 2);
    let item3 = get_item(&numbers, 5);

    // 用 match 处理返回值并打印
    match item1 {
        Some(v) => println!("{}", v);
        None => println!("无此数据");
    }
    match item2 {
        Some(v) => println!("{}", v);
        None => println!("无此数据");
    }
    match item3 {
        Some(v) => println!("{}", v);
        None => println!("无此数据");
    }
}
```

**要求：**
- 补全 `get_item` 函数体
- 在 `main` 里调用 3 次：索引 0、索引 2、索引 5
- 用 `match` 分别处理 `Some` 和 `None`

---

## 题目4：Option + 引用 综合

```rust
struct Pet {
    name: String,
    age: u32,
}

fn find_by_name(pets: &[Pet], target: &str) -> Option<&Pet> {
    // 遍历 pets，找到 name 等于 target 的那只，返回 Some(&pet)
    // 找不到返回 None
    for pet in pets.iter() {
        if pet.name == target {
            return Some(pet);
        }
    }
    None
}

fn main() {
    let pets = [
        Pet { name: String::from("旺财"), age: 3 },
        Pet { name: String::from("咪咪"), age: 5 },
        Pet { name: String::from("小金"), age: 1 },
    ];

    let target_pet = find_by_name(&pets, "咪咪");
    match target_pet {
        Some(v) => println!("{} 找到了，{}岁", v.name, v.age),
        None => println!("没找到"),
    }
    
    // 1. 调用 find_by_name 找 "咪咪"
    // 2. 如果找到，打印 "{name} 找到了，{age}岁"
    // 3. 如果没找到，打印 "没找到"
    // 4. 再找一次 "不存在"
}
```

**要求：**
- 补全 `find_by_name` 函数体
- 在 `main` 里分别找 "咪咪" 和 "不存在" 两种情况
- 用 `match` 处理返回值