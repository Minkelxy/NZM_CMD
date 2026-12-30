use clap::{Parser, ValueEnum};

#[derive(ValueEnum, Clone, Debug, Default, PartialEq)]
pub enum RunMode {
    #[default]
    Loop,
    Once,
    Daily,
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[arg(short, long, default_value = "COM3")]
    pub port: String,

    #[arg(short, long, default_value = "loop")]
    pub mode: RunMode,

    /// 非交互目标名称（兼容旧版 -t/--target，例如：空间站英雄）
    #[arg(short = 't', long = "target")]
    pub target: Option<String>,

    #[arg(long)]
    pub test: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_short_flag_parses_map_name() {
        let args = Args::try_parse_from(["nzm_cmd", "-p", "SOFT", "-t", "空间站英雄"])
            .expect("-t should be accepted as --target");
        assert_eq!(args.port, "SOFT");
        assert_eq!(args.target.as_deref(), Some("空间站英雄"));
        assert!(args.test.is_none());
    }

    #[test]
    fn target_long_flag_parses_map_name() {
        let args = Args::try_parse_from(["nzm_cmd", "--target", "空间站普通"]).unwrap();
        assert_eq!(args.target.as_deref(), Some("空间站普通"));
    }

    #[test]
    fn without_target_stays_interactive() {
        let args = Args::try_parse_from(["nzm_cmd", "-p", "SOFT"]).unwrap();
        assert!(args.target.is_none());
    }

    #[test]
    fn test_long_flag_still_works() {
        let args = Args::try_parse_from(["nzm_cmd", "--test", "ocr"]).unwrap();
        assert_eq!(args.test.as_deref(), Some("ocr"));
        assert!(args.target.is_none());
    }
}
