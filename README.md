# Rust Lifetime Demo

## 简介

演示 Rust 生命周期系统，确保引用始终有效。

## 基本原理

生命周期是 Rust 用来追踪引用有效期的机制，防止悬空引用。

### 生命周期标记

使用 `'a`, `'b` 等标记引用之间的关系。

## 启动和使用

```bash
cargo run
```

## 教程

### 基本用法

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

### 结构体中的生命周期

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}
```

### 'static 生命周期

静态字符串字面量拥有 `'static` 生命周期：

```rust
let s: &'static str = "我有静态生命周期";
```
