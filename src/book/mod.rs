use std::collections::BTreeMap;

mod v01;
mod v02;
mod v03;
mod v04;
mod v05;
mod v06;
mod v07;
mod v08;
mod v09;
mod v10;
mod v11;
mod v12;

const 十二卷: [卷; 12] = [
    v01::本卷,
    v02::本卷,
    v03::本卷,
    v04::本卷,
    v05::本卷,
    v06::本卷,
    v07::本卷,
    v08::本卷,
    v09::本卷,
    v10::本卷,
    v11::本卷,
    v12::本卷,
];

struct 卷 {
    名: &'static str,
    源: &'static str,
    章: [回; 10],
}

struct 回 {
    题: &'static str,
    地: &'static str,
    人: &'static str,
    起: &'static str,
    批: &'static str,
    演: fn(&mut 尘世) -> String,
    合: &'static str,
}

// 石头没有实现 Copy 或 Clone。这一百二十回里，只有一块真玉。
struct 顽石 {
    序: u32,
}

#[derive(Default)]
struct 尘世 {
    项上: Option<顽石>,
    尘外: Option<顽石>,
    青埂峰: Option<顽石>,
    旧帕: Option<[String; 2]>,
    雀金裘: Option<String>,
    诗稿: Vec<&'static str>,
    恩银: Option<u32>,
    托孤: Option<&'static str>,
    簿: BTreeMap<&'static str, &'static str>,
    新刻: Vec<(&'static str, &'static str)>,
}

impl 尘世 {
    fn 记(&mut self, 物: &'static str, 去处: &'static str) {
        if self.簿.insert(物, 去处) != Some(去处) {
            self.新刻.push((物, 去处));
        }
    }

    fn 查(&self, 物: &str) -> &'static str {
        self.簿.get(物).copied().expect("石上尚无此事")
    }
}

/// 一回的正文、执行过的 Rust 代码和本回新刻在石上的事。
pub struct 页 {
    pub 序: usize,
    pub 卷: &'static str,
    pub 题: &'static str,
    pub 地: &'static str,
    pub 人: &'static str,
    pub 起: &'static str,
    pub 承: String,
    pub 合: &'static str,
    pub 批: &'static str,
    pub 源: String,
    pub 刻: Vec<(&'static str, &'static str)>,
}

impl 页 {
    pub fn 命中(&self, 词: &str) -> bool {
        [
            self.题, self.地, self.人, self.起, &self.承, self.合, self.批, &self.源, self.卷,
        ]
        .iter()
        .any(|文| 文.contains(词))
            || self
                .刻
                .iter()
                .any(|(物, 事)| 物.contains(词) || 事.contains(词))
    }
}

// 从同一份 .rs 抽出闭包体。读者看到的每行代码都由 rustc 编译过。
// 以字段名和闭包的缩进为界，允许嵌套代码块和 Windows 换行。
fn 取源(源: &str) -> Vec<String> {
    let mut 列 = vec![];
    let mut 行 = 源.lines();
    while let Some(首) = 行.next() {
        if !首.trim_start().starts_with("演: |") {
            continue;
        }
        let 缩进 = 首.len() - 首.trim_start().len();
        let mut 段 = vec![];
        for 句 in 行.by_ref() {
            if 句.trim() == "}," && 句.len() == 缩进 + 2 {
                break;
            }
            段.push(句.get(缩进 + 4..).unwrap_or_default());
        }
        列.push(段.join("\n"));
    }
    列
}

/// 每次阅读都重建完整的一生。即使直接翻到末回，旧物也有来历。
pub fn 入梦() -> Vec<页> {
    let mut 梦 = 尘世::default();
    let mut 书 = Vec::with_capacity(120);
    for 卷 in 十二卷 {
        let 段 = 取源(卷.源);
        assert_eq!(段.len(), 卷.章.len(), "{}的源码与回目数不符", 卷.名);
        for (回, 源) in 卷.章.into_iter().zip(段) {
            let 承 = 中文正文(&(回.演)(&mut 梦));
            let 刻 = std::mem::take(&mut 梦.新刻);
            书.push(页 {
                序: 书.len() + 1,
                卷: 卷.名,
                题: 回.题,
                地: 回.地,
                人: 回.人,
                起: 回.起,
                承,
                合: 回.合,
                批: 回.批,
                源,
                刻,
            });
        }
    }
    书
}

// 代码用十进制运算，正文按说书人的习惯念。这里只转换本书所用的非负整数。
fn 中文正文(原: &str) -> String {
    let mut 文 = String::with_capacity(原.len());
    let mut 数 = String::new();
    for 字 in 原.chars() {
        if 字.is_ascii_digit() {
            数.push(字);
            continue;
        }
        if !数.is_empty() {
            if 数 == "2" && "方个人枚只张条处件扇枝本首行位颗声".contains(字) {
                文.push('两');
            } else {
                文.push_str(&汉数(&数));
            }
            数.clear();
        }
        文.push(字);
    }
    文.push_str(&汉数(&数));
    文
}

pub(super) fn 汉数(数: &str) -> String {
    const 位: [&str; 5] = ["", "十", "百", "千", "万"];
    const 字: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];
    if 数.len() > 位.len() || 数.is_empty() {
        return 数.to_owned();
    }
    let mut 文 = String::new();
    let mut 补零 = false;
    for (序, 码) in 数.bytes().enumerate() {
        let 阶 = 数.len() - 1 - 序;
        if 码 == b'0' {
            补零 = !文.is_empty();
            continue;
        }
        if 补零 {
            文.push('零');
            补零 = false;
        }
        if !(码 == b'1' && 阶 == 1 && 文.is_empty()) {
            文.push(字[(码 - b'0') as usize]);
        }
        文.push_str(位[阶]);
    }
    if 文.is_empty() {
        "零".to_owned()
    } else {
        文
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 真玉只有一块且确实离开又归来() {
        let mut 梦 = 尘世::default();
        for (下标, 回) in 十二卷.into_iter().flat_map(|卷| 卷.章).enumerate() {
            (回.演)(&mut 梦);
            let 序 = 下标 + 1;
            let 去向 = [&梦.项上, &梦.尘外, &梦.青埂峰].map(|处| 处.as_ref().map(|玉| 玉.序));
            let 唯一 = Some(36_501);
            let 应在 = match 序 {
                94..=114 => [None, 唯一, None],
                120 => [None, None, 唯一],
                _ => [唯一, None, None],
            };
            assert_eq!(去向, 应在, "第{序}回");
        }
    }

    #[test]
    fn 旧帕诗稿和托付有始有终() {
        let mut 梦 = 尘世::default();
        for (序, 回) in (1..=120).zip(十二卷.into_iter().flat_map(|卷| 卷.章)) {
            (回.演)(&mut 梦);
            assert_eq!(梦.旧帕.is_some(), (34..97).contains(&序));
            if 序 >= 52 {
                assert_eq!(梦.雀金裘.as_deref(), Some("青金碧青金碧青金碧"));
            }
            assert_eq!(!梦.诗稿.is_empty(), (27..97).contains(&序));
            if 序 == 96 {
                assert_eq!(梦.诗稿.first(), Some(&"葬花吟"));
                assert_eq!(梦.诗稿.last(), Some(&"唐多令"));
            }
            assert_eq!(梦.恩银, (6..119).contains(&序).then_some(20));
            assert_eq!(梦.托孤, (113..119).contains(&序).then_some("巧姐"));
        }
    }

    #[test]
    fn 汉字数量与序数() {
        assert_eq!(
            中文正文("0 10 11 101 120 10010 36501"),
            "零 十 十一 一百零一 一百二十 一万零一十 三万六千五百零一"
        );
        assert_eq!(中文正文("第2回，2方旧帕，20两"), "第二回，两方旧帕，二十两");
    }

    #[test]
    fn 可从不同换行符的源码取出嵌套块() {
        let 例 = "  演: |梦| {\n      if 条件 {\n          处理();\n      }\n  },\n";
        let 预期 = vec!["if 条件 {\n    处理();\n}"];
        assert_eq!(取源(例), 预期);
        assert_eq!(取源(&例.replace('\n', "\r\n")), 预期);
    }
}
