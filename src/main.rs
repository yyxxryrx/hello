use clap::{Arg, Command, value_parser};

#[derive(Debug, Clone, Copy)]
enum Lang {
    C,
    Cpp,
    Rust,
    Zig,
}

impl Default for Lang {
    fn default() -> Self {
        Lang::C
    }
}

impl clap::ValueEnum for Lang {
    fn value_variants<'a>() -> &'a [Self] {
        &[Lang::C, Lang::Cpp, Lang::Rust, Lang::Zig]
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        match self {
            Lang::C => Some(clap::builder::PossibleValue::new("c")),
            Lang::Cpp => Some(clap::builder::PossibleValue::new("cpp")),
            Lang::Rust => Some(clap::builder::PossibleValue::new("rust")),
            Lang::Zig => Some(clap::builder::PossibleValue::new("zig")),
        }
    }
}

unsafe extern "C" {
    fn hello_c();
    fn hello_cpp();
    fn hello_zig();
}

fn main() {
    let app = Command::new("hello").arg(Arg::new("lang").value_parser(value_parser!(Lang)));
    match app
        .get_matches()
        .get_one::<Lang>("lang")
        .copied()
        .unwrap_or_default()
    {
        Lang::C => unsafe { hello_c() },
        Lang::Cpp => unsafe { hello_cpp() },
        Lang::Rust => println!("Hello, Rust!"),
        Lang::Zig => unsafe { hello_zig() },
    };
}
