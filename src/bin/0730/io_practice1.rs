// ============================================
// 文件 I/O 基础：读取、写入、目录操作
// ============================================
// 新知识点：
//
// 1. std::fs::read_to_string — 读取文件到 String
// 2. std::fs::write — 写入文件
// 3. std::fs::create_dir / create_dir_all — 创建目录
// 4. std::fs::read_dir — 遍历目录
// 5. Path / PathBuf — 路径操作
// 6. ? 运算符在 I/O 中的应用（返回 std::io::Result）
//
// ============================================

use std::collections::hash_map::Entry;
use std::fs;
use std::io;
use std::path::Path;

// ============================================
// 练习1：读取文件内容
// ============================================
// 实现一个函数，接收文件路径，返回文件内容
// 提示：fs::read_to_string(path) 返回 Result<String>

fn read_file(path: &str) -> io::Result<String> {
    // TODO: 用 fs::read_to_string 读取文件
    fs::read_to_string(path)
}

// ============================================
// 练习2：写入文件
// ============================================
// 实现一个函数，把内容写入指定文件
// 提示：fs::write(path, content) 返回 Result<()>

fn write_file(path: &str, content: &str) -> io::Result<()> {
    // TODO: 用 fs::write 写入文件
    fs::write(path, content)
}

// ============================================
// 练习3：创建目录
// ============================================
// 实现一个函数，创建目录（如果目录已存在也不要报错）
// 提示：用 create_dir_all（不是 create_dir）

fn create_directory(path: &str) -> io::Result<()> {
    // TODO: 用 fs::create_dir_all 创建目录
    fs::create_dir_all(path)
}

// ============================================
// 练习4：列出目录中的文件
// ============================================
// 实现一个函数，列出指定目录下的所有文件名
// 提示：fs::read_dir? → 遍历 → entry?.path() → file_name

fn list_files(path: &str) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    // TODO: 用 fs::read_dir 遍历目录
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        files.push(name);
    }
    Ok(files)
    // 1. for entry in fs::read_dir(path)? { ... }
    // 2. entry? 拿到 DirEntry
    // 3. entry.path() 拿到 PathBuf
    // 4. file_name() 拿到 OsStr → to_string_lossy() → to_string()
}

// ============================================
// 练习5：文件是否存在
// ============================================
// 实现一个函数，判断文件是否存在
// 提示：path.exists() 或 path.is_file()

fn file_exists(path: &str) -> bool {
    // TODO: 用 Path::new(path).exists()
    Path::new(path).exists()
}

// ============================================
// 练习6：复制文件
// ============================================
// 实现一个函数，把 source 复制到 dest
// 提示：fs::copy(source, dest) 返回 Result<u64>（复制的字节数）

fn copy_file(source: &str, dest: &str) -> io::Result<u64> {
    // TODO: 用 fs::copy
    fs::copy(source, dest)
}

// ============================================
// 练习7：读取文件元信息
// ============================================
// 实现一个函数，返回文件大小（字节数）
// 提示：fs::metadata(path)? → .len()

fn file_size(path: &str) -> io::Result<u64> {
    // TODO: 用 fs::metadata
    let meta = fs::metadata(path)?;
    Ok(meta.len())
}

// ============================================
// 练习8（综合）：文件管理器
// ============================================
// 实现一个函数，接收目录路径，返回该目录下所有 .txt 文件的
// 文件名和大小（字节数）列表
//
// 返回格式：Vec<(String, u64)> — (文件名, 文件大小)

fn list_txt_files(dir: &str) -> io::Result<Vec<(String, u64)>> {
    let mut result = Vec::new();
    // TODO:
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let size = path.metadata()?.len();
        let extension = path.extension();
        if let Some(v) = extension {
            if v == "txt" {
                result.push((name, size));
            }
        }
    }
    Ok(result)
    // 1. 遍历目录
    // 2. 检查扩展名是否为 "txt"
    //    entry.path().extension() 返回 Option<&OsStr>
    //    然后比较是否等于 "txt"
    // 3. 如果是，获取 metadata 的 len()
    // 4. 把 (文件名, 大小) 加入 result
}

fn main() -> io::Result<()> {
    // 这个 main 函数返回 io::Result<()>
    // 所以里面可以直接用 ?

    println!("=== 文件 I/O 练习 ===");

    // 先准备测试文件
    fs::write("test_hello.txt", "你好，Rust 文件 I/O！")?;
    println!("已创建 test_hello.txt");

    // 练习1：读取
    println!("\n--- 练习1：读取文件 ---");
    let content = read_file("test_hello.txt")?;
    println!("文件内容: {}", content);

    // 练习2：写入
    println!("\n--- 练习2：写入文件 ---");
    write_file("test_output.txt", "这是写入的内容")?;
    let check = fs::read_to_string("test_output.txt")?;
    println!("写入验证: {}", check);

    // 练习3：创建目录
    println!("\n--- 练习3：创建目录 ---");
    create_directory("./my_data/sub_dir")?;
    println!("目录已创建: ./my_data/sub_dir");

    // 练习4：列出文件
    println!("\n--- 练习4：列出目录 ---");
    fs::write("./my_data/a.txt", "aaa")?;
    fs::write("./my_data/b.txt", "bbb")?;
    fs::write("./my_data/c.rs", "fn main() {}")?;
    let files = list_files("./my_data")?;
    println!("文件列表: {:?}", files);

    // 练习5：判断存在
    println!("\n--- 练习5：文件是否存在 ---");
    println!("test_hello.txt: {}", file_exists("test_hello.txt"));
    println!("not_exist.txt: {}", file_exists("not_exist.txt"));

    // 练习6：复制
    println!("\n--- 练习6：复制文件 ---");
    let bytes = copy_file("test_hello.txt", "test_hello_copy.txt")?;
    println!("已复制 {} 字节", bytes);

    // 练习7：文件大小
    println!("\n--- 练习7：文件大小 ---");
    let size = file_size("test_hello.txt")?;
    println!("test_hello.txt 大小: {} 字节", size);

    // 练习8：综合
    println!("\n--- 练习8：列出 .txt 文件 ---");
    let txt_files = list_txt_files("./my_data")?;
    println!("txt 文件: {:?}", txt_files);

    // 清理测试文件
    fs::remove_file("test_hello.txt")?;
    fs::remove_file("test_output.txt")?;
    fs::remove_file("test_hello_copy.txt")?;
    fs::remove_dir_all("./my_data")?;
    println!("\n✅ 测试文件已清理");

    Ok(())
}