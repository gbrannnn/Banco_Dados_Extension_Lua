use std::{collections::HashMap, hash::RandomState};
use mlua::{Lua, Table};

use crate::db::init_lua::init_lua;

pub mod init_lua;

pub struct KVSstore {
    data: HashMap<String, String, RandomState>,
    lua: Lua
}


impl KVSstore {
    pub fn new() -> Self {
        KVSstore { 
            data: HashMap::new(),
            lua: init_lua()
        }
    }

    pub fn add(&mut self, key: &str, value: &str) {

        if key.contains("cpf_") {
            let cpf_validator: mlua::Function = self.globals().get("validar_cpf")
                .expect("Erro ao validar cpf");

            let result: bool = cpf_validator.call(value)
                .expect("Erro");
            
            if !result { 
                println!("CPF Invalido!");
                return;
            };
        }

        if key.contains("data_") {
            let date_validator: mlua::Function = self.globals().get("validar_data_ISO8601")
                .expect("Erro ao validar data");

            let result: bool = date_validator.call(value)
                .expect("Erro");

            if !result { 
                println!("Data no formato Invalido!");
                return;
            };
        }

        println!("{key}: {value}");
        println!("Valor adicionado");

        self.data.insert(key.to_string(), value.to_string());
    }

    pub fn get(&self, key: &str) -> String  {
        match self.data.get(key) {
            Some(value) => {

                if key.contains("cpf_") {
                    let cpf_format: mlua::Function = self.globals().get("formatar_cpf")
                        .expect("Erro ao formatar cpf");

                    let result: String = cpf_format.call(value.as_str())
                        .expect("Erro");
                    return result;
                }

                if key.contains("data_") {
                    let date_format: mlua::Function = self.globals().get("formatar_data")
                        .expect("Erro ao formatar cpf");

                    let result: String = date_format.call(value.as_str())
                        .expect("Erro");
                    return result;
                }

                return value.clone();
            },
            None => return "".to_string(),
        }
    }


    fn globals(&self) -> Table{
       return self.lua.globals();
    }
}


pub mod command {
    pub mod command_index {
        pub const DB_COMMAND: usize = 0;
        pub const KEY: usize = 1;
        pub const VALUE:usize = 2;
    }

    pub mod command_size {
        pub const ADD: usize = 3;
        pub const GET: usize = 2;
    }

    pub enum Commands {
        ADD,
        GET,
        EXIT,
        EMPTY
    }
    
    impl Commands {
        pub fn command(c: &str)-> Commands{
            match c {
                "add" => return Commands::ADD,
                "get" => return Commands::GET,
                "exit" => return  Commands::EXIT,
                _ => return Commands::EMPTY
            }
        }
    }

}

