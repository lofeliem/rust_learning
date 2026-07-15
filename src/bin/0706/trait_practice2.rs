// ============================================================
//  Trait + 泛型 进阶练习（5 道题）
//  只有输入输出要求，没有提示
// ============================================================

// ==================== 题目1：计数器 ====================
//
// 1. 定义 trait Countable，包含以下方法：
//    - fn zero() -> Self
//    - fn one() -> Self
//    - fn add(self, other: Self) -> Self
trait Countable {
    fn zero() -> Self;
    fn one() -> Self;
    fn add(self, other: Self) -> Self;
}
//
// 2. 为 i32 实现 Countable
//
impl Countable for i32 {
    fn zero() -> Self {
        0
    }
    fn one() -> Self {
        1
    }
    fn add(self, other: Self) -> Self {
        self + other
    }
}
// 3. 为 f64 实现 Countable
//
impl Countable for f64 {
    fn zero() -> Self {
        0.0
    }
    fn one() -> Self {
        1.0
    }
    fn add(self, other: Self) -> Self {
        (self + other).clone()
    }
}
// 4. 写一个泛型函数 sum_list：
//    - 输入：&[T]，其中 T: Countable + Copy
//    - 输出：T（所有元素的和，初始值用 zero()）
//    - 提示：add 会消费 self，所以需要 Copy
//
use std::ops::AddAssign;
fn sum_list<T: Countable + Copy + AddAssign>(input: &[T]) -> T {
    let mut total = T::zero();
    for i in input {
        total += *i;
    }
    total
}
// 5. 写一个泛型函数 count_up_to：
//    - 输入：T，其中 T: Countable + Copy（表示上限）
//    - 输出：Vec<T>（从 zero() 开始，每次 add(one())，直到等于上限，含上限）
//    - 示例：count_up_to(3i32) → vec![0, 1, 2, 3]
fn count_up_to<T: Countable + Copy + PartialOrd>(input: T) -> Vec<T> {
    let mut res_len: T = T::zero();
    let one = T::one();
    let mut res = Vec::new();
    while res_len <= input {
        res.push(res_len);
        res_len = res_len.add(one);
    }
    res
}

// ==================== 题目2：可排序的配对 ====================
//
// 1. 定义 trait Comparable，包含方法：
//    - fn compare(&self, other: &Self) -> std::cmp::Ordering
//
trait Comparable {
    fn compare(&self, other: &Self) -> std::cmp::Ordering;
}
// 2. 为 i32 实现 Comparable（数值大的算 Greater）
//
// impl Comparable for i32 {
//     fn compare(&self, other: &Self) -> std::cmp::Ordering {

//     }
// }
// 3. 为 String 实现 Comparable（按字母顺序，String 已经有 .cmp() 方法）
//
// 4. 定义泛型结构体 Pair<T>：
//    - 字段：first: T, second: T
//    - 方法 new(first: T, second: T) -> Self
//    - 方法 bigger(&self) -> &T，返回两者中较大的
//    - 方法 is_same(&self) -> bool，两者相等返回 true
//    - 所有方法要求 T: Comparable
//
// 5. 写一个泛型函数 sort_pairs：
//    - 输入：Vec<Pair<T>>，其中 T: Comparable
//    - 输出：Vec<Pair<T>>，按每个 pair 中较大的值升序排列
//    - 如果两个 pair 的较大值相等，则按较小值比较

// ==================== 题目3：数据验证器 ====================
//
// 1. 定义 trait Validator，包含方法：
//    - fn validate(&self) -> bool
//    - fn error_message(&self) -> String（验证失败时返回错误信息）
//
trait Validator {
    fn validate(&self) -> bool;
    fn error_message(&self) -> String;
}
// 2. 定义结构体 Age(u32)，实现 Validator：
//    - 0 < age <= 150 才算有效
//    - 错误信息："年龄必须在 1~150 之间"
//
struct Age(u32);
impl Validator for Age {
    fn validate(&self) -> bool {
        self.0 > 0 && self.0 < 150
    }
    fn error_message(&self) -> String {
        String::from("年龄必须在 1~150 之间")
    }
}
// 3. 定义结构体 Email(String)，实现 Validator：
//    - 包含 '@' 和 '.' 才算有效
//    - 错误信息："邮箱格式无效"
//
struct Email(String);
impl Validator for Email {
    fn validate(&self) -> bool {
        self.0.contains('@') && self.0.contains('.')
    }
    fn error_message(&self) -> String {
        "邮箱格式无效".to_string()
    }
}
// 4. 定义泛型结构体 Form<T: Validator>：
//    - 字段：field_name: String, value: T
//    - 方法 new(field_name: &str, value: T) -> Self
//    - 方法 check(&self) -> Result<(), String>，验证通过返回 Ok，失败返回 Err(错误信息)
//
struct Form<T: Validator> {
    field_name: String,
    value: T,
}
impl<T: Validator> Form<T> {
    fn new(field_name: &str, value: T) -> Self {
        Form {
            field_name: field_name.to_string(),
            value: value,
        }
    }
    fn check(&self) -> Result<(), String> {
        if self.value.validate() {
            Ok(())
        } else {
            Err(self.value.error_message())
        }
    }
}
// 5. 写一个泛型函数 validate_all：
//    - 输入：&[Form<T>]，其中 T: Validator
//    - 输出：Vec<String>，只返回验证失败的表单项的描述
//    - 描述格式："字段「{field_name}」: {error_message}"
fn validate_all<T: Validator>(form_arr: &[Form<T>]) -> Vec<String> {
    let mut err_res = Vec::new();
    for item in form_arr {
        let res = item.value.validate();
        if res == false {
            let cur = format!(
                "字段「{}」: {}",
                item.field_name,
                item.value.error_message()
            );
            err_res.push(cur);
        }
    }
    return err_res;
}

// ==================== 题目4：形状面积 ====================
//
// 1. 定义 trait Area，包含方法：
//    - fn area(&self) -> f64
//    - fn name(&self) -> &str
//
trait Area {
    fn area(&self) -> f64;
    fn name(&self) -> &str;
}
// 2. 定义结构体 Circle { radius: f64 }，实现 Area
//
struct Circle {
    radius: f64,
}
impl Area for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    fn name(&self) -> &str {
        "圆形"
    }
}
// 3. 定义结构体 Rectangle { width: f64, height: f64 }，实现 Area
//
struct Rectangle {
    width: f64,
    height: f64,
}
impl Area for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
    fn name(&self) -> &str {
        "矩形"
    }
}
// 4. 定义结构体 Triangle { base: f64, height: f64 }，实现 Area
//
struct Triangle {
    base: f64,
    height: f64,
}
impl Area for Triangle {
    fn area(&self) -> f64 {
        self.base * self.height * 0.5
    }
    fn name(&self) -> &str {
        "三角形"
    }
}
// 5. 定义泛型结构体 Canvas<T: Area>：
//    - 字段：shapes: Vec<T>
//    - 方法：new() -> Self
//    - 方法：add(&mut self, shape: T)
//    - 方法：total_area(&self) -> f64
//    - 方法：largest(&self) -> Option<&T>
//
struct Canvas<T: Area> {
    shapes: Vec<T>,
}
impl<T: Area> Canvas<T> {
    fn new() -> Self {
        Canvas { shapes: Vec::new() }
    }
    fn add(&mut self, shape: T) {
        self.shapes.push(shape)
    }
    fn total_area(&self) -> f64 {
        let mut total = 0.0;
        // 为什么要&self.shapes
        for item in &self.shapes {
            total += item.area();
        }
        return total;
    }
    fn largest(&self) -> Option<&T> {
        let mut largest_shape = None;
        let mut cur_largest_area = 0.0;
        for item in &self.shapes {
            if cur_largest_area < item.area() {
                largest_shape = Some(item);
                cur_largest_area = item.area();
            }
        }
        return largest_shape;
    }
}
// 6. 写一个泛型函数 compare_areas：
//    - 输入：两个 &T，其中 T: Area
//    - 输出：打印 "{name1} 的面积比 {name2} 大/小/相等"
fn compare_areas<T: Area>(a: &T, b: &T) -> String {
    let area1 = a.area();
    let area2 = b.area();
    let mut tips = String::from(" ");
    if area1 > area2 {
        tips = String::from("大");
    } else if area1 < area2 {
        tips = String::from("小");
    } else {
        tips = String::from("相等");
    }
    return format!("{} 的面积比 {} {}", a.name(), b.name(), tips);
}
// ==================== 题目5：缓存 ====================
//
// 1. 定义 trait Computable，包含方法：
//    - fn compute(&self) -> i32（计算一个结果）
//
trait Computable {
    fn compute(&self) -> i32;
}
// 2. 定义结构体 Add { a: i32, b: i32 }，实现 Computable（返回 a + b）
//
struct Add {
    a: i32,
    b: i32,
}
impl Computable for Add {
    fn compute(&self) -> i32 {
        self.a + self.b
    }
}
// 3. 定义结构体 Multiply { a: i32, b: i32 }，实现 Computable（返回 a * b）
//
struct Multiply {
    a: i32,
    b: i32,
}
impl Computable for Multiply {
    fn compute(&self) -> i32 {
        self.a * self.b
    }
}
// 4. 定义泛型结构体 Cache<T: Computable>：
//    - 字段：item: T, cached_value: Option<i32>
//    - 方法：new(item: T) -> Self（cached_value 初始为 None）
//    - 方法：get(&mut self) -> i32
//      - 如果 cached_value 是 Some，直接返回
//      - 如果是 None，调用 item.compute()，存起来，返回
//    - 方法：invalidate(&mut self)（清除缓存，cached_value 设为 None）
//
struct Cache<T: Computable> {
    item: T,
    cached_value: Option<i32>
}
impl<T: Computable> Cache<T> {
    fn new(item: T) -> Self {
        Cache { item, cached_value: None }
    }
    fn get(&mut self) -> i32 {
        match self.cached_value {
            Some(v) => v,
            None => {
                let res = self.item.compute();
                self.cached_value = Some(res);
                res
            }
        }
    }
    fn invalidate(&mut self) {
        self.cached_value = None
    }
}
// 5. 写一段 main 测试代码，验证：
//    - 第一次 get 会计算
//    - 第二次 get 直接用缓存（不会重复计算）
//    - invalidate 之后 get 会重新计算
//    提示：可以在 compute 里打印一句话，观察被调用了几次

// ==================== main ====================
fn main() {
    // ===== 第1题测试 =====
    println!("===== 题目1：计数器 =====");

    // 测试 sum_list
    let ints = [1, 2, 3, 4, 5];
    let sum = sum_list(&ints);
    println!("sum_list({:?}) = {}", ints, sum);
    // 期望输出：15

    let floats = [1.5, 2.5, 3.0];
    let sum_f = sum_list(&floats);
    println!("sum_list({:?}) = {}", floats, sum_f);
    // 期望输出：7.0

    // 测试 count_up_to
    let up_to_3 = count_up_to(3i32);
    println!("count_up_to(3) = {:?}", up_to_3);
    // 期望输出：[0, 1, 2, 3]

    let up_to_0 = count_up_to(0i32);
    println!("count_up_to(0) = {:?}", up_to_0);
    // 期望输出：[0]

    // ===== 第3题测试 =====
    println!("\n===== 题目3：数据验证器 =====");

    // 测试 Form<Age>
    let age_form = Form::new("年龄", Age(25));
    match age_form.check() {
        Ok(()) => println!("{}: 通过 ✅", age_form.field_name),
        Err(e) => println!("{}: {}", age_form.field_name, e),
    }

    let age_form2 = Form::new("年龄", Age(200));
    match age_form2.check() {
        Ok(()) => println!("{}: 通过 ✅", age_form2.field_name),
        Err(e) => println!("{}: {}", age_form2.field_name, e),
    }

    // 测试 Form<Email>
    let email_form = Form::new("邮箱", Email("test@example.com".to_string()));
    match email_form.check() {
        Ok(()) => println!("{}: 通过 ✅", email_form.field_name),
        Err(e) => println!("{}: {}", email_form.field_name, e),
    }

    let email_form2 = Form::new("邮箱", Email("bad-email".to_string()));
    match email_form2.check() {
        Ok(()) => println!("{}: 通过 ✅", email_form2.field_name),
        Err(e) => println!("{}: {}", email_form2.field_name, e),
    }

    // 测试 validate_all
    let forms: Vec<Form<Age>> = vec![
        Form::new("年龄", Age(25)),
        Form::new("年龄", Age(0)),
        Form::new("年龄", Age(200)),
    ];
    let errors = validate_all(&forms);
    println!("validate_all 结果: {:?}", errors);
    // 期望输出：["字段「年龄」: 年龄必须在 1~150 之间", "字段「年龄」: 年龄必须在 1~150 之间"]

    // ===== 第4题测试 =====
    println!("\n===== 题目4：形状面积 =====");

    // 测试单个形状的面积
    let circle = Circle { radius: 3.0 };
    println!("{} 面积: {:.2}", circle.name(), circle.area());
    // 期望：圆形 面积: 28.27

    let rect = Rectangle {
        width: 4.0,
        height: 5.0,
    };
    println!("{} 面积: {:.2}", rect.name(), rect.area());
    // 期望：长方形 面积: 20.00

    let tri = Triangle {
        base: 6.0,
        height: 4.0,
    };
    println!("{} 面积: {:.2}", tri.name(), tri.area());
    // 期望：三角形 面积: 12.00

    // 测试 compare_areas（同类型比较）
    println!();
    println!(
        "{}",
        compare_areas(
            &rect,
            &Rectangle {
                width: 2.0,
                height: 2.0
            }
        )
    ); // 大矩形 vs 小矩形
    println!("{}", compare_areas(&circle, &Circle { radius: 1.0 })); // 大圆 vs 小圆

    // 测试 Canvas<Circle>
    let mut canvas = Canvas::new();
    canvas.add(Circle { radius: 1.0 });
    canvas.add(Circle { radius: 2.0 });
    canvas.add(Circle { radius: 3.0 });
    println!("\n画布总面��: {:.2}", canvas.total_area());
    // 期望：3.14 + 12.57 + 28.27 ≈ 43.98
    match canvas.largest() {
        Some(shape) => println!("最大形状: {} (面积: {:.2})", shape.name(), shape.area()),
        None => println!("画布是空的"),
    }
    // 期望：最大形状: 圆形 (面积: 28.27)

    // ===== 第5题测试 =====
    println!("\n===== 题目5：缓存 =====");

    // TODO: 写完 Cache 后取消注释
    let add = Add { a: 3, b: 4 };
    let mut cache = Cache::new(add);
    println!("第1次 get: {}", cache.get());  // 应该计算 3+4=7
    println!("第2次 get: {}", cache.get());  // 直接用缓存，不重复计算
    cache.invalidate();
    println!("清除缓存后 get: {}", cache.get());  // 重新计算

    let mul = Multiply { a: 5, b: 6 };
    let mut cache2 = Cache::new(mul);
    println!("第1次 get: {}", cache2.get());  // 应该计算 5*6=30
}
