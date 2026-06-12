/// Exécuteur de commandes simples et gestion des redirections/pipes
use crate::builtins::{execute_builtin, is_builtin};
use crate::job::JobManager;
use crate::lexer::RedirectType;
use crate::parser::{Pipeline, SimpleCommand};
use std::env;
use std::fs::{File, OpenOptions};
use std::process::{Command, Stdio};

pub struct Executor {
    pub job_manager: JobManager,
}

impl Executor {
    pub fn new() -> Self {
        Executor {
            job_manager: JobManager::new(),
        }
    }

    pub fn execute_pipeline(&mut self, pipeline: &Pipeline) -> i32 {
        if pipeline.commands.is_empty() {
            return 1;
        }

        // Cas d'une seule commande
        if pipeline.commands.len() == 1 {
            return self.execute_simple(&pipeline.commands[0]);
        }

        // Cas de plusieurs commandes avec pipes
        self.execute_piped(&pipeline.commands)
    }

    fn execute_simple(&mut self, cmd: &SimpleCommand) -> i32 {
        // Vérifier si c'est une builtin
        if is_builtin(&cmd.program) {
            // Si c'est une builtin et qu'il y a des redirections, fork et exécute
            if !cmd.redirects.is_empty() {
                return self.execute_with_redirect(cmd);
            }
            if let Some(code) = execute_builtin(&cmd.program, &cmd.args, &mut self.job_manager) {
                return code;
            }
        }

        let mut command = self.resolve_command(&cmd.program);

        for arg in &cmd.args {
            command.arg(arg);
        }

        // Appliquer les redirections
        for redirect in &cmd.redirects {
            command = self.apply_redirect(command, redirect);
        }

        command.current_dir(env::current_dir().unwrap_or_default());

        match command.status() {
            Ok(status) => {
                if let Some(code) = status.code() {
                    if cmd.background {
                        println!("[{}] (Background)", std::process::id());
                    }
                    code
                } else {
                    1
                }
            }
            Err(e) => {
                eprintln!("Error executing {}: {}", cmd.program, e);
                1
            }
        }
    }

    fn execute_with_redirect(&mut self, cmd: &SimpleCommand) -> i32 {
        // Créer une commande wrapper qui redirige vers le builtin
        let mut command = Command::new("/bin/sh");
        command.arg("-c");

        let mut cmdline = format!("{}", cmd.program);
        for arg in &cmd.args {
            cmdline.push(' ');
            cmdline.push_str(&shell_escape(arg));
        }

        // Ajouter les redirections
        for redirect in &cmd.redirects {
            cmdline.push(' ');
            match redirect.redirect_type {
                RedirectType::Input => cmdline.push('<'),
                RedirectType::Output => cmdline.push('>'),
                RedirectType::Append => cmdline.push_str(">>"),
                RedirectType::ErrorOutput => cmdline.push_str("2>"),
            }
            cmdline.push(' ');
            cmdline.push_str(&shell_escape(&redirect.target));
        }

        command.arg(&cmdline);
        command.current_dir(env::current_dir().unwrap_or_default());

        match command.status() {
            Ok(status) => status.code().unwrap_or(1),
            Err(e) => {
                eprintln!("Error executing {}: {}", cmd.program, e);
                1
            }
        }
    }

    fn execute_piped(&mut self, commands: &[SimpleCommand]) -> i32 {
        let mut prev_child: Option<std::process::Child> = None;

        for (i, cmd) in commands.iter().enumerate() {
            let mut command = self.resolve_command(&cmd.program);

            for arg in &cmd.args {
                command.arg(arg);
            }

            // Stdin du premier pipe vient du previous stdout
            if i > 0 {
                if let Some(child) = prev_child.take() {
                    if let Some(stdout) = child.stdout {
                        command.stdin(stdout);
                    }
                }
            }

            // Stdout pour tous sauf le dernier
            if i < commands.len() - 1 {
                command.stdout(Stdio::piped());
            } else {
                // Appliquer les redirections au dernier
                for redirect in &cmd.redirects {
                    command = self.apply_redirect(command, redirect);
                }
            }

            match command.spawn() {
                Ok(child) => {
                    if i < commands.len() - 1 {
                        prev_child = Some(child);
                    } else {
                        if let Ok(status) = child.wait_with_output() {
                            return if status.status.success() { 0 } else { 1 };
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error executing {}: {}", cmd.program, e);
                    return 1;
                }
            }
        }

        0
    }

    fn resolve_command(&self, program: &str) -> Command {
        // Vérifier chemin absolu
        if program.starts_with('/') {
            return Command::new(program);
        }

        // Chercher dans PATH
        if let Ok(path_env) = env::var("PATH") {
            for path_dir in path_env.split(':') {
                let full_path = format!("{}/{}", path_dir, program);
                if std::path::Path::new(&full_path).exists() {
                    return Command::new(full_path);
                }
            }
        }

        // Par défaut, laisser le système trouver
        Command::new(program)
    }

    fn apply_redirect(&self, mut command: Command, redirect: &crate::parser::Redirect) -> Command {
        match redirect.redirect_type {
            RedirectType::Input => {
                if let Ok(file) = File::open(&redirect.target) {
                    command.stdin(file);
                }
            }
            RedirectType::Output => {
                if let Ok(file) = File::create(&redirect.target) {
                    command.stdout(file);
                }
            }
            RedirectType::Append => {
                if let Ok(file) = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&redirect.target)
                {
                    command.stdout(file);
                }
            }
            RedirectType::ErrorOutput => {
                if let Ok(file) = File::create(&redirect.target) {
                    command.stderr(file);
                }
            }
        }

        command
    }
}

fn shell_escape(s: &str) -> String {
    if s.contains(' ') || s.contains('"') || s.contains('\'') {
        format!("'{}'", s.replace('\'', "'\\''"))
    } else {
        s.to_string()
    }
}
