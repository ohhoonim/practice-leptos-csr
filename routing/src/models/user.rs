#[derive(Clone)]
pub struct User {
    pub id: u32,
    pub name: &'static str,
    pub role: &'static str,
}

impl User {
    pub fn init_users() -> Vec<Self> {
        vec![
            User { id: 1, name: "Ada Lovelace", role: "Compiler pioneer", },
            User { id: 2, name: "Grace Hopper", role: "Debugger", },
            User { id: 3, name: "Barbara Liskov", role: "Type systems", },
            User { id: 4, name: "Graydon Hoare", role: "Rust creator", },
            User { id: 5, name: "Carol Nichols", role: "Rust educator", },
        ]
    }
}