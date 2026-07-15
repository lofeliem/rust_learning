// 先定义一个 trait
trait Greet {
    fn greet(&self);
}

impl Greet for String {
    fn greet(&self) {
        println!("你好，{}", self);
    }
}

fn main() {
    let name = "小明".to_string();
    name.greet();  // ❌ 报错：没有 Greet 在作用域内
}
