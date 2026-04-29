mod command;
mod storage;
mod todo;

use crate::command::Command;
use crate::storage::TodoStorage;
use std::env;

/// ## 与Add匹配成功
/// 如果底层存储成功，返回值赋给id
/// 如果存储到文件失败返回Err（错误对象），就打印出错误对象
/// ```
///  if let Err(e) = storage.save_to_file() {
///        eprintln!("Error saving: {}", e);
///   }
///```
/// ## 与List匹配成功
/// 如果底层存储为空，打印出“No todos found.”
/// 如果底层存储不为空，打印出所有待办事项
/// ## 与Done匹配成功
/// 如果底层存储成功，打印出“Marked todo #{} as done”
/// 如果底层存储失败，打印出“Failed to mark todo #{} as done”
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        return;
    }

    let command = Command::parse_from_args(&args);
    let mut storage = TodoStorage::new();

    match command {
        Command::Add(content) => {
            let id = storage.add_todo(content);
            println!("Added todo #{}", id);
            if let Err(e) = storage.save_to_file() {
                eprintln!("Error saving: {}", e);
            }
        }
        Command::List => {
            let todos = storage.list_todos();
            if todos.is_empty() {
                println!("No todos found.");
            } else {
                println!("ID  Status  Content");
                println!("----  ------  -------");
                for todo in todos {
                    println!("{}", todo.display());
                }
            }
        }
        Command::Done(id) => match storage.get_todo(id) {
            Some(_) => {
                if storage.mark_done(id) {
                    println!("Marked todo #{} as done", id);
                    if let Err(e) = storage.save_to_file() {
                        eprintln!("Error saving: {}", e);
                    }
                } else {
                    println!("Failed to mark todo #{} as done", id);
                }
            }
            None => {
                println!("Todo #{} not found", id);
            }
        },
        Command::Remove(id) => match storage.remove_todo(id) {
            Some(_) => {
                println!("Removed todo #{}", id);
                if let Err(e) = storage.save_to_file() {
                    eprintln!("Error saving: {}", e);
                }
            }
            None => {
                println!("Todo #{} not found", id);
            }
        },
        Command::Show(id) => match storage.get_todo(id) {
            Some(todo) => {
                println!("{}", todo.show_details());
            }
            None => {
                println!("Todo #{} not found", id);
            }
        },
        Command::Edit(id, content) => {
            if let Some(todo) = storage.get_todo_mut(id) {
                todo.content = content;
                println!("Updated todo #{}", id);
                if let Err(e) = storage.save_to_file() {
                    eprintln!("Error saving: {}", e);
                }
            } else {
                println!("Todo #{} not found", id);
            }
        }
        Command::Invalid => {
            println!("Invalid command");
            print_usage();
        }
    }
}

fn print_usage() {
    println!("Usage:");
    println!("  todo-cli add <content>     - Add a new todo");
    println!("  todo-cli list             - List all todos");
    println!("  todo-cli done <id>        - Mark a todo as done");
    println!("  todo-cli remove <id>      - Remove a todo");
    println!("  todo-cli show <id>        - Show todo details");
    println!("  todo-cli edit <id> <content> - Edit todo content");
}
