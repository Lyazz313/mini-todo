use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;

const TASKS_FILE: &str = "tasks.txt";

#[derive(Debug, PartialEq, Eq)]
struct Task {
    id: u64,
    done: bool,
    description: String,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        return Ok(());
    };

    let mut tasks = load_tasks(TASKS_FILE)?;
    match command.as_str() {
        "add" => {
            let description = args.collect::<Vec<_>>().join(" ");
            if description.trim().is_empty() {
                return Err("provide a task description".into());
            }
            if description.contains(['\t', '\n', '\r']) {
                return Err("task descriptions cannot contain tabs or newlines".into());
            }

            let id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
            tasks.push(Task {
                id,
                done: false,
                description,
            });
            save_tasks(TASKS_FILE, &tasks)?;
            println!("Added task #{id}.");
        }
        "list" => {
            if tasks.is_empty() {
                println!("No tasks yet. Add one with: todo add \"task description\"");
            } else {
                for task in tasks {
                    let status = if task.done { "x" } else { " " };
                    println!("[{status}] {}: {}", task.id, task.description);
                }
            }
        }
        "done" => {
            let id = parse_id(args.next())?;
            let task = find_task_mut(&mut tasks, id)?;
            task.done = true;
            save_tasks(TASKS_FILE, &tasks)?;
            println!("Marked task #{id} as done.");
        }
        "remove" => {
            let id = parse_id(args.next())?;
            let original_len = tasks.len();
            tasks.retain(|task| task.id != id);
            if tasks.len() == original_len {
                return Err(format!("task #{id} was not found").into());
            }
            save_tasks(TASKS_FILE, &tasks)?;
            println!("Removed task #{id}.");
        }
        _ => {
            print_usage();
            return Err(format!("unknown command: {command}").into());
        }
    }

    Ok(())
}

fn parse_id(raw_id: Option<String>) -> Result<u64, Box<dyn Error>> {
    raw_id
        .ok_or("provide a task ID")?
        .parse::<u64>()
        .map_err(|_| "task ID must be a positive number".into())
}

fn find_task_mut(tasks: &mut [Task], id: u64) -> Result<&mut Task, Box<dyn Error>> {
    tasks
        .iter_mut()
        .find(|task| task.id == id)
        .ok_or_else(|| format!("task #{id} was not found").into())
}

fn load_tasks(path: impl AsRef<Path>) -> Result<Vec<Task>, Box<dyn Error>> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };

    contents
        .lines()
        .enumerate()
        .map(|(index, line)| {
            let mut fields = line.splitn(3, '\t');
            let id = fields
                .next()
                .ok_or_else(|| format!("invalid task on line {}", index + 1))?
                .parse::<u64>()?;
            let done = fields
                .next()
                .ok_or_else(|| format!("invalid task on line {}", index + 1))?
                .parse::<bool>()?;
            let description = fields
                .next()
                .ok_or_else(|| format!("invalid task on line {}", index + 1))?
                .to_owned();
            Ok(Task {
                id,
                done,
                description,
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()
}

fn save_tasks(path: impl AsRef<Path>, tasks: &[Task]) -> Result<(), Box<dyn Error>> {
    let contents = tasks
        .iter()
        .map(|task| format!("{}\t{}\t{}\n", task.id, task.done, task.description))
        .collect::<String>();
    fs::write(path, contents)?;
    Ok(())
}

fn print_usage() {
    println!(
        "Rust Mini Todo\n\
         Usage:\n\
         \ttodo add <description>\n\
         \ttodo list\n\
         \ttodo done <id>\n\
         \ttodo remove <id>"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_file_round_trip_preserves_tasks() {
        let path = env::temp_dir().join(format!(
            "rust-mini-todo-test-{}.txt",
            std::process::id()
        ));
        let expected = vec![Task {
            id: 7,
            done: true,
            description: "belajar Rust".to_owned(),
        }];

        save_tasks(&path, &expected).unwrap();
        let actual = load_tasks(&path).unwrap();
        fs::remove_file(path).unwrap();

        assert_eq!(actual, expected);
    }

    #[test]
    fn missing_task_file_starts_with_empty_list() {
        let path = env::temp_dir().join(format!(
            "rust-mini-todo-missing-{}.txt",
            std::process::id()
        ));
        assert!(load_tasks(path).unwrap().is_empty());
    }
}
