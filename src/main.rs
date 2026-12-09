// 外部ライブラリ
use evalexpr::eval;
use num_bigint::BigInt;
use num_traits::Zero;

// 標準ライブラリ
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
struct App {
    path: PathBuf,
}

#[derive(Serialize, Deserialize, Debug)]
struct TerminalState {
    history: Vec<String>,
    variables: std::collections::HashMap<String, String>,
}

impl App {
    fn input(value: &str) -> String {
        let mut input = String::new();

        print!("{}", value);
        io::stdout().flush().unwrap(); // ← これを追加

        io::stdin().read_line(&mut input).expect("入力エラー");

        input.trim().to_string()
    }
    fn terminal_input(&mut self) {
        loop {
            let input: String =
                App::input(format!("Drip-terminal {}> ", self.path.display()).as_str());
            let split_input = Self::split_command(&input);
            // ここでinputの処理の条件分岐を書く
            match split_input.first().map(|s| s.as_str()) {
                Some("&cd") => {
                    if let Some(path) = split_input.get(1) {
                        self.redirect_directory(path);
                    } else {
                        println!("パスが指定されていません");
                    }
                }
                Some("&ls") => {
                    self.ls(&self.path).unwrap_or_else(|err| {
                        println!("lsコマンドの実行中にエラーが発生しました: {}", err);
                    });
                }
                Some("&next") | Some("&exit") | Some("&quit") | Some("&q") => {
                    // 終了コマンド
                    println!("bye");
                    break;
                }
                Some("&excute") => {
                    if let Some(path) = split_input.iter().nth(1) {
                        self.excuting_exe(
                            std::path::Path::new(path),
                            Some(split_input.clone().into_iter().collect()),
                        );
                    } else {
                        println!("パスが指定されていません");
                    }
                }
                Some("&Hello") => {
                    println!("Hello, World!");
                }
                Some("&help") => {
                    println!("Available commands:");
                    println!("&cd <path> - Change directory");
                    println!("&ls - List files and directories");
                    println!("&excute <path> - Execute a program");
                    println!("&next, &exit, &quit - Exit the terminal");
                    println!("&help - Show this help message");
                    println!("&math <expression> - Evaluate a mathematical expression");
                    println!("&clear - Clear the terminal screen");
                    println!("&licence - Show the licence information");
                    println!("&version - Show the version information");
                    println!("&exp - Calculate exponentiation");
                }
                Some("&math") => {
                    if split_input.len() > 1 {
                        let rest = split_input[1..].join(" ");
                        let value = rest.trim();

                        if let Some(after_n) = value.strip_prefix('n') {
                            // n"1 + 5" のようなパターン
                            let inner = after_n.trim();
                            let inner = if (inner.starts_with('"') && inner.ends_with('"'))
                                || (inner.starts_with('\'') && inner.ends_with('\''))
                            {
                                &inner[1..inner.len() - 1]
                            } else {
                                inner
                            };

                            let result = eval(inner).unwrap_or_else(|_| evalexpr::Value::from(0.0));
                            println!("{}", result);
                        } else if (value.starts_with('"') && value.ends_with('"'))
                            || (value.starts_with('\'') && value.ends_with('\''))
                        {
                            let trimmed_value = &value[1..value.len() - 1];
                            println!("{}", trimmed_value);
                        } else {
                            println!("{}", value);
                        }
                    } else {
                        println!("値が指定されていません");
                    }
                }
                Some("&clear") => {
                    // Windowsの場合
                    if cfg!(target_os = "windows") {
                        Command::new("cmd")
                            .args(&["/C", "cls"])
                            .status()
                            .expect("Failed to clear screen");
                    } else {
                        // Unix系の場合
                        Command::new("clear")
                            .status()
                            .expect("Failed to clear screen");
                    }
                }
                Some("&licence") => {
                    println!("Drip-terminal is licensed under the MIT License.");
                }
                Some("&version") => {
                    println!("Drip-terminal version 1.0.0");
                }
                Some("&exp") => {
                    let base = Self::input("底の値を入力してください: ")
                        .parse::<BigInt>()
                        .expect("整数を入力してください");

                    if base.is_zero() {
                        break;
                    }

                    let exponent = Self::input("指数の値を入力してください: ")
                        .parse::<u32>()
                        .expect("符号なし整数を入力してください");

                    if exponent == 0 {
                        break;
                    }

                    let result = Self::expect(base, exponent);
                    println!("{}", result);
                }
                _ => {
                    self.search_command(&input);
                }
            }
        }
    }
    fn redirect_directory(&mut self, path: &str) {
        let candidate = if path.starts_with("C:") || path.starts_with('/') {
            PathBuf::from(path)
        } else {
            self.path.join(path)
        };

        match candidate.canonicalize() {
            Ok(resolved) => {
                self.path = resolved
                    .strip_prefix(r"\\?\")
                    .unwrap_or(&resolved)
                    .to_path_buf()
            }
            Err(_) => println!("そのパスは存在しません: {}", candidate.display()),
        }
    }
    fn split_command(input: &str) -> Vec<String> {
        input.split_whitespace().map(|s| s.to_string()).collect()
    }
    fn ls(&self, path: &std::path::Path) -> io::Result<()> {
        let mut files = Vec::new();
        let mut directories = Vec::new();

        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let file_type = entry.file_type()?;

            if file_type.is_file() {
                files.push(entry);
            } else if file_type.is_dir() {
                directories.push(entry);
            }
        }

        println!("{:<20} {:<12} {}", "Name", "Type", "Path");
        println!("{}", "-".repeat(60));

        // ファイルを表示
        for entry in files {
            println!(
                "{:<20} {:<12} {}",
                entry.file_name().to_string_lossy(),
                "File",
                entry.path().display()
            );
        }

        // ディレクトリを表示
        for entry in directories {
            println!(
                "{:<20} {:<12} {}",
                entry.file_name().to_string_lossy(),
                "Directory",
                entry.path().display()
            );
        }

        Ok(())
    }
    fn excuting_exe(&self, path: &std::path::Path, arguments: Option<Vec<String>>) {
        Command::new(path)
            .args(arguments.unwrap_or_default())
            .status()
            .expect("起動できませんでした");
    }
    fn search_command(&self, input: &str) {
        let mut parts = input.split_whitespace(); // 空白で分割(連続空白も自動でまとめて無視)
        let cmd_name = parts.next().unwrap_or(""); // 最初の要素だけ取り出す(消費される)
        let rest: Vec<&str> = parts.collect();
        let path = std::env::var("PATH")
            .unwrap_or_default()
            .split(';')
            .find_map(|dir| {
                let candidate = std::path::Path::new(dir)
                    .join(cmd_name)
                    .with_extension("exe");
                candidate.exists().then_some(candidate)
            });

        match path {
            Some(p) => {
                println!("{}", &p.display());
                self.excuting_exe(&p, Some(rest.into_iter().map(|s| s.to_string()).collect()))
            }
            None => println!("{} is not found", &input),
        }
    }
    fn expect(base: BigInt, exponent: u32) -> BigInt {
        base.pow(exponent)
    }
}

struct NewFs;

impl NewFs {
    fn save_state(state: &TerminalState) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(state).unwrap();
        fs::write("state.json", json)
    }
    fn load_state() -> TerminalState {
        match fs::read_to_string("state.json") {
            Ok(content) => serde_json::from_str(&content).unwrap_or_else(|_| TerminalState {
                history: Vec::new(),
                variables: std::collections::HashMap::new(),
            }),
            Err(_) => TerminalState {
                history: Vec::new(),
                variables: std::collections::HashMap::new(),
            },
        }
    }
}

struct StartSystems;

impl StartSystems {
    fn start() {
        let mut state = NewFs::load_state();
        if !state.variables.contains_key("legacy_start") {
            state
                .variables
                .insert("legacy_start".to_string(), "true".to_string());
            let _ = NewFs::save_state(&state);
            println!("Welcome to Drip-terminal! Type &help for a list of commands.");
        }
    }
}

fn main() {
    StartSystems::start();
    println!("Drip terminal in");
    let mut app = App { path: ".".into() };
    app.terminal_input();
}
