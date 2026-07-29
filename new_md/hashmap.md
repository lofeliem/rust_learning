# *entry(word).or_insert(0) += 1
1. entry() 返回 Entry 枚举（Occupied 或 Vacant）
2. 如果 word 存在
3. 不插入，直接返回 &mut 已有值
4. 如果 word 不存在
5. 插入0 返回 &mut 0
6. 最后解引用 +1

```rust
// 第 1 步：entry() 返回 Entry 枚举（Occupied 或 Vacant）
let entry = map.entry(word);

// 第 2 步：or_insert(0) 
//   - word 不存在 → 插入 0，返回 &mut 0
//   - word 已存在 → 不插入，直接返回 &mut 已有值
//   总之：返回 &mut i32
let entry_ref: &mut i32 = entry.or_insert(0);

// 第 3 步：*entry_ref 解引用拿到值，+= 1 累加
*entry_ref += 1;
```
