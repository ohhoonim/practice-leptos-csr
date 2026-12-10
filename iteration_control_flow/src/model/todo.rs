#[derive(Debug, Clone)]
pub struct Todo {
    pub id: usize,
    pub title: String,
}

impl Todo {
    pub fn initTodos() -> Vec<Self> {
        vec![
            Todo { id: 1, title: "6시 기상".to_string()},
            Todo { id: 2, title: "6시 칼퇴근".to_string()},
        ]
    }



}