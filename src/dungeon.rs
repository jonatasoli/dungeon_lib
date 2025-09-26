/// Gerenciador da dungeon e lógica do jogo
use crate::models::{CellType, Direction, DungeonMap, Item, Monster, Player, PlayerState, Position};
use log::{debug, info};
use serde::{Deserialize, Serialize};

/// Gerenciador do estado da dungeon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DungeonManager {
    pub map: DungeonMap,
    pub player: Player,
    pub current_monster: Option<Monster>,
    pub game_log: Vec<String>,
}

/// Eventos que podem ocorrer na dungeon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DungeonEvent {
    PlayerMoved(Position),
    MonsterEncountered(Monster),
    ItemFound(Item),
    DoorOpened,
    ChestOpened(Item),
    ExitReached,
    WallHit,
    CombatStarted,
    CombatEnded { victory: bool },
}

impl DungeonManager {
    /// Cria um novo gerenciador de dungeon
    pub fn new(player_name: String) -> Self {
        let player = Player::new(player_name);
        let map = DungeonMap::create_sample_dungeon();
        
        DungeonManager {
            map,
            player,
            current_monster: None,
            game_log: vec!["🏰 Você entra na dungeon...".to_string()],
        }
    }

    /// Move o jogador em uma direção
    pub fn move_player(&mut self, direction: Direction) -> Result<DungeonEvent, String> {
        // Não pode mover durante combate
        if self.player.state == PlayerState::InCombat {
            return Err("⚔️ Você está em combate! Termine a luta primeiro.".to_string());
        }

        if self.player.state == PlayerState::Dead {
            return Err("☠️ Você está morto...".to_string());
        }

        let new_pos = self.player.move_to(direction);
        
        // Verifica se pode andar na nova posição
        if !self.map.is_walkable(new_pos) {
            self.game_log.push("🚫 Você bateu em uma parede!".to_string());
            info!("Player hit wall at {:?}", new_pos);
            return Ok(DungeonEvent::WallHit);
        }

        // Move o jogador
        self.player.position = new_pos;
        self.game_log.push(format!("➡️ Você se move para ({}, {})", new_pos.x, new_pos.y));
        debug!("Player moved to {:?}", new_pos);

        // Verifica o que tem na nova posição
        self.check_position()
    }

    /// Verifica o que tem na posição atual do jogador
    fn check_position(&mut self) -> Result<DungeonEvent, String> {
        let pos = self.player.position;
        
        // Verifica se tem monstro
        if let Some(index) = self.find_monster_at(pos) {
            let (_, monster) = self.map.monsters.remove(index);
            self.current_monster = Some(monster.clone());
            self.player.state = PlayerState::InCombat;
            
            self.game_log.push(format!(
                "⚔️ Um {} {} aparece! Prepare-se para lutar!",
                monster.ascii_art, monster.name
            ));
            info!("Combat started with {}", monster.name);
            
            // Remove o monstro do mapa visual
            self.map.cells[pos.y][pos.x] = CellType::Empty;
            
            return Ok(DungeonEvent::MonsterEncountered(monster));
        }

        // Verifica se tem item
        if let Some(index) = self.find_item_at(pos) {
            let (_, item) = self.map.items.remove(index);
            self.player.inventory.push(item.clone());
            
            let item_msg = match &item {
                Item::HealthPotion { heal } => format!("🧪 Poção de vida (+{} HP)", heal),
                Item::Sword { damage } => format!("🗡️ Espada (+{} ataque)", damage),
                Item::Shield { defense } => format!("🛡️ Escudo (+{} defesa)", defense),
                Item::Key { door_id } => format!("🔑 Chave ({})", door_id),
            };
            
            self.game_log.push(format!("📦 Você encontrou: {}", item_msg));
            info!("Item found: {:?}", item);
            
            return Ok(DungeonEvent::ItemFound(item));
        }

        // Verifica tipo de célula
        match self.map.get_cell(pos) {
            Some(CellType::Exit) => {
                self.player.state = PlayerState::Victory;
                self.game_log.push("🎉 Você encontrou a saída! Vitória!".to_string());
                info!("Player reached exit");
                Ok(DungeonEvent::ExitReached)
            }
            Some(CellType::Door) => {
                self.game_log.push("🚪 Você passou por uma porta".to_string());
                Ok(DungeonEvent::DoorOpened)
            }
            Some(CellType::Chest) => {
                let item = Item::HealthPotion { heal: 50 };
                self.player.inventory.push(item.clone());
                self.game_log.push("📦 Você abriu um baú e encontrou uma poção!".to_string());
                self.map.cells[pos.y][pos.x] = CellType::Empty;
                Ok(DungeonEvent::ChestOpened(item))
            }
            _ => Ok(DungeonEvent::PlayerMoved(pos))
        }
    }

    /// Encontra um monstro em uma posição
    fn find_monster_at(&self, pos: Position) -> Option<usize> {
        self.map.monsters.iter().position(|(p, _)| *p == pos)
    }

    /// Encontra um item em uma posição
    fn find_item_at(&self, pos: Position) -> Option<usize> {
        self.map.items.iter().position(|(p, _)| *p == pos)
    }

    /// Usa um item do inventário
    pub fn use_item(&mut self, index: usize) -> Result<String, String> {
        if index >= self.player.inventory.len() {
            return Err("Item não encontrado no inventário".to_string());
        }

        let item = self.player.inventory.remove(index);
        
        match item {
            Item::HealthPotion { heal } => {
                let old_health = self.player.health;
                self.player.heal(heal);
                let healed = self.player.health - old_health;
                
                self.game_log.push(format!("🧪 Você usou uma poção e recuperou {} HP!", healed));
                Ok(format!("Curado {} HP (HP atual: {})", healed, self.player.health))
            }
            Item::Sword { damage } => {
                self.player.attack += damage;
                self.game_log.push(format!("🗡️ Você equipou uma espada (+{} ataque)!", damage));
                Ok(format!("Ataque aumentado para {}", self.player.attack))
            }
            Item::Shield { defense } => {
                self.player.defense += defense;
                self.game_log.push(format!("🛡️ Você equipou um escudo (+{} defesa)!", defense));
                Ok(format!("Defesa aumentada para {}", self.player.defense))
            }
            Item::Key { door_id } => {
                self.game_log.push(format!("🔑 Você usou a chave {}", door_id));
                Ok(format!("Chave {} usada", door_id))
            }
        }
    }

    /// Finaliza o combate atual
    pub fn end_combat(&mut self, victory: bool) {
        self.current_monster = None;
        self.player.state = if victory {
            PlayerState::Idle
        } else {
            PlayerState::Dead
        };
        
        let msg = if victory {
            "⚔️ Você venceu o combate!"
        } else {
            "☠️ Você foi derrotado..."
        };
        
        self.game_log.push(msg.to_string());
        info!("Combat ended: victory={}", victory);
    }

    /// Gera representação ASCII do mapa
    pub fn render_map(&self) -> String {
        let mut output = String::new();
        
        for (y, row) in self.map.cells.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                let pos = Position { x, y };
                
                // Mostra o jogador na posição atual
                if pos == self.player.position {
                    output.push_str("🤺");
                } else {
                    output.push_str(&cell.to_string());
                }
                output.push(' ');
            }
            output.push('\n');
        }
        
        output
    }

    /// Obtém o status atual do jogador
    pub fn get_status(&self) -> String {
        format!(
            "💚 HP: {}/{} | ⚔️ ATK: {} | 🛡️ DEF: {} | 📍 Pos: ({}, {})",
            self.player.health,
            self.player.max_health,
            self.player.attack,
            self.player.defense,
            self.player.position.x,
            self.player.position.y
        )
    }

    /// Obtém o inventário formatado
    pub fn get_inventory_display(&self) -> String {
        if self.player.inventory.is_empty() {
            return "🎒 Inventário vazio".to_string();
        }

        let mut inv = String::from("🎒 Inventário:\n");
        for (i, item) in self.player.inventory.iter().enumerate() {
            let item_str = match item {
                Item::HealthPotion { heal } => format!("[{}] 🧪 Poção (+{} HP)", i, heal),
                Item::Sword { damage } => format!("[{}] 🗡️ Espada (+{} ATK)", i, damage),
                Item::Shield { defense } => format!("[{}] 🛡️ Escudo (+{} DEF)", i, defense),
                Item::Key { door_id } => format!("[{}] 🔑 Chave ({})", i, door_id),
            };
            inv.push_str(&format!("  {}\n", item_str));
        }
        
        inv
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_dungeon_manager_creation() {
        let dm = DungeonManager::new("Hero".to_string());
        assert_eq!(dm.player.name, "Hero");
        assert!(dm.current_monster.is_none());
        assert!(!dm.game_log.is_empty());
    }

    #[test]
    fn test_player_movement() {
        let mut dm = DungeonManager::new("Hero".to_string());
        dm.player.position = Position { x: 5, y: 5 };
        
        let event = dm.move_player(Direction::Right).unwrap();
        assert_eq!(dm.player.position, Position { x: 6, y: 5 });
        
        // Testa movimento para parede
        dm.player.position = Position { x: 1, y: 0 };
        let event = dm.move_player(Direction::Up).unwrap();
        assert!(matches!(event, DungeonEvent::WallHit));
    }

    #[test]
    fn test_combat_encounter() {
        let mut dm = DungeonManager::new("Hero".to_string());
        
        // Coloca um monstro em uma posição específica
        let monster_pos = Position { x: 2, y: 2 };
        dm.map.monsters.push((monster_pos, Monster::new("Test Goblin".to_string(), 1)));
        dm.map.cells[2][2] = CellType::Monster;
        
        // Move para a posição do monstro
        dm.player.position = Position { x: 2, y: 1 };
        let event = dm.move_player(Direction::Down).unwrap();
        
        assert!(matches!(event, DungeonEvent::MonsterEncountered(_)));
        assert!(dm.current_monster.is_some());
        assert_eq!(dm.player.state, PlayerState::InCombat);
    }

    #[test]
    fn test_item_pickup() {
        let mut dm = DungeonManager::new("Hero".to_string());
        
        // Coloca um item em uma posição
        let item_pos = Position { x: 3, y: 3 };
        dm.map.items.push((item_pos, Item::HealthPotion { heal: 30 }));
        
        // Move para pegar o item
        dm.player.position = Position { x: 3, y: 2 };
        dm.move_player(Direction::Down).unwrap();
        
        assert_eq!(dm.player.inventory.len(), 1);
        assert!(matches!(&dm.player.inventory[0], Item::HealthPotion { heal: 30 }));
    }

    #[rstest]
    #[case(0, 50, 100)]  // Usa poção com vida cheia
    #[case(0, 30, 80)]   // Usa poção com vida parcial
    fn test_use_health_potion(#[case] index: usize, #[case] heal: i32, #[case] expected_health: i32) {
        let mut dm = DungeonManager::new("Hero".to_string());
        dm.player.health = expected_health - heal;
        dm.player.inventory.push(Item::HealthPotion { heal });
        
        let result = dm.use_item(index);
        assert!(result.is_ok());
        assert_eq!(dm.player.health, expected_health);
        assert!(dm.player.inventory.is_empty());
    }

    #[test]
    fn test_use_equipment() {
        let mut dm = DungeonManager::new("Hero".to_string());
        let initial_attack = dm.player.attack;
        let initial_defense = dm.player.defense;
        
        dm.player.inventory.push(Item::Sword { damage: 5 });
        dm.player.inventory.push(Item::Shield { defense: 3 });
        
        dm.use_item(0).unwrap(); // Usa espada
        assert_eq!(dm.player.attack, initial_attack + 5);
        
        dm.use_item(0).unwrap(); // Usa escudo
        assert_eq!(dm.player.defense, initial_defense + 3);
    }

    #[test]
    fn test_render_map() {
        let dm = DungeonManager::new("Hero".to_string());
        let map_str = dm.render_map();
        
        assert!(map_str.contains("🤺")); // Jogador
        assert!(map_str.contains("█"));  // Paredes
        assert!(map_str.contains("🏁")); // Saída
    }

    #[test]
    fn test_victory_condition() {
        let mut dm = DungeonManager::new("Hero".to_string());
        
        // Move para perto da saída
        dm.player.position = Position { x: 7, y: 8 };
        dm.map.cells[8][8] = CellType::Exit;
        
        let event = dm.move_player(Direction::Right).unwrap();
        assert!(matches!(event, DungeonEvent::ExitReached));
        assert_eq!(dm.player.state, PlayerState::Victory);
    }
}
