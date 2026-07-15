// ============================================================
//  Supertrait 练习
//  所有 type Output 和空壳都已经写好，填方法体即可
// ============================================================

use std::fmt;

// ==================== 题目1：人员档案 ====================
//
// 1. 定义 trait BasicInfo：
//    - fn name(&self) -> &str
//    - fn age(&self) -> u32
//
// 2. 定义 supertrait Employee: BasicInfo（依赖 BasicInfo）：
//    - fn job_title(&self) -> &str
//    - fn salary(&self) -> f64
//    - fn introduction(&self) -> String（默认实现）
//      返回格式："{name}，{age}岁，职位：{job_title}，薪资：{salary}"
//

trait BasicInfo {
    fn name(&self) -> &str;
    fn age(&self) -> u32;
}

// TODO：定义 Employee trait，依赖 BasicInfo
trait Employee: BasicInfo {
    fn job_title(&self) -> &str;
    fn salary(&self) -> f64;
    fn introduction(&self) -> String {
        // 这里需要调 name() age() job_title() salary()
        // 但要注意 Employee 依赖 BasicInfo，所以可以直接调
        // TODO
        format!("{},{},{},{}", self.name(), self.age(), self.job_title(), self.salary())
    }
}

// 3. 定义结构体 Manager { name: String, age: u32, title: String, salary: f64 }
//    - 实现 BasicInfo
//    - 实现 Employee（introduction 用默认实现就行）

struct Manager {
    name: String,
    age: u32,
    title: String,
    salary: f64,
}

// TODO：实现 BasicInfo for Manager
impl BasicInfo for Manager {
    fn age(&self) -> u32 {
        self.age
    }
    fn name(&self) -> &str {
        &self.name
    }
}

// TODO：实现 Employee for Manager
impl Employee for Manager {
    fn salary(&self) -> f64 {
        self.salary
    }
    fn job_title(&self) -> &str {
        &self.title
    }
}


// ==================== 题目2：形状体积 ====================
//
// 1. 已定义 trait Area（你写过类似的）
// 2. 定义 supertrait Volume: Area（体积依赖面积）
//    - fn depth(&self) -> f64
//    - fn volume(&self) -> f64（默认实现：area() * depth()，注意 depth 要翻3次）
//

trait Area {
    fn area(&self) -> f64;
}

// TODO：定义 Volume trait，依赖 Area

trait Volume: Area {
    fn depth(&self) -> f64;
    fn volume(&self) -> f64 {
        // TODO：返回 area() * depth()
        self.area() * self.depth()
    }
}

// 3. 定义结构体 Cube { side: f64 }
//    - 实现 Area（面积 = side * side）
//    - 实现 Volume（depth = side，volume 用默认就行）

struct Cube {
    side: f64,
}

// TODO：实现 Area for Cube
impl Area for Cube {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

// TODO：实现 Volume for Cube
impl Volume for Cube {
    fn depth(&self) -> f64 {
        self.side
    }
}


// ==================== 题目3：排序展示 ====================
//
// 1. 定义 trait DisplayItem: Display + PartialOrd
//    这意味着实现了 DisplayItem 的类型必须同时实现 Display 和 PartialOrd
//
// 2. 使用 blanket impl（覆盖实现）：
//    一行代码让所有同时满足 Display + PartialOrd 的类型自动实现 DisplayItem
//
// 3. 定义泛型函数 show_sorted：
//    - 输入：&[T]，其中 T: DisplayItem
//    - 输出：Vec<String>，按从大到小排序后，每个元素转换成 String
//

trait DisplayItem: fmt::Display + PartialOrd {}

// blanket impl：所有实现了 Display + PartialOrd 的类型，自动实现 DisplayItem
impl<T: fmt::Display + PartialOrd> DisplayItem for T {}


fn show_sorted<T: DisplayItem>(items: &[T]) -> Vec<String> {
    // TODO：排序（降序），转成 String 列表
    let mut sorted: Vec<&T> = items.iter().collect();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap());
    sorted.iter().map(|x| x.to_string()).collect()
}


// ==================== main ====================
fn main() {
    // 题目1
    let mgr = Manager {
        name: "张三".to_string(),
        age: 35,
        title: "技术总监".to_string(),
        salary: 25000.0,
    };
    println!("{}", mgr.introduction());
    // 期望：张三，35岁，职位：技术总监，薪资：25000

    // 题目2
    let cube = Cube { side: 3.0 };
    println!("面积: {}, 体积: {}", cube.area(), cube.volume());
    // 期望：面积: 9, 体积: 27

    // 题目3
    let nums = [3, 1, 4, 1, 5];
    let sorted = show_sorted(&nums);
    println!("{:?}", sorted);
    // 期望：["5", "4", "3", "1", "1"]
}
