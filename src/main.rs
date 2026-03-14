fn main() {
    println!("=== Rust 生命周期演示 ===\n");

    // 1. 生命周期的基本概念
    // 生命周期是 Rust 用来确保引用始终有效的工具

    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        // result = longest(string1.as_str(), string2.as_str());
        result = longest(&string1, &string2);
        println!("最长的字符串: {}", result);
    }
    // string2 在这里已经被销毁，但 result 仍然有效
    // 因为 result 的生命周期是 'a，它等于 string1 的生命周期

    // 2. 结构体中的生命周期
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let i = ImportantExcerpt {
        part: first_sentence,
    };
    println!("引用: {}", i.part);

    // 3. 生命周期省略规则
    // 多数情况下 Rust 会自动推断生命周期
    let s = String::from("hello");
    let result = get_str(&s);
    println!("返回的字符串: {}", result);

    // 4. 'static 生命周期
    // 静态字符串字面量拥有 'static 生命周期
    let s: &'static str = "我有静态生命周期";
    println!("静态生命周期: {}", s);

    println!("\n=== 总结 ===");
    println!("生命周期标记：'a, 'b, 'c 等");
    println!("生命周期确保引用在使用的期间始终有效");
    println!("结构体中的引用需要标注生命周期");
    println!("'static 生命周期表示程序整个运行期间都有效");
}

// 显式标注生命周期的函数
// 'a 表示返回值的生命周期与输入引用的生命周期相同
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// 结构体中的生命周期
struct ImportantExcerpt<'a> {
    // part 字段的生命周期不能超过结构体实例的生命周期
    part: &'a str,
}

fn get_str(s: &str) -> &str {
    // Rust 会自动推断这里不需要显式标注
    s
}
