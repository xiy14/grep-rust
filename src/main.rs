use std::env;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use colored::Colorize;

#[allow(dead_code)]
struct Config {
    pattern: String,
    files: Vec<String>,
    case_insensitive: bool,
    number: bool,
    invert: bool,
    recursive: bool,
    filename: bool,
    color: bool,
    help: bool,
}

fn main() {
    // get a main config deal with everything
    let config = parse_args();

    // if -h or --help just print help 
    if config.help == true{
        println!(
"Usage: grep [OPTIONS] <pattern> <files...>

Options:
-i                Case-insensitive search
-n                Print line numbers
-v                Invert match (exclude lines that match the pattern)
-r                Recursive directory search
-f                Print filenames
-c                Enable colored output
-h, --help        Show help information");
        return;
    }

    // for -r
    let all_files = find_files(&config);

    for filename in all_files {
        // to avoid panick with error Os code 5 PermissionDenied
        // possibly due to Windows system
        if Path::new(&filename).is_dir() {
            continue;
        }

        let content = fs::read_to_string(&filename).expect("error");

        for (i, line) in content.lines().enumerate() {
            // for -i
            let mut matched_line = if config.case_insensitive {
                let lowercase_line = line.to_lowercase();
                let lowercase_pattern  = config.pattern.to_lowercase();
                lowercase_line.contains(&lowercase_pattern)
            } else {
                line.contains(&config.pattern)
            };

            // for -v
            if config.invert == true {
                matched_line = !matched_line;
            }

            if matched_line {
                // for -c
                let mut colored = line.to_string();
                if config.color == true && config.invert == false {
                    colored = highlight(&config, line);
                }

                //for -n and -f
                if config.filename && config.number {
                    println!("{}: {}: {}", filename, i + 1, colored);
                } else if config.filename {
                    println!("{}: {}", filename, colored);
                } else if config.number {
                    println!("{}: {}", i + 1, colored);
                } else {
                    println!("{}", colored);
                }
            }
        }
    }
}

//handle input
fn parse_args() -> Config {
    let mut args = env::args();
    args.next();

    let mut pattern: Option<String> = None;
    let mut files: Vec<String> = Vec::new();
    let mut case_insensitive = false;
    let mut number = false;
    let mut invert = false;
    let mut recursive = false;
    let mut filename = false;
    let mut color = false;
    let mut help = false;

     for arg in args {
        if arg == "--help" {
            help = true;
        } else if let Some(stripped) = arg.strip_prefix('-') {
            for ch in stripped.chars() {
                match ch {
                    'i' => case_insensitive = true,
                    'n' => number = true,
                    'v' => invert = true,
                    'r' => recursive = true,
                    'f' => filename = true,
                    'c' => color = true,
                    'h' => help = true,
                    _ => todo!()
                }
            }
        } else {
            if pattern.is_none() {
                pattern = Some(arg);
            } else {
                files.push(arg);
            }
        }
    }

    // if just help then patter is empty
    if help {
        return Config {
            pattern: String::new(),
            files,
            case_insensitive,
            number,
            invert,
            recursive,
            filename,
            color,
            help,
        };
    }

    Config {
        pattern: pattern.expect("error"),
        files: files,
        case_insensitive,
        number,
        invert,
        recursive,
        filename,
        color,
        help,
    }
}

// handle -r
fn find_files(cfg: &Config) -> Vec<String> {
    // if not -r then just return file
    if !cfg.recursive {
        return cfg.files.clone();
    }

    let mut all_files = Vec::new();
    for file in &cfg.files {
        let p = Path::new(file);
        if p.is_dir() {
            for dir in WalkDir::new(p).into_iter() {
                let d = dir.expect("dir error");
                all_files.push(d.path().to_string_lossy().into_owned());
            }
        } else {
            all_files.push(file.clone());
        }
    }
    return all_files;
}

// handle -c
fn highlight(cfg: &Config, line: &str) -> String {
    // if case sensitive
    if cfg.case_insensitive == false {
        let mut result = String::new();
        let mut first = true;
        for part in line.split(&cfg.pattern) {
            if first == false {
                result.push_str(&cfg.pattern.red().to_string());
            }
            result.push_str(part);
            first = false;
        }
        return result;
    }

    // else
    let lowercase_pattern = cfg.pattern.to_lowercase();
    let lowercase_line = line.to_lowercase();

    let mut result = String::new();
    let mut last = 0usize;
    let mut search_start = 0usize;

    while let Some(rel) = lowercase_line[search_start..].find(&lowercase_pattern) {
        let a = search_start + rel;
        let b = a + lowercase_pattern.len();

        result.push_str(&line[last..a]);
        result.push_str(&line[a..b].red().to_string());

        last = b;
        search_start = b;
    }
    result.push_str(&line[last..]);
    
    return result;
}