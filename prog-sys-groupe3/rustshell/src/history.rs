/// Historique persistant et autocomplétion
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

pub struct History {
    history_file: PathBuf,
    commands: Vec<String>,
    position: usize,
}

impl History {
    pub fn new() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let history_file = PathBuf::from(home).join(".rustshell_history");

        let mut history = History {
            history_file: history_file.clone(),
            commands: Vec::new(),
            position: 0,
        };

        history.load();
        history
    }

    fn load(&mut self) {
        if let Ok(file) = File::open(&self.history_file) {
            let reader = BufReader::new(file);
            for line in reader.lines() {
                if let Ok(cmd) = line {
                    self.commands.push(cmd);
                }
            }
        }
        self.position = self.commands.len();
    }

    pub fn add(&mut self, cmd: String) {
        self.commands.push(cmd.clone());
        self.position = self.commands.len();

        // Sauvegarder immédiatement
        let _ = self.save();
    }

    fn save(&self) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.history_file)?;

        if let Some(cmd) = self.commands.last() {
            writeln!(file, "{}", cmd)?;
        }

        Ok(())
    }

    pub fn previous(&mut self) -> Option<String> {
        if self.position > 0 {
            self.position -= 1;
            self.commands.get(self.position).cloned()
        } else {
            None
        }
    }

    pub fn next(&mut self) -> Option<String> {
        if self.position < self.commands.len() - 1 {
            self.position += 1;
            self.commands.get(self.position).cloned()
        } else if self.position < self.commands.len() {
            self.position = self.commands.len();
            Some(String::new())
        } else {
            None
        }
    }

    pub fn get_all(&self) -> Vec<String> {
        self.commands.clone()
    }

    pub fn print_history(&self) {
        for (i, cmd) in self.commands.iter().enumerate() {
            println!("{:4}  {}", i + 1, cmd);
        }
    }

    pub fn autocomplete(&self, prefix: &str) -> Vec<String> {
        let mut completions = Vec::new();
        let prefix = prefix.to_lowercase();

        for cmd in &self.commands {
            if cmd.to_lowercase().starts_with(&prefix) && !completions.contains(cmd) {
                completions.push(cmd.clone());
            }
        }

        completions
    }
}
