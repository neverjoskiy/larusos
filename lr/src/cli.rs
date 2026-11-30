//! Разбор аргументов командной строки в pacman-подобном стиле.
//!
//! Поддерживает форму `lr <флаг> [аргументы]`, где флаг — как в pacman:
//!   -S <pkg...>   установить
//!   -G user/repo  GitHub Releases
//!   -U file.lr    пакет .lr
//!   -R <pkg...>   удалить
//!   -Ss <query>   поиск
//!   -Qi <pkg>     информация
//!
//! Флаги могут быть слитными (-Ss) или раздельными (-S -s).

use anyhow::{bail, Result};

#[derive(Debug)]
pub enum Command {
    Sync { packages: Vec<String> },
    Get { repo: String },
    Upgrade { package: String },
    Remove { packages: Vec<String> },
    Search { query: String },
    Info { package: String },
}

#[derive(Debug)]
pub struct Cli {
    pub command: Command,
}

/// Разобрать `env::args().skip(1)`.
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Cli> {
    let args: Vec<String> = args.into_iter().collect();
    let mut i = 0;

    let flag = match args.get(i) {
        Some(f) => f.clone(),
        None => bail!("не указан флаг (см. lr --help)"),
    };
    i += 1;

    // Разбираем флаг: -S, -Ss, -G, -U, -R, -Qi, --help.
    let (cmd_char, sub_char) = split_flag(&flag);

    match cmd_char {
        'S' => match sub_char {
            Some('s') => {
                let q = next_required(&args, &mut i, "-Ss")?;
                Ok(Cli { command: Command::Search { query: q } })
            }
            None => {
                let pkgs = collect_rest(&args, i);
                Ok(Cli { command: Command::Sync { packages: pkgs } })
            }
            _ => bail!("неизвестный флаг: {flag}"),
        },
        'G' => {
            let repo = next_required(&args, &mut i, "-G")?;
            Ok(Cli { command: Command::Get { repo } })
        }
        'U' => {
            let pkg = next_required(&args, &mut i, "-U")?;
            Ok(Cli { command: Command::Upgrade { package: pkg } })
        }
        'R' => {
            let pkgs = collect_rest(&args, i);
            Ok(Cli { command: Command::Remove { packages: pkgs } })
        }
        'Q' => match sub_char {
            Some('i') => {
                let p = next_required(&args, &mut i, "-Qi")?;
                Ok(Cli { command: Command::Info { package: p } })
            }
            _ => bail!("неизвестный флаг: {flag}"),
        },
        'h' => {
            print_help();
            std::process::exit(0);
        }
        _ => bail!("неизвестный флаг: {flag}"),
    }
}

/// Разбить флаг на (главный, подфлаг). `-Ss` → ('S', Some('s')).
fn split_flag(flag: &str) -> (char, Option<char>) {
    let mut chars = flag.chars().filter(|c| *c != '-');
    let main = chars.next().unwrap_or(' ');
    let sub = chars.next();
    (main, sub)
}

fn next_required(args: &[String], i: &mut usize, flag: &str) -> Result<String> {
    if *i >= args.len() {
        bail!("{flag}: не указан аргумент");
    }
    let v = args[*i].clone();
    *i += 1;
    Ok(v)
}

fn collect_rest(args: &[String], from: usize) -> Vec<String> {
    args[from..].to_vec()
}

fn print_help() {
    println!(
        "lr — быстрый пакетный менеджер LarusOS (поверх pkg)\n\
         \n\
         Использование:\n\
         \x20 lr -S <pkg...>      установить пакет(ы) с параллельной загрузкой\n\
         \x20 lr -G user/repo     установить из GitHub Releases (FreeBSD amd64)\n\
         \x20 lr -U file.lr       установить пакет формата .lr\n\
         \x20 lr -R <pkg...>      удалить пакет(ы)\n\
         \x20 lr -Ss <query>      поиск\n\
         \x20 lr -Qi <pkg>        информация о пакете\n\
         \x20 lr --help           эта справка"
    );
}