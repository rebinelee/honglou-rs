#![forbid(unsafe_code)]

use honglou::{入梦, 全书, 回次, 网页, 页};
use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

const 帮助: &str = "石头记.rs　·　红楼梦一百二十回

  honglou                  终端逐回翻阅，重定向时输出第一回
  honglou 27               读第二十七回
  honglou 96..98           连读第九十六至九十八回（含首尾）
  honglou read [回数]      逐回翻页
  honglou toc              列出十二卷回目
  honglou find 湘云        查找人物、字句、源码或眉批
  honglou trace 通灵玉     追溯石上的记录，省略名字列出所有线索
  honglou code 34          对照源码与正文
  honglou all              通读全书
  honglou export [目录]    生成离线阅读页和 Markdown 书稿";

fn 下标(输入: &str) -> io::Result<usize> {
    输入
        .parse::<usize>()
        .ok()
        .filter(|号| (1..=120).contains(号))
        .map(|号| 号 - 1)
        .ok_or_else(|| 无效("回数须在 1 到 120 之间。"))
}

fn 无效(原因: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, 原因)
}

fn 显示(出: &mut impl Write, 回: &页, 源码: bool) -> io::Result<()> {
    writeln!(
        出,
        "\n{}　{}\n{}　·　{}\n",
        回次(回.序),
        回.题,
        回.卷,
        回.地
    )?;
    writeln!(出, "{}\n\n{}\n\n{}\n", 回.起, 回.承, 回.合)?;
    if 源码 {
        写批(出, 回)?;
        for (物, 事) in &回.刻 {
            writeln!(出, "〔{物}〕{事}")?;
        }
    }
    Ok(())
}

fn 写批(出: &mut impl Write, 回: &页) -> io::Result<()> {
    writeln!(
        出,
        "── 本回第二段的 Rust 源码 ──\n\n{}\n\n〔眉批〕{}\n",
        回.源, 回.批
    )
}

fn 翻阅(出: &mut impl Write, 书: &[页], mut 号: usize) -> io::Result<()> {
    let mut 行 = io::stdin().lock().lines();
    显示(出, &书[号], false)?;
    loop {
        write!(
            出,
            "〔回车下一回 · p 上一回 · 数字跳转 · c 源码 · q 掩卷〕 "
        )?;
        出.flush()?;
        let Some(输入) = 行.next().transpose()? else {
            break;
        };
        match 输入.trim() {
            "q" | "Q" => break,
            "p" | "P" => 号 = 号.saturating_sub(1),
            "" | "n" | "N" if 号 + 1 == 书.len() => {
                writeln!(出, "石归青埂，书到此终。")?;
                break;
            }
            "" | "n" | "N" => 号 += 1,
            "c" | "C" => {
                写批(出, &书[号])?;
                continue;
            }
            数 => match 下标(数) {
                Ok(新) => 号 = 新,
                Err(错) => {
                    writeln!(出, "{错}")?;
                    continue;
                }
            },
        }
        显示(出, &书[号], false)?;
    }
    Ok(())
}

fn 导出(出: &mut impl Write, 书: &[页], 目录: &str) -> io::Result<()> {
    let 目录 = std::path::Path::new(目录);
    std::fs::create_dir_all(目录)?;
    for (名, 文) in [("红楼梦.html", 网页(书)), ("红楼梦.md", 全书(书))] {
        let 路 = 目录.join(名);
        std::fs::write(&路, 文)?;
        writeln!(出, "已写入 {}", 路.display())?;
    }
    Ok(())
}

fn 运行(出: &mut impl Write, 参数: &[&str]) -> io::Result<()> {
    let 书 = 入梦();
    match 参数 {
        ["--help" | "-h" | "help"] => writeln!(出, "{帮助}"),
        [] if io::stdin().is_terminal() && io::stdout().is_terminal() => 翻阅(出, &书, 0),
        [] => {
            显示(出, &书[0], false)?;
            writeln!(
                出,
                "〔运行 honglou read 继续翻阅，honglou --help 查看用法〕"
            )
        }
        ["read"] => 翻阅(出, &书, 0),
        ["read", 数] => 翻阅(出, &书, 下标(数)?),
        ["export"] => 导出(出, &书, "book"),
        ["export", 目录] => 导出(出, &书, 目录),
        ["all"] => write!(出, "{}", 全书(&书)),
        ["code", 数] => 显示(出, &书[下标(数)?], true),
        ["toc"] => {
            for 卷 in 书.chunks(10) {
                writeln!(出, "\n◆ {}\n", 卷[0].卷)?;
                for 回 in 卷 {
                    writeln!(出, "{:>3}　{}", 回.序, 回.题)?;
                }
            }
            Ok(())
        }
        ["find", 词] if !词.trim().is_empty() => {
            let mut 数 = 0;
            for 回 in 书.iter().filter(|回| 回.命中(词)) {
                writeln!(出, "{:>3}　{}　｜{}", 回.序, 回.题, 回.地)?;
                数 += 1;
            }
            writeln!(出, "共 {数} 回")
        }
        ["trace"] => {
            let 名录 = 书
                .iter()
                .flat_map(|回| 回.刻.iter().map(|&(物, _)| 物))
                .collect::<std::collections::BTreeSet<_>>();
            writeln!(出, "{}", 名录.into_iter().collect::<Vec<_>>().join("、"))
        }
        ["trace", 名] => {
            let mut 有 = false;
            for 回 in &书 {
                for &(物, 事) in &回.刻 {
                    if 物 == *名 {
                        writeln!(出, "{:>3}　{物}　{事}", 回.序)?;
                        有 = true;
                    }
                }
            }
            if !有 {
                writeln!(出, "石上无此名。运行 honglou trace 查看线索。")?;
            }
            Ok(())
        }
        [范围] if 范围.contains("..") => {
            let (起, 止) = 范围.split_once("..").unwrap();
            let (起, 止) = (下标(起)?, 下标(止)?);
            if 起 > 止 {
                return Err(无效("起始回数不能大于结束回数。"));
            }
            for 回 in &书[起..=止] {
                显示(出, 回, false)?;
            }
            Ok(())
        }
        [数] if 数.starts_with(|字: char| 字.is_ascii_digit()) => {
            显示(出, &书[下标(数)?], false)
        }
        _ => Err(无效(帮助)),
    }
}

fn main() -> ExitCode {
    let 参数 = std::env::args().skip(1).collect::<Vec<_>>();
    let 参数 = 参数.iter().map(String::as_str).collect::<Vec<_>>();
    let mut 出 = io::BufWriter::new(io::stdout().lock());
    match 运行(&mut 出, &参数).and_then(|()| 出.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(错) if 错.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(错) => {
            eprintln!("{错}");
            ExitCode::FAILURE
        }
    }
}
