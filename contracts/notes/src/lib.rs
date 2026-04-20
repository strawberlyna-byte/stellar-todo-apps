#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// Struktur data yang akan menyimpan todo
#[contracttype]
#[derive(Clone, Debug)]
pub struct Todo {
    id: u64,
    title: String,
    description: String,
    is_done: bool,
    created_at: u64,
}

// Storage key untuk data todo
const TODO_DATA: Symbol = symbol_short!("TODO_DATA");

#[contract]
pub struct TodoContract;

#[contractimpl]
impl TodoContract {
    pub fn get_todos(env: Env) -> Vec<Todo> {
        return env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));
    }

    // Fungsi untuk membuat todo baru
    pub fn create_todo(env: Env, title: String, description: String) -> String {
        let mut todos: Vec<Todo> = env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));
        
        let todo = Todo {
            id: env.prng().gen::<u64>(),
            title: title,
            description: description,
            is_done: false,
            created_at: env.ledger().timestamp(),
        };
        
        todos.push_back(todo);
        env.storage().instance().set(&TODO_DATA, &todos);
        
        return String::from_str(&env, "Todo berhasil ditambahkan");
    }

    // Fungsi untuk menghapus todo berdasarkan id
    pub fn delete_todo(env: Env, id: u64) -> String {
        let mut todos: Vec<Todo> = env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));

        for i in 0..todos.len() {
            if todos.get(i).unwrap().id == id {
                todos.remove(i);

                env.storage().instance().set(&TODO_DATA, &todos);
                return String::from_str(&env, "Berhasil hapus todo");
            }
        }

        return String::from_str(&env, "Todo tidak ditemukan")
    }

    // Fungsi untuk menandai todo selesai
    pub fn mark_done(env: Env, id: u64) -> String {
        let mut todos: Vec<Todo> = env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));

        for i in 0..todos.len() {
            let mut todo = todos.get(i).unwrap();

            if todo.id == id {
                todo.is_done = true;

                todos.set(i, todo);
                env.storage().instance().set(&TODO_DATA, &todos);

                return String::from_str(&env, "Todo ditandai selesai");
            }
        }

        return String::from_str(&env, "Todo tidak ditemukan")
    }
}

mod test;