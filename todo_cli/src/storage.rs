use crate::todo::Todo;
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

const STORAGE_FILE: &str = "todos.json";

pub struct TodoStorage {
    todos: Vec<Todo>,
    next_id: u32,
    id_map: HashMap<u32, usize>, // Map ID to index in vector
}

impl TodoStorage {
    pub fn new() -> Self {
        let mut storage = TodoStorage {
            todos: Vec::new(),
            next_id: 1,
            id_map: HashMap::new(),
        };
        storage.load_from_file();
        storage
        //rust里，函数最后一行不加分号，就是一个表达式，相当于return storage;
    }

    pub fn add_todo(&mut self, content: String) -> u32 {
        let id = self.next_id;
        let todo = Todo::new(id, content);

        self.id_map.insert(id, self.todos.len());
        self.todos.push(todo);

        self.next_id += 1;
        id
    }

    pub fn get_todo(&self, id: u32) -> Option<&Todo> {
        self.id_map
            .get(&id) //从hashmap里查ID对应的索引，一个指向索引的引用
            .and_then(|&index| self.todos.get(index))
        //add_then:如果上一步返回Some（Value），就执行闭包里的代码，并返回必报的结果
        //### self.todos.get(index)
        //- 这是在 Vec （动态数组）上调用 get 方法。
        //- 它会检查索引是否越界。如果不越界，返回 Some(&Todo) ；如果越界，返回 None 。
        //|&index|  :闭包语法，上一步传的是&usize，所以这里要解引用，得到usize直接用于self.todos.get(index)
    }

    pub fn get_todo_mut(&mut self, id: u32) -> Option<&mut Todo> {
        self.id_map
            .get(&id)
            .and_then(|&index| self.todos.get_mut(index))
    }

    pub fn remove_todo(&mut self, id: u32) -> Option<Todo> {
        if let Some(&index) = self.id_map.get(&id) {
            self.id_map.remove(&id);
            Some(self.todos.remove(index))
        } else {
            None
        }
    }

    pub fn mark_done(&mut self, id: u32) -> bool {
        if let Some(todo) = self.get_todo_mut(id) {
            todo.mark_done();
            true
        } else {
            false
        }
    }

    pub fn list_todos(&self) -> &[Todo] {
        &self.todos
    }

    fn load_from_file(&mut self) {
        if !Path::new(STORAGE_FILE).exists() {
            return;
        }

        let mut file = match File::open(STORAGE_FILE) {
            Ok(file) => file,
            Err(_) => return,
            //通配符_ 表示忽略错误，直接返回
        };

        let mut contents = String::new();
        if file.read_to_string(&mut contents).is_err() {
            return;
        }

        let data: serde_json::Value = match serde_json::from_str(&contents) {
            Ok(data) => data,
            Err(_) => return,
        };

        if let Some(todos_array) = data["todos"].as_array() {
            self.todos.clear();
            self.id_map.clear();

            for todo_data in todos_array {
                if let Ok(todo) = serde_json::from_value::<Todo>(todo_data.clone()) {
                    // from_value 泛型函数，将通用的 JSON 值转换 Todo 为结构体实例
                    // if let Ok 模式匹配直接处理 Result 类型，比先转 .ok() 再匹配 Some 更地道
                    let id = todo.id;
                    self.id_map.insert(id, self.todos.len());
                    self.todos.push(todo);
                    if id + 1 > self.next_id {
                        self.next_id = id + 1;
                    }
                }
            }
        }
    }

    /// 将当前的待办事项列表持久化存储到磁盘上的 JSON 文件上
    ///
    /// ## 1. 函数签名
    ///
    /// ```rust
    /// pub fn save_to_file(&self) -> Result<(), Box<dyn std::error::Error>>
    /// ```
    ///
    /// - `&self`：这是一个只读操作，不需要修改内存中的 `TodoStorage` 对象。
    /// - `Result<(), ...>`：
    ///   - 成功时返回 `()`（即 unit 类型，类似 C++ 的 `void`）。
    ///   - 失败时返回一个错误对象。
    /// - `Box<dyn std::error::Error>`：这是一个 Trait 对象。
    ///   - 作用：它表示“任何实现了 Error 接口的类型”。因为文件创建可能会报 I/O 错误，JSON 序列化可能会报格式错误，用 `Box<dyn Error>` 可以把这些不同种类的错误统一打包返回。
    ///
    /// ## 2. 构造 JSON 数据
    ///
    /// ```rust
    /// let data = serde_json::json!({
    ///     "todos": self.todos
    /// });
    /// ```
    ///
    /// - **作用**：将当前的待办事项列表转换为 JSON 字符串。
    /// - **返回值**：一个 JSON 对象。
    ///
    /// ## 3. 创建文件与 `?` 运算符
    ///
    /// ```rust
    /// let mut file = File::create(STORAGE_FILE)?;
    /// ```
    ///
    /// - **作用**：创建一个文件，如果文件不存在则创建，如果文件存在则覆盖。
    /// - **`?` 运算符**：
    ///   - 如果 `File::create` 返回 `Ok(file)`，则解包并将文件句柄赋给 `file`。
    ///   - 如果返回 `Err(e)`，则函数立刻提前结束，并将错误自动打包返回。
    ///
    /// ## 4. 写入数据
    ///
    /// ```rust
    /// file.write_all(data.to_string().as_bytes())?;
    /// ```
    ///
    /// - **作用**：将 JSON 字符串写入文件。
    /// - `data.to_string()`：将 JSON 对象序列化为 `String`。
    /// - `.as_bytes()`：将字符串转换为字节切片 `&[u8]` 以便写入。
    pub fn save_to_file(&self) -> Result<(), Box<dyn std::error::Error>> {
        let data = serde_json::json!({
            "todos": self.todos
        });

        let mut file = File::create(STORAGE_FILE)?;
        file.write_all(data.to_string().as_bytes())?;
        Ok(())
    }
}
