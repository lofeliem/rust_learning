// ============================================
// 智能指针入门 — 标准答案
// ============================================

use std::cell::RefCell;
use std::rc::Rc;

// ============================================
// 练习1：Box 基础
// ============================================

fn box_basics() {
    let number: Box<i32> = Box::new(100);
    println!("直接打印: {}", number);
    println!("手动解引用: {}", *number);

    let text: Box<String> = Box::new(String::from("hello smart ptr"));
    println!("长度: {}", text.len()); // Box 自动解引用
}

// ============================================
// 练习2：递归类型
// ============================================

enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn recursive_type() {
    let _list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))));
    println!("✅ 递归链表创建成功");
}

// ============================================
// 练习3：Drop trait
// ============================================

struct Noisy {
    id: i32,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("Noisy #{} 被销毁了", self.id);
    }
}

fn drop_trait() {
    let _a = Noisy { id: 1 };
    let _b = Noisy { id: 2 };
    println!("--- 创建了两个 Noisy ---");
    // _b 先销毁，_a 后销毁（栈：后进先出）
}

// ============================================
// 练习4：Rc 引用计数
// ============================================

fn rc_basics() {
    let data: Rc<String> = Rc::new(String::from("共享数据"));

    println!("初始引用计数: {}", Rc::strong_count(&data)); // 1

    let _a = Rc::clone(&data);
    println!("克隆一次后: {}", Rc::strong_count(&data)); // 2

    let _b = Rc::clone(&data);
    println!("克隆两次后: {}", Rc::strong_count(&data)); // 3

    {
        let _c = Rc::clone(&data);
        println!("内部作用域: {}", Rc::strong_count(&data)); // 4
    } // _c drop

    println!("离开内层作用域后: {}", Rc::strong_count(&data)); // 3
    println!("数据内容: {}", data);
}

// ============================================
// 练习5：RefCell 内部可变性
// ============================================

fn refcell_basics() {
    let cell: RefCell<i32> = RefCell::new(42);

    *cell.borrow_mut() = 100;
    println!("RefCell 值: {}", cell.borrow());

    // 运行时 panic（取消注释看看）：
    // let mut_ref = cell.borrow_mut();
    // let shared_ref = cell.borrow(); // ❌ panic!
}

// ============================================
// 练习6：Rc<RefCell<T>> 组合
// ============================================

fn rc_refcell_combo() {
    let shared: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));

    let user1 = Rc::clone(&shared);
    let user2 = Rc::clone(&shared);

    user1.borrow_mut().push(1);
    user1.borrow_mut().push(2);
    user1.borrow_mut().push(3);

    println!("user1 添加后: {:?}", shared.borrow());

    user2.borrow_mut().push(4);
    user2.borrow_mut().push(5);

    println!("最终数据: {:?}", user1.borrow());
    println!("引用计数: {}", Rc::strong_count(&shared));
}

// ============================================
// 练习7（综合）：任务管理器
// ============================================

#[derive(Debug)]
struct TaskManager {
    tasks: Rc<RefCell<Vec<String>>>,
}

impl TaskManager {
    fn new() -> Self {
        TaskManager {
            tasks: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn add(&self, task: &str) {
        self.tasks.borrow_mut().push(String::from(task));
    }

    fn complete(&self, index: usize) {
        let mut tasks = self.tasks.borrow_mut();
        if index < tasks.len() {
            let removed = tasks.remove(index);
            println!("✅ 已完成: {}", removed);
        }
    }

    fn show(&self) {
        println!("📋 当前任务:");
        for (i, task) in self.tasks.borrow().iter().enumerate() {
            println!("  {}. {}", i, task);
        }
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

    manager.add("学 Rc<RefCell>");
    manager.add("练习综合题");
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
    drop_trait();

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
