use mlua::{Lua};
use std::fs;

pub fn init_lua()-> Lua {
    let lua = Lua::new();
    let script = fs::read_to_string("src/scripts/main.lua")
        .expect("Não conseguiu ler o arquivo Lua");
    lua.load(&script)
        .exec()
        .expect("Erro ao dar load no script de lua");
    return lua
}