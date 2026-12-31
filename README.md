# 石头记.rs

> 天补好了。女娲收工那日，我在山脚下等她来搬，等到身下的小草从我肩上探出头。

《红楼梦》十二卷、一百二十回的 Rust 缩写改编。补天剩下的顽石替绛珠记泪账，后来又记下许多用银子算不清的人情。每回有一副新拟的七言回目、三段故事、一段可执行的 Rust 和一则讲代码的眉批。

回次参照[维基文库《红楼梦》一百二十回汇校本](https://zh.wikisource.org/wiki/紅樓夢)。第一至八卷对应前八十回，第九至十二卷对应后四十回。为便于短篇连读，场景有所取舍，口吻、对白和细节有虚构，部分诗文和铭文沿用原著。书中人物的见闻及石头的猜想都属于这次改写。

## 读书

- 下载 [book/红楼梦.html](book/红楼梦.html) 后双击即可离线阅读。在 GitHub 文件页可点右上角的下载按钮。按左右方向键翻回，按 `/` 搜索回数、人物、句子、Rust 函数或眉批。点“石上新刻”中的名字可追踪一条线索，可能提前看到结局。字号、夜读和上次读到的回目在浏览器允许时保存在本机。
- [book/红楼梦.md](book/红楼梦.md) 适合只读故事。两份书稿均由同一个 Rust 程序导出。
- 安装 Rust 后，在项目根目录运行 `cargo run` 即可在终端逐回翻阅。按回车向后，输入 `p` 向前，输入回数跳转，`c` 看本回代码和眉批，`q` 退出。输出重定向时默认只印第一回。

源码压缩包内附两种书稿，未附可执行文件、编译器或构建缓存。解压后可以直接读书，也可以用自己的 Rust 工具链重新编译。

## 在 PowerShell 中运行

在项目根目录打开终端。首次从 GitHub 下载的源码需要先编译一次，再任选下方命令运行。

```powershell
cargo build --release --locked
Copy-Item -LiteralPath .\target\release\honglou.exe -Destination .\book\honglou.exe
```

```powershell
.\book\honglou.exe toc
.\book\honglou.exe read 23
.\book\honglou.exe 27
.\book\honglou.exe 96..98
.\book\honglou.exe code 34
.\book\honglou.exe find 晴雯
.\book\honglou.exe find replace_range
.\book\honglou.exe trace
.\book\honglou.exe trace 通灵玉
.\book\honglou.exe all
.\book\honglou.exe --help
```

`find` 检索包含关键词的回目，`trace` 按石头账簿中的条目名精确查找。比如 `find 香菱` 可以读到她作为香菱的故事，`trace 英莲` 可以串起她改名前后的遭遇。

## 编译与再版

项目只用 Rust 标准库，采用 2021 版语法。已有 Rust 工具链时，可以跨平台直接运行以下命令。

```sh
cargo run -- 27
cargo run -- code 97
cargo test --locked
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo run --release -- export
```

Windows 上也可以用项目内的 `cargo-local.cmd`。它优先使用 `.tools\rust` 内的便携工具链，找不到时使用已安装的 Cargo，只为当前命令设置路径。重新生成 Windows 版可执行文件和书稿时，在根目录运行以下命令。

```powershell
.\cargo-local.cmd test --offline --locked
.\cargo-local.cmd build --offline --locked --release
.\target\release\honglou.exe export
Copy-Item -LiteralPath .\target\release\honglou.exe -Destination .\book\honglou.exe
```

`export` 默认覆盖 `book` 中的同名 HTML 和 Markdown。可用 `export 试读` 另选目录。改写故事请编辑源码，避免直接修改导出文件。

## 从哪里读代码

| 入口 | 内容 |
| --- | --- |
| [src/book/mod.rs](src/book/mod.rs) | 十二卷顺次执行，共用一份“尘世”。无论跳到哪一回，都从第一回开始计算 |
| [src/book/v03.rs](src/book/v03.rs) | 第二十三回，两处共享引用共读一本《会真记》 |
| [src/book/v04.rs](src/book/v04.rs) 和 [v10.rs](src/book/v10.rs) | 第三十四回把两方旧帕移入匣中，第九十七回取出旧帕和诗稿 |
| [src/book/v06.rs](src/book/v06.rs) 和 [v09.rs](src/book/v09.rs) | 第五十二回按 UTF-8 字节边界补裘，第八十九回借读同一件衣裳的花纹 |
| [src/book/v12.rs](src/book/v12.rs) | 真玉归来、刘姥姥还情、顽石归山 |
| [src/main.rs](src/main.rs) 和 [src/render.rs](src/render.rs) | 命令行阅读、Markdown 与单文件 HTML 导出 |
| [tests/book.rs](tests/book.rs) | 逐回结构、双版本一致性、命令行及翻页测试 |

每回的“起”和“合”是写定的叙述，“演”是生成第二段的闭包。排版时把其中的十进制数词转成中文。阅读页与终端按缩进从同一份卷文件提取“演”的内部代码，省去了外层的 `|梦| { … }`。单独复制这几行需要上下文，可以直接运行 `cargo run -- code 23` 对照结果。

## 许可协议

本项目原创代码、改编文本及相关文档采用 [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)。原著中已属公有领域的文字不受本项目许可证的新增限制；第三方材料仍适用各自原有的权利及许可条件。

