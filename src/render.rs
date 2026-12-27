use crate::页;
use std::fmt::Write;

pub fn 回次(数: usize) -> String {
    format!("第{}回", crate::book::汉数(&数.to_string()))
}

pub fn 全书(书: &[页]) -> String {
    let mut 文 = String::from("# 石头记.rs\n\n《红楼梦》一百二十回 · 一块补天余石的自述\n\n");
    for 页 in 书 {
        match 页.序 {
            1 => 文.push_str("**前八十回**\n\n"),
            81 => 文.push_str("---\n\n**后四十回**\n\n"),
            _ => {}
        }
        if (页.序 - 1) % 10 == 0 {
            writeln!(文, "## 卷 {:02}　{}\n", (页.序 - 1) / 10 + 1, 页.卷).unwrap();
        }
        writeln!(
            文,
            "### {}　{}\n\n*{}*\n\n{}\n\n{}\n\n{}\n",
            回次(页.序),
            页.题,
            页.地,
            页.起,
            页.承,
            页.合
        )
        .unwrap();
    }
    文.push_str("—— 全书完 ——\n\n本书为文学缩写，回次参照维基文库[《红楼梦》一百二十回汇校本](https://zh.wikisource.org/wiki/紅樓夢)。回目新拟，场景与对白有改写和虚构，部分诗文、铭文沿用原著。\n");
    文
}

fn 转义(文: &str) -> String {
    文.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// 正文采用原生 HTML。没有脚本时也能顺读和全文检索。
pub fn 网页(书: &[页]) -> String {
    let mut 文 = String::new();
    for 页 in 书 {
        let (上, 下) = 页.题.split_once('　').unwrap();
        writeln!(文, r#"<article id="ch-{}" data-volume="{}" data-people="{}">
<header><span class="number">{}</span><h2><span>{}</span><span>{}</span></h2><div class="place">{}</div></header>
<div class="story"><p>{}</p><p>{}</p><p>{}</p></div>
<details><summary>读这一回的 Rust 源码与眉批</summary><p class="note"><b>眉批</b>{}</p><pre><code>{}</code></pre></details>
<div class="tracks"><h3>石上新刻</h3>"#,
            页.序, 转义(页.卷), 转义(页.人), 回次(页.序), 转义(上), 转义(下), 转义(页.地),
            转义(页.起), 转义(&页.承), 转义(页.合), 转义(页.批), 转义(&页.源)).unwrap();
        for (名, 事) in &页.刻 {
            writeln!(
                文,
                r#"<div><button type="button" class="thread">{}</button><span>{}</span></div>"#,
                转义(名),
                转义(事)
            )
            .unwrap();
        }
        文.push_str("</div>\n</article>\n");
    }
    include_str!("reader.html")
        .replacen("/*STYLE*/", include_str!("reader.css"), 1)
        .replacen("/*SCRIPT*/", include_str!("reader.js"), 1)
        .replacen("<!--BOOK-->", &文, 1)
}
