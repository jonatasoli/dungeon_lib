/// Biblioteca compartilhada para o RPG Dungeon
/// Contém todas as estruturas de dados e lógica do jogo

pub mod models;
pub mod combat;
pub mod dungeon;
pub mod parser;

pub use models::*;
pub use combat::*;
pub use dungeon::*;
pub use parser::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_library_exports() {
        // Testa se todos os módulos estão acessíveis
        let _ = Player::new("Test".to_string());
        let _ = DungeonMap::new();
        assert!(true, "Library modules are accessible");
    }
}
