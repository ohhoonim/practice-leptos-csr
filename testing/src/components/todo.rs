#[derive(Clone, Debug, PartialEq)]
pub struct Todo {
    pub title: String,
    pub completed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Todos {
    pub items: Vec<Todo>,
}

impl Todos {
    pub fn new(items: Vec<Todo>) -> Self {
        Self { items }
    }
    pub fn num_remaining(&self) -> usize {
        self.items.iter().filter(|todo| !todo.completed).count()
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_num_remaining() {
        let todos = Todos::new(vec![
            Todo {
                title: "mem".to_string(),
                completed: false,
            },
            Todo {
                title: "regist".to_string(),
                completed: false,
            },
        ]);

        assert_eq!(todos.num_remaining(), 2);
    }
}
