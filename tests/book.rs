use honglou::{入梦, 全书, 回次, 网页};
use std::collections::BTreeSet;
use std::io::Write;
use std::process::{Command, Output, Stdio};

#[test]
fn 十二卷一百二十回均有独立正文及源码() {
    let 书 = 入梦();
    assert_eq!(书.len(), 120);
    assert_eq!(书.iter().map(|页| 页.卷).collect::<BTreeSet<_>>().len(), 12);
    let mut 回目 = BTreeSet::new();
    let mut 代码 = BTreeSet::new();
    let mut 眉批 = BTreeSet::new();
    let mut 正文 = BTreeSet::new();
    for (序, 页) in (1..=120).zip(&书) {
        assert_eq!(页.序, 序);
        assert_eq!(页.卷, 书[(序 - 1) / 10 * 10].卷);
        assert!(回目.insert(页.题));
        let (上, 下) = 页.题.split_once('　').unwrap();
        assert_eq!([上.chars().count(), 下.chars().count()], [7, 7], "{序}");
        assert!(!页.刻.is_empty(), "{序}");
        assert!(代码.insert(&页.源));
        assert!(眉批.insert(页.批));
        assert!(页.批.chars().count() > 15);
        assert!(
            页.源.contains("梦.记(") && 页.源.contains("format!("),
            "{序}"
        );
        assert!(!页.源.contains("合: ") && !页.源.contains("演: |"), "{序}");
        for 段 in [页.起, &页.承, 页.合] {
            assert!(正文.insert(段));
            assert!(段.chars().count() >= 25, "{序}: {段}");
            assert!(!段.contains(['{', '}', '�']), "{序}");
            assert!(!段.chars().any(|字| 字.is_ascii_digit()), "{序}");
        }
    }
}

#[test]
fn 晴雯补裘没有截断汉字且后文可见() {
    let 书 = 入梦();
    assert!(书[51].承.contains("一行行接上了"));
    assert!(书[88].承.contains("青、金、碧。原来是晴雯补过的雀金裘"));
    let 线 = 书
        .iter()
        .filter(|页| 页.刻.iter().any(|&(名, _)| 名 == "晴雯"))
        .map(|页| 页.序)
        .collect::<Vec<_>>();
    assert_eq!(线, [31, 52, 74, 77, 78, 109]);
}

#[test]
fn 两种书稿内容完整且重复生成一致() {
    let 书 = 入梦();
    let 文 = 全书(&书);
    let 网 = 网页(&书);
    assert_eq!(文.matches("### 第").count(), 120);
    assert_eq!(网.matches("<article id=").count(), 120);
    assert_eq!(网.matches("<pre><code>").count(), 120);
    assert_eq!(网.matches("<b>眉批</b>").count(), 120);
    assert!(!网.contains("<!--BOOK-->"));
    assert!(!网.contains("<script src="));
    assert!(网.contains("&amp;mut 梦.诗稿"));
    for 页 in &书 {
        assert!(文.contains(&页.承));
        assert!(网.contains(&页.承));
    }
    assert_eq!(文, 全书(&入梦()));
    assert_eq!(网, 网页(&入梦()));
    for (数, 回) in [
        (1, "第一回"),
        (10, "第十回"),
        (81, "第八十一回"),
        (100, "第一百回"),
        (101, "第一百零一回"),
        (110, "第一百一十回"),
        (120, "第一百二十回"),
    ] {
        assert_eq!(回次(数), 回);
    }
}

fn 执行(参数: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_honglou"))
        .args(参数)
        .output()
        .unwrap()
}

fn 输出(参数: &[&str]) -> String {
    let 结果 = 执行(参数);
    assert!(结果.status.success(), "{参数:?}");
    String::from_utf8(结果.stdout).unwrap()
}

#[test]
fn 命令行可以选回查找和追溯旧物() {
    assert!(输出(&[]).contains("天补好了"));
    assert_eq!(输出(&["toc"]).matches('◆').count(), 12);
    assert_eq!(输出(&["96..98"]).matches("一根空绳").count(), 3);
    assert!(输出(&["code", "97"]).contains("梦.旧帕.take()"));
    assert!(输出(&["code", "23"]).contains("两个共享引用"));
    assert!(输出(&["find", "replace_range"]).contains("千针缝到晓钟残"));
    assert!(输出(&["find", "共享引用"]).contains("落花同读西厢字"));
    assert!(输出(&["find", "紫鹃"]).contains("玉在手中人欲去"));
    assert!(输出(&["find", "不存在的词条"]).contains("共 0 回"));
    assert!(输出(&["trace"]).contains("旧帕"));
    let 旧帕 = 输出(&["trace", "旧帕"]);
    assert_eq!(旧帕.lines().count(), 2);
    assert!(旧帕.contains("34") && 旧帕.contains("97"));
    let 书 = 入梦();
    let 末回 = 输出(&["120"]);
    assert!(末回.contains(&书[119].承) && 末回.contains(书[119].合));
}

#[test]
fn 越界与无效参数返回错误() {
    for 参数 in [
        vec!["0"],
        vec!["121"],
        vec!["28..27"],
        vec![".."],
        vec!["find"],
        vec!["code", "x"],
    ] {
        let 结果 = 执行(&参数);
        assert!(!结果.status.success());
        assert!(结果.stdout.is_empty());
        assert!(!结果.stderr.is_empty());
    }
}

#[test]
fn 交互阅读支持前后跳转和掩卷() {
    let mut 进程 = Command::new(env!("CARGO_BIN_EXE_honglou"))
        .args(["read", "96"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    进程
        .stdin
        .take()
        .unwrap()
        .write_all(b"\np\n34\nc\n120\n\n")
        .unwrap();
    let 结果 = 进程.wait_with_output().unwrap();
    assert!(结果.status.success());
    let 文 = String::from_utf8(结果.stdout).unwrap();
    assert_eq!(文.matches("第九十六回").count(), 2);
    assert_eq!(文.matches("第三十四回").count(), 1);
    assert!(文.contains("第九十七回") && 文.contains("梦.旧帕 = Some"));
    assert!(文.contains("石归青埂"));
}
