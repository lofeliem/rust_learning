// ============================================
// 文件 I/O 基础 — 标准答案
// ============================================

use std::fs;
use std::io;
use std::path::Path;

// ============================================
// 练习1：读取文件内容
// ============================================
// fs::read_to_string 直接把整个文件读到 String
// 不成功就 ? 返回 Err

fn read_file(path: &str) -> io::Result<String> {
    fs::read_to_string(path)
}

// ============================================
// 练习2：写入文件
// ============================================
// fs::write 覆盖写入，不关心写什么，只关心写没写成

fn write_file(path: &str, content: &str) -> io::Result<()> {
    fs::write(path, content)
}

// ============================================
// 练习3：创建目录
// ============================================
// create_dir_all 递归创建，目录已存在也不报错
// 比 create_dir 好用

fn create_directory(path: &str) -> io::Result<()> {
    fs::create_dir_all(path)
}

// ============================================
// 练习4：列出目录中的文件
// ============================================
// fs::read_dir 返回迭代器，每次 yield 一个 Result<DirEntry>
// 所以需要两层 ?：一层在 read_dir，一层在每个 entry

fn list_files(path: &str) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    // read_dir 返回 Result<ReadDir>，用 ? 拿到迭代器
    for entry in fs::read_dir(path)? {
        // 每个 entry 是 Result<DirEntry>，用 ? 拿到 DirEntry
        let entry = entry?;
        // entry.path() → PathBuf（./my_data/a.txt）
        // entry.file_name() → OsString（a.txt）
        // to_string_lossy() → Cow<str>，转成 String
        let name = entry.file_name().to_string_lossy().to_string();
        files.push(name);
    }
    Ok(files)
}

// ============================================
// 练习5：文件是否存在
// ============================================
// Path::new().exists() 返回 bool，不返回 Result
// 注意：要先 use std::path::Path

fn file_exists(path: &str) -> bool {
    Path::new(path).exists()
}

// ============================================
// 练习6：复制文件
// ============================================
// fs::copy 返回 Result<u64>，u64 是复制的字节数

fn copy_file(source: &str, dest: &str) -> io::Result<u64> {
    fs::copy(source, dest)
}

// ============================================
// 练习7：读取文件大小
// ============================================
// fs::metadata 拿文件元信息，.len() 是字节数

fn file_size(path: &str) -> io::Result<u64> {
    let meta = fs::metadata(path)?;
    Ok(meta.len())
}

// ============================================
// 练习8（综合）：列出 .txt 文件及大小
// ============================================
// entry.path().extension() 返回 Option<&OsStr>
// 用 and_then 或 match 拿到扩展名，然后比较

fn list_txt_files(dir: &str) -> io::Result<Vec<(String, u64)>> {
    let mut result = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        // 检查扩展名是否是 "txt"
        if path.extension().and_then(|s| s.to_str()) == Some("txt") {
            let name = entry.file_name().to_string_lossy().to_string();
            let size = entry.metadata()?.len();
            result.push((name, size));
        }
    }
    Ok(result)
}

fn main() -> io::Result<()> {
    println!("=== 文件 I/O 答案演示 ===");

    // —— 写 ——
    fs::write("test_hello.txt", "你好，Rust 文件 I/O！")?;
    println!("✅ 已创建 test_hello.txt");

    // 练习1：读
    let content = read_file("test_hello.txt")?;
    println!("✅ 读取: {}", content);

    // 练习2：写
    write_file("test_output.txt", "这是写入的内容")?;
    let check = fs::read_to_string("test_output.txt")?;
    println!("✅ 写入: {}", check);

    // 练习3：建目录
    create_directory("./my_data/sub_dir")?;
    println!("✅ 已建目录 ./my_data/sub_dir");

    // 练习4：遍历
    fs::write("./my_data/a.txt", "aaa")?;
    fs::write("./my_data/b.txt", "bbb")?;
    fs::write("./my_data/c.rs", "fn main() {}")?;
    let files = list_files("./my_data")?;
    println!("✅ 文件列表: {:?}", files);

    // 练习5：存在判断
    println!("✅ test_hello.txt 存在? {}", file_exists("test_hello.txt"));
    println!("✅ 不存在的文件?   {}", file_exists("not_exist.txt"));

    // 练习6：复制
    let bytes = copy_file("test_hello.txt", "test_hello_copy.txt")?;
    println!("✅ 已复制 {} 字节", bytes);

    // 练习7：大小
    let size = file_size("test_hello.txt")?;
    println!("✅ 文件大小: {} 字节", size);

    // 练习8：列出 txt
    let txt_files = list_txt_files("./my_data")?;
    println!("✅ txt 文件: {:?}", txt_files);

    // 清理
    fs::remove_file("test_hello.txt")?;
    fs::remove_file("test_output.txt")?;
    fs::remove_file("test_hello_copy.txt")?;
    fs::remove_dir_all("./my_data")?;
    println!("✅ 测试文件已清理");

    Ok(())
}
