#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Add(String),
    List,
    Done(u32),
    Remove(u32),
    Show(u32),
    Edit(u32, String),
    Invalid,
}

impl Command {
    pub fn parse_from_args(args: &[String]) -> Self {
        if args.len() < 2 {
            return Command::Invalid;
        }

        let command = &args[1];
        let parts = args.iter().skip(2).cloned().collect::<Vec<String>>();

        match command.as_str() {
            "add" => {
                if parts.is_empty() {
                    Command::Invalid
                } else {
                    let content = parts.join(" ");
                    Command::Add(content)
                }
            }
            "list" => Command::List,
            "done" | "remove" | "show" => {
                if parts.is_empty() {
                    Command::Invalid
                } else {
                    if let Ok(id) = parts[0].parse::<u32>() {
                        match command.as_str() {
                            "done" => Command::Done(id),
                            "remove" => Command::Remove(id),
                            "show" => Command::Show(id),
                            _ => Command::Invalid,
                        }
                    } else {
                        Command::Invalid
                    }
                }
            }
            "edit" => {
                if parts.len() < 2 {
                    Command::Invalid
                } else {
                    if let Ok(id) = parts[0].parse::<u32>() {
                        let content = parts[1..].join(" ");
                        Command::Edit(id, content)
                    } else {
                        Command::Invalid
                    }
                }
            }
            _ => Command::Invalid,
        }
    }
}
