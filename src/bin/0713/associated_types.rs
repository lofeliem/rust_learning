// 关联类型（Associated Types）
//
// 概念：trait 里面留一个"空位"，实现者决定这个空位填什么类型
//
// 语法：
//   trait MyTrait {
//       type MyType;   // ← 空位声明
//       fn method(&self) -> Self::MyType;
//   }
//   impl MyTrait for SomeType {
//       type MyType = String;  // ← 填空
//       fn method(&self) -> String { ... }
//   }
//
// ============================================================
// 练习1
//
// Student 有不同的"学号"（String，如 "2024001"）
// Employee 有不同的"工号"（u32，如 10086）
// 它们都是一种"身份标识"，但 ID 类型不同
//
// 要求：
//   1. 定义一个 trait Identity，带一个关联类型 IdType
//   2. trait 里有一个方法 fn id(&self) -> &Self::IdType
//   3. trait 里有一个方法的默认实现 fn print_id(&self)，
//      打印 "ID: {值}"
//      （提示：需要在关联类型上加约束才能打印，自己去查或者想一下
//        提示：type IdType: Display）
//   4. 分别为 Student 和 Employee 实现 Identity
//
// struct Student { name: String, student_id: String }
// struct Employee { name: String, employee_id: u32 }
// ============================================================

use std::fmt::Display;

struct Student {
    name: String,
    student_id: String,
}

struct Employee {
    name: String,
    employee_id: u32,
}

// 你的代码
trait Identity {
    type IdType: Display;
    fn id(&self) -> Self::IdType;
    fn print_id(&self) {
        println!("ID：{}", self.id())
    }
}

impl Identity for Student {
    type IdType = String;
    fn id(&self) -> String {
        String::from(self.student_id.clone())
    }
}
impl Identity for Employee {
    type IdType = u32;
    fn id(&self) -> u32 {
        self.employee_id
    }
}

// ============================================================
// 练习2
//
// 写一个函数 print_both_ids，接收两个参数：
//   第一个是 Student 的引用
//   第二个是 Employee 的引用
// 打印 "学生ID: {值}，员工ID: {值}"
//
// 提示：
//   两个类型都实现了 Identity，但关联类型不同
//   用两个泛型参数
// ============================================================

// 你的代码
fn print_both_ids<T: Identity, U: Identity>(student: &T, employee: &U) {
    println!("学生ID：{}，员工ID: {}", student.id(), employee.id())
}


// ============================================================
// 测试
// ============================================================
fn main() {
    let s = Student {
        name: "张三".to_string(),
        student_id: "2024001".to_string(),
    };
    let e = Employee {
        name: "李四".to_string(),
        employee_id: 10086,
    };

    println!("===== 练习1 =====");
    // 期望:
    //   ID: 2024001
    //   ID: 10086
    s.print_id();
    e.print_id();

    println!("\n===== 练习2 =====");
    print_both_ids(&s, &e);
    // 期望:
    //   学生ID: 2024001，员工ID: 10086
}
