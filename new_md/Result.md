> 具体应用比较关键的肯定是错误的捕获处理

## .map()
只针对成功的数据，里面可使用闭包获取value
```rust
fs::read_to_string().map(|v| println!("{}", v));
```
## .map_err()
只针对错误的情况，里面可使用闭包获取具体的erro message
```rust
fs::read_to_string().map_err(|e| format!("发生错误: {}", e));
```