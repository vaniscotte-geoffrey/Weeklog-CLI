use crate::model::Task;
use chrono::NaiveDate;
use std::fs::{create_dir_all, File};
use std::io::{Read, Write};
use std::path::PathBuf;

pub struct Storage {
    base_path: PathBuf,
}

impl Storage {
    pub fn new<P: Into<PathBuf>>(path: P) -> Self {
        let base_path = path.into();
        create_dir_all(&base_path).unwrap();
        Self { base_path }
    }

    pub fn get_tasks_for_date(&self, date: NaiveDate) -> Vec<Task> {
        let path = self.task_file_path(date);
        if !path.exists() {
            return vec![];
        }
        let mut file = File::open(&path).unwrap();
        let mut content = String::new();
        file.read_to_string(&mut content).unwrap();
        serde_json::from_str(&content).unwrap_or_else(|_| vec![])
    }

    pub fn save_tasks_for_date(&self, date: NaiveDate, tasks: &[Task]) -> std::io::Result<()> {
        let path = self.task_file_path(date);
        let content = serde_json::to_string_pretty(tasks).unwrap();
        let mut file = File::create(&path)?;
        file.write_all(content.as_bytes())
    }

    pub fn add_task(&self, task: &Task) -> std::io::Result<()> {
        let mut tasks = self.get_tasks_for_date(task.date);
        tasks.push(task.clone());
        self.save_tasks_for_date(task.date, &tasks)
    }

    fn task_file_path(&self, date: NaiveDate) -> PathBuf {
        self.base_path.join(format!("{}.json", date.format("%Y-%m-%d")))
    }
}

