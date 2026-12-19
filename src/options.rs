//! Command line options for `desider-hello-world`.

/// What to show in the action row of the window / popup.
#[derive(Clone, Debug)]
pub enum ButtonMode {
    /// The default pair of buttons.
    Default,
    /// A single custom button with this label.
    One(String),
    /// No buttons at all.
    None,
}

#[derive(Clone, Debug)]
pub struct Options {
    /// 1 = reserved, 2 = window card (default), 3 = popup card.
    pub kind: u32,
    pub title: String,
    pub text: String,
    pub buttons: ButtonMode,
    pub maximize: bool,
    pub minimize: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            kind: 2,
            title: "Hello World".into(),
            text: "Hello, World!".into(),
            buttons: ButtonMode::Default,
            maximize: true,
            minimize: true,
        }
    }
}

pub fn parse() -> Options {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut options = Options::default();
    let mut i = 0;

    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--help" || arg == "-h" {
            print_help();
            std::process::exit(0);
        } else if arg == "--disable-maximize" {
            options.maximize = false;
        } else if arg == "--disable-minimize" {
            options.minimize = false;
        } else if let Some(value) = arg.strip_prefix("--type=") {
            options.kind = parse_kind(value);
        } else if arg == "--type" {
            let value = take_value(&args, &mut i, "--type");
            options.kind = parse_kind(&value);
        } else if let Some(value) = arg.strip_prefix("--title=") {
            options.title = value.to_string();
        } else if arg == "--title" {
            options.title = take_value(&args, &mut i, "--title");
        } else if let Some(value) = arg.strip_prefix("--text=") {
            options.text = value.to_string();
        } else if arg == "--text" {
            options.text = take_value(&args, &mut i, "--text");
        } else if let Some(value) = arg.strip_prefix("--button=") {
            options.buttons = parse_button(value);
        } else if arg == "--button" {
            let value = take_value(&args, &mut i, "--button");
            options.buttons = parse_button(&value);
        } else {
            eprintln!("desider-hello-world: 未知参数 {arg}（见 --help）");
            std::process::exit(2);
        }
        i += 1;
    }

    options
}

fn take_value(args: &[String], i: &mut usize, name: &str) -> String {
    *i += 1;
    match args.get(*i) {
        Some(value) => value.clone(),
        None => {
            eprintln!("desider-hello-world: {name} 需要一个值");
            std::process::exit(2);
        }
    }
}

fn parse_kind(value: &str) -> u32 {
    match value {
        "1" => 1,
        "2" => 2,
        "3" => 3,
        other => {
            eprintln!("desider-hello-world: 未知 --type={other}（可用: 1, 2, 3）");
            std::process::exit(2);
        }
    }
}

fn parse_button(value: &str) -> ButtonMode {
    if value == "no" {
        ButtonMode::None
    } else {
        ButtonMode::One(value.to_string())
    }
}

pub fn print_help() {
    println!(
        "desider-hello-world — libdesider 窗口/弹窗演示\n\n\
         用法:\n  desider-hello-world [--type=1|2|3] [选项]\n\n\
         选项:\n  \
         --type=1|2|3        1 预留；2 窗口卡片（默认）；3 弹窗卡片\n  \
         --title=\"标题\"      窗口标题（type 2 的 topbar）\n  \
         --text=\"文字\"       窗口主文字\n  \
         --button=\"文字\"     用一个自定义按钮替代默认的两个按钮\n  \
         --button=no         不显示按钮\n  \
         --disable-maximize  隐藏并禁用最大化\n  \
         --disable-minimize  隐藏并禁用最小化\n  \
         --help, -h          显示此帮助"
    );
}
