/// Commandes builtins (cd, pwd, export, exit, etc.)
use std::env;

pub fn is_builtin(cmd: &str) -> bool {
    matches!(
        cmd,
        "cd" | "pwd" | "export" | "exit" | "echo" | "jobs" | "fg" | "bg" | "history"
    )
}

pub fn execute_builtin(
    cmd: &str,
    args: &[String],
    job_manager: &mut crate::job::JobManager,
) -> Option<i32> {
    match cmd {
        "cd" => builtin_cd(args),
        "pwd" => builtin_pwd(args),
        "export" => builtin_export(args),
        "exit" => builtin_exit(args),
        "echo" => builtin_echo(args),
        "jobs" => Some(job_manager.list_jobs()),
        "fg" => Some(job_manager.foreground(args.get(0).map(|s| s.as_str()))),
        "bg" => Some(job_manager.background(args.get(0).map(|s| s.as_str()))),
        "history" => builtin_history(args),
        _ => None,
    }
}

fn builtin_cd(args: &[String]) -> Option<i32> {
    let path = if args.is_empty() {
        env::var("HOME").unwrap_or_else(|_| ".".to_string())
    } else {
        args[0].clone()
    };

    match env::set_current_dir(&path) {
        Ok(_) => Some(0),
        Err(e) => {
            eprintln!("cd: {}: {}", path, e);
            Some(1)
        }
    }
}

fn builtin_pwd(_args: &[String]) -> Option<i32> {
    match env::current_dir() {
        Ok(path) => {
            println!("{}", path.display());
            Some(0)
        }
        Err(e) => {
            eprintln!("pwd: {}", e);
            Some(1)
        }
    }
}

fn builtin_export(args: &[String]) -> Option<i32> {
    if args.is_empty() {
        // Lister toutes les variables
        for (key, value) in env::vars() {
            println!("export {}={}", key, value);
        }
        return Some(0);
    }

    for arg in args {
        if let Some(pos) = arg.find('=') {
            let key = &arg[..pos];
            let value = &arg[pos + 1..];
            env::set_var(key, value);
        } else {
            eprintln!("export: {}: invalid format", arg);
            return Some(1);
        }
    }

    Some(0)
}

fn builtin_exit(args: &[String]) -> Option<i32> {
    let code = if args.is_empty() {
        0
    } else {
        args[0].parse().unwrap_or(1)
    };
    std::process::exit(code);
}

fn builtin_echo(args: &[String]) -> Option<i32> {
    println!("{}", args.join(" "));
    Some(0)
}

fn builtin_history(_args: &[String]) -> Option<i32> {
    // Sera implémenté avec le module history
    Some(0)
}
