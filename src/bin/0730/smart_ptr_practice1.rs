// ============================================
// 智能指针入门：Box → Rc → RefCell → 组合
// ============================================
// 新知识点：
//
// 1. Box<T> — 堆上分配数据，最基础的智能指针
// 2. Deref trait — 让 * 解引用自动工作的机制
// 3. Drop trait — 值离开作用域时自动清理
// 4. Rc<T> — 引用计数，多个地方共享所有权
// 5. RefCell<T> — 内部可变性，运行时检查借用
// 6. Rc<RefCell<T>> — 经典组合：共享 + 可变
//
// ============================================

use std::cell::RefCell;
use std::rc::Rc;

// ============================================
// 练习1：Box 基础 — 堆上放数据
// ============================================
// Box::new() 在堆上分配空间，返回一个 Box<T>
// Box 的行为像普通引用，可以用 * 解引用
//
// 提示：
//   let b = Box::new(42);
//   println!("{}", b);    // 自动解引用，打印 42
//   println!("{}", *b);   // 手动解引用，也是 42

fn box_basics() {
    // TODO: 创建一个 Box<i32>，值为 100
    // 打印它（直接和手动解引用两种方式）
    // let number: Box<i32> = todo!("创建 Box<i32>");
    let box1: Box<i32> = Box::new(100);

    println!("直接打印: {}", box1);
    println!("手动解引用: {}", *box1);

    // TODO: 创建一个 Box<String>，值为 "hello smart ptr"
    // 打印它的长度
    // let text: Box<String> = todo!("创建 Box<String>");
    let text1: Box<String> = Box::new("hello".into());

    println!("长度: {}", text1.len());
}

// ============================================
// 练习2：Box 与递归类型
// ============================================
// 递归类型必须在堆上分配，因为编译时无法确定大小
// 经典例子：链表
//
// enum List {
//     Cons(i32, Box<List>),  // Box 让大小确定
//     Nil,
// }

// TODO: 补全 List 枚举定义（递归类型，用 Box 确定大小）
enum List {
    // TODO: 添加 Cons 变体（含 i32 和 Box<List>）
    // TODO: 添加 Nil 变体
    Cons(i32, Box<List>),
    Nil,
}
use List::Cons;
use List::Nil;
fn recursive_type() {
    // TODO: 创建一个链表 1 → 2 → 3 → Nil
    // 格式：Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))))
    // let _list = todo!("创建链表");
    let _list = List::Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));

    println!("✅ 递归链表创建成功");
}

// ============================================
// 练习3：Drop trait — 离开作用域时自动调用
// ============================================
// Drop trait 只有一个方法：fn drop(&mut self)
// 当值离开作用域时，Rust 自动调用 drop()
//
// 常见的 Drop 行为：文件关闭、网络断开、内存释放

struct Noisy {
    id: i32,
}

// TODO: 为 Noisy 实现 Drop trait
// 在 drop 中打印 "Noisy #{} 被销毁了"
impl Drop for Noisy {
    fn drop(&mut self) {
        todo!("实现 Drop::drop")
    }
}

fn drop_trait() {
    let _a = Noisy { id: 1 };
    let _b = Noisy { id: 2 };
    println!("--- 创建了两个 Noisy ---");
    // 离开作用域时，_b 先销毁，_a 后销毁（栈顺序：后进先出）
}

// ============================================
// 练习4：Rc 引用计数 — 多个所有者
// ============================================
// Rc<T>（Reference Counted）允许多个变量共享同一个数据的所有权
// 每次 Rc::clone() 使引用计数 +1
// Rc::strong_count() 查看当前引用计数
//
// 注意：Rc 只能用在单线程场景

fn rc_basics() {
    // TODO: 创建一个 Rc<String>
    let data: Rc<String> = Rc::new("data".into());

    println!("初始引用计数: {}", Rc::strong_count(&data)); // 应该打印 1

    // TODO: 克隆两个引用
    let _a = Rc::clone(&data);
    println!("克隆一次后: {}", Rc::strong_count(&data)); // 应该打印 2

    let _b = Rc::clone(&data);
    println!("克隆两次后: {}", Rc::strong_count(&data)); // 应该打印 3

    // TODO: 在一个新的作用域中再克隆一次
    {
        let _c = Rc::clone(&data);
        println!("内部作用域: {}", Rc::strong_count(&data)); // 应该打印 4
    } // _c 离开作用域，引用计数减 1

    println!("离开内层作用域后: {}", Rc::strong_count(&data)); // 应该打印 3

    // 验证数据是共享的
    println!("数据内容: {}", data);
}

// ============================================
// 练习5：RefCell — 内部可变性
// ============================================
// RefCell<T> 允许在"不可变引用"下修改内部数据
// 借用检查从"编译时"推迟到"运行时"
//
// .borrow() → 返回 Ref<T>（不可变借用）
// .borrow_mut() → 返回 RefMut<T>（可变借用）
//
// 运行时违反借用规则会 panic（不是编译错误）

fn refcell_basics() {
    // TODO: 创建一个 RefCell<i32>，初始值为 42
    let cell: RefCell<i32> = RefCell::new(42);

    // TODO: 用 borrow_mut() 修改值
    *cell.borrow_mut() = 45;

    // TODO: 用 borrow() 读取值并打印
    println!("RefCell 值: {}", cell.borrow());

    // ============================================
    // 运行时会 panic 的例子（取消注释试试看）
    // ============================================
    // let mut_ref = cell.borrow_mut();  // 拿到可变借用
    // let shared_ref = cell.borrow();   // ❌ 运行时 panic！已有可变借用时不能有不可变借用
    // println!("{}", shared_ref);
}

// ============================================
// 练习6：Rc<RefCell<T>> — 共享 + 可变
// ============================================
// 这是 Rust 中最常用的组合模式：
// - Rc: 多个所有者共享数据
// - RefCell: 每个所有者都可以修改数据

fn rc_refcell_combo() {
    // TODO: 创建一个 Rc<RefCell<Vec<i32>>>
    let shared: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));

    // TODO: 克隆两个引用给 user1 和 user2
    let user1 = Rc::clone(&shared);
    let user2 = Rc::clone(&shared);

    // TODO: user1 添加 1, 2, 3
    user1.borrow_mut().push(1);
    user1.borrow_mut().push(2);
    user1.borrow_mut().push(3);

    println!("user1 添加后: {:?}", shared.borrow());

    // TODO: user2 添加 4, 5
    user2.borrow_mut().push(4);
    user2.borrow_mut().push(5);

    // TODO: 打印最终结果（用 shared 或 user1 或 user2 都可以）
    println!("最终数据: {:?}", &shared);
    println!("引用计数: {}", Rc::strong_count(&shared));
}

// ============================================
// 练习7（综合）：任务管理器
// ============================================
// 多个模块共享同一个任务列表：
// - 任务添加模块（可以添加任务）
// - 任务显示模块（可以查看任务）
// - 任务完成模块（可以标记任务完成）
//
// 提示：用 Rc<RefCell<Vec<&str>>> 共享任务列表

#[derive(Debug)]
struct TaskManager {
    // TODO: 用 Rc<RefCell<...>> 存放任务列表
    tasks: Rc<RefCell<Vec<String>>>,
}

impl TaskManager {
    fn new() -> Self {
        // TODO: 创建空的 TaskManager
        TaskManager { tasks: Rc::new(RefCell::new(Vec::new())) }
    }

    // 添加任务
    fn add(&self, task: &str) {
        // TODO: 把 task 添加到 tasks 中
        self.tasks.borrow_mut().push(task.into());
    }

    // 完成任务（移除）
    fn complete(&self, index: usize) {
        // TODO: 如果 index 在范围内，移除该任务
        // 提示：borrow_mut() 然后 .remove(index)
        let mut tasks = self.tasks.borrow_mut();
        if index < tasks.len() {
            tasks.remove(index);
        }
    }

    // 显示所有任务
    fn show(&self) {
        // TODO: 打印所有任务
        println!("{:?}", self.tasks.borrow());
    }
}

fn task_manager_exercise() {
    let manager = TaskManager::new();

    manager.add("学 Box");
    manager.add("学 Rc");
    manager.add("学 RefCell");
    manager.show();

    manager.complete(1);
    manager.show();

    // TODO: 添加两个你的任务
    manager.add("self id");
    manager.add("task2");
    manager.show();
    manager.complete(2);
    manager.show();

}

// ============================================
// main
// ============================================

fn main() {
    println!("=== 练习1：Box 基础 ===");
    box_basics();

    println!("\n=== 练习2：递归类型 ===");
    recursive_type();

    println!("\n=== 练习3：Drop trait ===");
    // drop_trait();

    println!("\n=== 练习4：Rc 引用计数 ===");
    rc_basics();

    println!("\n=== 练习5：RefCell ===");
    refcell_basics();

    println!("\n=== 练习6：Rc<RefCell> 组合 ===");
    rc_refcell_combo();

    println!("\n=== 练习7：任务管理器 ===");
    task_manager_exercise();

    println!("\n✅ 所有练习完成");
}
