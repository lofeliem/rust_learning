use std::io::SeekFrom::Start;

// 复习：Iterator + IntoIterator
//
// 你已经学过：
//   1. Iterator trait —— next(&mut self) -> Option<Self::Item>
//   2. IntoIterator trait —— into_iter(self) -> Self::IntoIter
//   3. for 循环实际是：for x in 数据 { ... }
//        ↓ 脱糖
//      let mut iter = 数据.into_iter();  // 调用 IntoIterator::into_iter()
//      while let Some(x) = iter.next() {  // 调用 Iterator::next()
//          ...
//      }
//   4. 消耗版（拿走所有权）vs 引用版（&数据，借用）
//   5. 在 into_iter() 里可以做准备工作（排序等）
//
// ============================================================
// 练习1：NumberRange
//
// 实现一个数字范围迭代器
//
// 需要定义的 struct：
//   - NumberRange { start: i32, end: i32 }  // 每次 next() 从 start 到 end，步长 1
//
// 要求：
//   1. 给 NumberRange 实现 Iterator
//      - type Item = i32
//      - next() 从 start 到 end，逐个返回
//      - 注意：包含 end（start=3, end=6 → 3,4,5,6）
//        hint: 用 if self.start <= self.end 判断
//   2. NumberRange 已经自动有了 IntoIterator（blanket impl）
//      所以不需要手动实现 IntoIterator
//
// TODO: 在这里定义你的结构体和 impl
// ============================================================
struct NumberRange {
    start: i32,
    end: i32,
}
impl Iterator for NumberRange {
    type Item = i32;
    fn next(&mut self) -> Option<Self::Item> {
        if self.start <= self.end {
            let start = self.start.clone();
            self.start = self.start + 1;
            return Some(start);
        } else {
            None
        }
    }
}
// ============================================================
// 练习2：TreasureBox
//
// 一个宝藏箱，里面有多个物品（字符串）
// for in box 时，逐个取出物品（消耗版——拿走所有权）
//
// 需要定义的 struct：
//   - TreasureBox { items: Vec<String> }
//   - TreasureBoxIter { items: Vec<String>, index: usize }
//
// 要求：
//   1. 给 TreasureBoxIter 实现 Iterator（type Item = String）
//   2. 给 TreasureBox 实现 IntoIterator
//      - type Item = String
//      - type IntoIter = TreasureBoxIter
//      - 在 into_iter() 里把 items 交给 TreasureBoxIter
//
// 提示：用 .remove(index) 逐个取出
//
// TODO: 在这里定义你的结构体和 impl
// ============================================================
struct TreasureBox {
    items: Vec<String>,
}
struct TreasureBoxIter {
    items: Vec<String>,
    index: usize,
}
impl Iterator for TreasureBoxIter {
    type Item = String;
    fn next(&mut self) -> Option<Self::Item> {
        if self.items.len() > 0 {
            let item: String = self.items.remove(self.index);
            Some(item)
        } else {
            None
        }
    }
}
impl IntoIterator for TreasureBox {
    type Item = String;
    type IntoIter = TreasureBoxIter;
    fn into_iter(self) -> TreasureBoxIter {
        TreasureBoxIter {
            items: self.items,
            index: 0,
        }
    }
}
// ============================================================
// 练习3：StudentList（引用版）
//
// 一个学生名单。for in &list 时，借用遍历（不拿走所有权）
//
// 需要定义的 struct：
//   - Student { name: String, age: u32 }
//   - StudentList { students: Vec<Student> }
//   - StudentListRef<'a> { students: &'a [Student], index: usize }
//     注意：引用版迭代器存的是 &[Student]（切片引用），不是 Vec
//
// 要求：
//   1. 给 StudentListRef<'a> 实现 Iterator
//      - type Item = &'a Student（注意生命周期！）
//   2. 给 &'a StudentList 实现 IntoIterator
//      - type Item = &'a Student
//      - type IntoIter = StudentListRef<'a>
//      - 在 into_iter(self) 里：self.students.as_slice() 转成 &[Student]
//
// 提示：
//   - &'a StudentList 的 into_iter(self) 的 self 类型是 &'a StudentList
//   - 迭代器存的是引用，所以 next() 返回的是 Option<&'a Student>
//
// TODO: 在这里定义你的结构体和 impl
// ============================================================
struct Student {
    name: String,
    age: u32,
}
struct StudentList {
    students: Vec<Student>,
}
struct StudentListIter<'a> {
    students: &'a [Student],
    index: usize,
}

impl<'a> Iterator for StudentListIter<'a> {
    type Item = &'a Student;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.students.len() {
            let student = &self.students[self.index];
            self.index += 1;
            Some(student)
        } else {
            None
        }
    }
}

impl<'a> IntoIterator for &'a StudentList {
    type Item = &'a Student;
    type IntoIter = StudentListIter<'a>;
    fn into_iter(self) -> StudentListIter<'a> {
        StudentListIter { 
            students: self.students.as_slice(), 
            index: 0
        }
    }
}
fn main() {
    // === 练习1：NumberRange ===
    println!("===== 练习1：NumberRange =====");
    let mut sum = 0;
    for n in (NumberRange { start: 3, end: 6 }) {
        sum += n;
    }
    println!("3+4+5+6 = {}", sum);
    assert_eq!(sum, 18);

    let mut count = 0;
    for _ in (NumberRange { start: 1, end: 100 }) {
        count += 1;
    }
    println!("从1到100共{}个数", count);
    assert_eq!(count, 100);

    // 单独调 next
    let mut range = NumberRange { start: 5, end: 7 };
    assert_eq!(range.next(), Some(5));
    assert_eq!(range.next(), Some(6));
    assert_eq!(range.next(), Some(7));
    assert_eq!(range.next(), None);
    println!("练习1 通过！");

    // === 练习2：TreasureBox（消耗版） ===
    println!("\n===== 练习2：TreasureBox =====");
    let box1 = TreasureBox {
        items: vec!["金币".to_string(), "宝石".to_string(), "藏宝图".to_string()],
    };
    for item in box1 {
        println!("得到：{}", item);
    }
    // box1 已经被消耗，不能再用了

    let box2 = TreasureBox {
        items: vec!["A".to_string(), "B".to_string(), "C".to_string()],
    };
    let mut count = 0;
    for _ in box2 {
        count += 1;
    }
    println!("共取出{}个物品", count);
    assert_eq!(count, 3);
    println!("练习2 通过！");

    // // === 练习3：StudentList（引用版） ===
    println!("\n===== 练习3：StudentList（引用版） =====");
    let list = StudentList {
        students: vec![
            Student { name: "小明".to_string(), age: 18 },
            Student { name: "小红".to_string(), age: 19 },
            Student { name: "小刚".to_string(), age: 20 },
        ],
    };

    // 引用版——可以多次遍历
    println!("第一次遍历：");
    for s in &list {
        println!("{}: {}岁", s.name, s.age);
    }
    println!("第二次遍历：");
    for s in &list {
        println!("{}: {}岁", s.name, s.age);
    }
    // list 还在
    assert_eq!(list.students.len(), 3);
    println!("练习3 通过！");
}
