/// Gestion des jobs et processus en arrière-plan
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Job {
    pub id: usize,
    pub pid: u32,
    pub cmd: String,
    pub running: bool,
}

pub struct JobManager {
    jobs: HashMap<usize, Job>,
    next_id: usize,
    last_foreground_pid: Option<u32>,
}

impl JobManager {
    pub fn new() -> Self {
        JobManager {
            jobs: HashMap::new(),
            next_id: 1,
            last_foreground_pid: None,
        }
    }

    pub fn add_job(&mut self, pid: u32, cmd: String) -> usize {
        let id = self.next_id;
        self.next_id += 1;

        self.jobs.insert(
            id,
            Job {
                id,
                pid,
                cmd,
                running: true,
            },
        );

        id
    }

    pub fn remove_job(&mut self, id: usize) {
        self.jobs.remove(&id);
    }

    pub fn set_foreground(&mut self, pid: u32) {
        self.last_foreground_pid = Some(pid);
    }

    pub fn list_jobs(&mut self) -> i32 {
        let mut to_remove = Vec::new();

        for (id, job) in &mut self.jobs {
            if job.running {
                println!("[{}]  {}  {}", job.id, job.pid, job.cmd);
            } else {
                to_remove.push(*id);
            }
        }

        for id in to_remove {
            self.jobs.remove(&id);
        }

        0
    }

    pub fn foreground(&mut self, job_id: Option<&str>) -> i32 {
        // Ramener un job en avant-plan
        if let Some(id_str) = job_id {
            if let Ok(id) = id_str.parse::<usize>() {
                if let Some(job) = self.jobs.get_mut(&id) {
                    println!("Bringing job {} (pid {}) to foreground", job.id, job.pid);
                    // utiliser kill pour envoyer SIGCONT
                    unsafe {
                        libc::kill(job.pid as i32, libc::SIGCONT);
                    }
                    return 0;
                }
            }
        }

        eprintln!("fg: job not found");
        1
    }

    pub fn background(&mut self, job_id: Option<&str>) -> i32 {
        // Envoyer un job en arrière-plan
        if let Some(id_str) = job_id {
            if let Ok(id) = id_str.parse::<usize>() {
                if let Some(job) = self.jobs.get_mut(&id) {
                    println!("Continuing job {} (pid {}) in background", job.id, job.pid);
                    unsafe {
                        libc::kill(job.pid as i32, libc::SIGCONT);
                    }
                    return 0;
                }
            }
        }

        eprintln!("bg: job not found");
        1
    }

    pub fn mark_stopped(&mut self, pid: u32) {
        for (_, job) in &mut self.jobs {
            if job.pid == pid {
                job.running = false;
            }
        }
    }
}
