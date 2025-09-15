use crate::db::command::{Commands, command_index, command_size};
use crate::db::KVSstore;
use std::io::{self, Write};

pub mod db;

fn main() {

    let mut db = KVSstore::new();
    println!("
    -----Banco chave valor iniciado-----
    ADD <key> <value> - para adicionar chave e valor ao banco
    GET <key> - pegar valor por chave
    EXIT - fechar banco
    ------------------------------------
    ");

    let mut input = String::new();
    
    loop {
        print!(">> ");
        io::stdout().flush().unwrap();

        io::stdin().read_line(&mut input)
            .expect("Erro ao ler input");
        input = input.trim().to_lowercase();

        let command: Vec<&str> = input.as_str().split(" ").collect();
        let db_command = Commands::command(command[command_index::DB_COMMAND]);

        match db_command {
            Commands::ADD => {
                if command.len() == command_size::ADD {
                    db.add(&command[command_index::KEY], &command[command_index::VALUE]);
                }else{
                    println!("Estrutura do comando invalida");
                }
            }
            Commands::GET => {
                if command.len() == command_size::GET{
                    let valor = db.get(&command[command_index::KEY]);
                    println!("Valor para chave {:?} : {valor}", &command[command_index::KEY]);
                }else {
                    println!("Estrutura do comando invalida");
                }
            }
            Commands::EXIT => {
                println!("Saindo...");
                break;
            }
            _ => {
                println!("Comando não reconhecido");
            }
        }

        input.clear();
    }
}
