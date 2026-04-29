#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
//Debug 允许使用{：？}占位符打印结构体
//Clone 允许复制结构体
//serde::Serialize 允许将结构体序列化为 JSON 字符串
//serde::Deserialize 允许将 JSON 字符串反序列化为结构体
pub struct Todo {
    pub id: u32,
    pub content: String,
    pub completed: bool,
}

impl Todo {
    pub fn new(id: u32, content: String) -> Self {
        Todo {
            id,
            content,
            completed: false,
        }
    }

    pub fn mark_done(&mut self) {
        self.completed = true;
    }

    pub fn display(&self) -> String {
        format!(
            "{} [{}] {}",
            self.id,
            if self.completed { "x" } else { " " },
            self.content
        )
        //format! 连接字符串，适用于String和&str，与println！用法类似
    }

    pub fn show_details(&self) -> String {
        format!(
            "ID: {}\nStatus: {}\nContent: {}",
            self.id,
            if self.completed { "Done" } else { "Pending" },
            self.content
        )
    }
}
