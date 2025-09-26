/// Modelos de dados serializáveis para comunicação cliente-servidor
use serde::{Deserialize, Serialize};
use std::fmt;

/// Representa um jogador no jogo
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub health: i32,
    pub max_health: i32,
    pub attack: i32,
    pub defense: i32,
    pub position: Position,
    pub inventory: Vec<Item>,
    pub state: PlayerState,
}

/// Estados possíveis do jogador (Padrão State)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PlayerState {
    Idle,
    InCombat,
    Dead,
    Victory,
}

/// Posição no mapa da dungeon
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

/// Representa um monstro
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Monster {
    pub id: String,
    pub name: String,
    pub health: i32,
    pub max_health: i32,
    pub attack: i32,
    pub defense: i32,
    pub ascii_art: String,
}

/// Itens que podem ser coletados
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Item {
    HealthPotion { heal: i32 },
    Sword { damage: i32 },
    Shield { defense: i32 },
    Key { door_id: String },
}

/// Tipos de células no mapa
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CellType {
    Empty,
    Wall,
    Door,
    Chest,
    Monster,
    Exit,
    Player,
}

/// Mensagens do cliente para o servidor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientMessage {
    Connect { player_name: String },
    Move { direction: Direction },
    Attack { target_id: String },
    UseItem { item_index: usize },
    Disconnect,
}

/// Direções de movimento
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// Respostas do servidor para o cliente
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMessage {
    Welcome { player_id: String, map: DungeonMap },
    StateUpdate { player: Player, map: DungeonMap },
    CombatResult { damage_dealt: i32, damage_taken: i32, enemy_health: i32 },
    ItemFound { item: Item },
    GameOver { victory: bool, message: String },
    Error { message: String },
    Log { message: String },
}

/// Mapa da dungeon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DungeonMap {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<CellType>>,
    pub monsters: Vec<(Position, Monster)>,
    pub items: Vec<(Position, Item)>,
}

// Implementações

impl Player {
    /// Cria um novo jogador
    pub fn new(name: String) -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let id = format!("player_{}", 
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis()
        );
        
        Player {
            id,
            name,
            health: 100,
            max_health: 100,
            attack: 10,
            defense: 5,
            position: Position { x: 1, y: 1 },
            inventory: Vec::new(),
            state: PlayerState::Idle,
        }
    }

    /// Aplica dano ao jogador
    pub fn take_damage(&mut self, damage: i32) {
        let actual_damage = (damage - self.defense).max(1);
        self.health = (self.health - actual_damage).max(0);
        
        if self.health == 0 {
            self.state = PlayerState::Dead;
        }
    }

    /// Cura o jogador
    pub fn heal(&mut self, amount: i32) {
        self.health = (self.health + amount).min(self.max_health);
    }

    /// Move o jogador em uma direção
    pub fn move_to(&mut self, direction: Direction) -> Position {
        let mut new_pos = self.position;
        
        match direction {
            Direction::Up => new_pos.y = new_pos.y.saturating_sub(1),
            Direction::Down => new_pos.y = new_pos.y.saturating_add(1),
            Direction::Left => new_pos.x = new_pos.x.saturating_sub(1),
            Direction::Right => new_pos.x = new_pos.x.saturating_add(1),
        }
        
        new_pos
    }
}

impl Monster {
    /// Cria um novo monstro
    pub fn new(name: String, level: i32) -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let id = format!("monster_{}", 
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis()
        );
        
        let ascii_art = match name.as_str() {
            "Goblin" => "👺",
            "Skeleton" => "💀",
            "Dragon" => "🐉",
            _ => "👾",
        }.to_string();
        
        Monster {
            id,
            name,
            health: 50 + (level * 10),
            max_health: 50 + (level * 10),
            attack: 5 + (level * 2),
            defense: 2 + level,
            ascii_art,
        }
    }

    /// Aplica dano ao monstro
    pub fn take_damage(&mut self, damage: i32) {
        let actual_damage = (damage - self.defense).max(1);
        self.health = (self.health - actual_damage).max(0);
    }

    /// Verifica se o monstro está morto
    pub fn is_dead(&self) -> bool {
        self.health <= 0
    }
}

impl DungeonMap {
    /// Cria um novo mapa vazio
    pub fn new() -> Self {
        DungeonMap {
            width: 10,
            height: 10,
            cells: vec![vec![CellType::Empty; 10]; 10],
            monsters: Vec::new(),
            items: Vec::new(),
        }
    }

    /// Cria um mapa de exemplo hardcoded
    pub fn create_sample_dungeon() -> Self {
        let mut map = DungeonMap::new();
        
        // Define as paredes (bordas)
        for x in 0..map.width {
            map.cells[0][x] = CellType::Wall;
            map.cells[map.height - 1][x] = CellType::Wall;
        }
        for y in 0..map.height {
            map.cells[y][0] = CellType::Wall;
            map.cells[y][map.width - 1] = CellType::Wall;
        }
        
        // Adiciona algumas paredes internas
        map.cells[3][3] = CellType::Wall;
        map.cells[3][4] = CellType::Wall;
        map.cells[3][5] = CellType::Wall;
        
        // Adiciona porta e saída
        map.cells[3][6] = CellType::Door;
        map.cells[8][8] = CellType::Exit;
        
        // Adiciona baú
        map.cells[2][7] = CellType::Chest;
        
        // Adiciona monstros
        map.monsters.push((
            Position { x: 5, y: 5 },
            Monster::new("Goblin".to_string(), 1)
        ));
        map.monsters.push((
            Position { x: 7, y: 7 },
            Monster::new("Skeleton".to_string(), 2)
        ));
        
        // Adiciona itens
        map.items.push((
            Position { x: 2, y: 7 },
            Item::HealthPotion { heal: 30 }
        ));
        map.items.push((
            Position { x: 4, y: 2 },
            Item::Sword { damage: 5 }
        ));
        
        // Marca posições dos monstros no mapa
        for (pos, _) in &map.monsters {
            map.cells[pos.y][pos.x] = CellType::Monster;
        }
        
        map
    }

    /// Verifica se uma posição é válida para movimento
    pub fn is_walkable(&self, pos: Position) -> bool {
        if pos.x >= self.width || pos.y >= self.height {
            return false;
        }
        
        matches!(
            self.cells[pos.y][pos.x],
            CellType::Empty | CellType::Door | CellType::Exit | CellType::Chest
        )
    }

    /// Obtém o tipo de célula em uma posição
    pub fn get_cell(&self, pos: Position) -> Option<CellType> {
        if pos.x < self.width && pos.y < self.height {
            Some(self.cells[pos.y][pos.x])
        } else {
            None
        }
    }
}

impl fmt::Display for CellType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self {
            CellType::Empty => "·",
            CellType::Wall => "█",
            CellType::Door => "🚪",
            CellType::Chest => "📦",
            CellType::Monster => "👾",
            CellType::Exit => "🏁",
            CellType::Player => "🤺",
        };
        write!(f, "{}", symbol)
    }
}

impl Default for DungeonMap {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use test_case::test_case;

    #[test]
    fn test_player_creation() {
        let player = Player::new("Hero".to_string());
        assert_eq!(player.name, "Hero");
        assert_eq!(player.health, 100);
        assert_eq!(player.max_health, 100);
        assert_eq!(player.state, PlayerState::Idle);
    }

    #[test]
    fn test_player_take_damage() {
        let mut player = Player::new("Hero".to_string());
        player.take_damage(20);
        assert_eq!(player.health, 85); // 20 - 5 defense = 15 damage
        
        player.health = 10;
        player.take_damage(100);
        assert_eq!(player.health, 0);
        assert_eq!(player.state, PlayerState::Dead);
    }

    #[test]
    fn test_player_heal() {
        let mut player = Player::new("Hero".to_string());
        player.health = 50;
        player.heal(30);
        assert_eq!(player.health, 80);
        
        player.heal(50);
        assert_eq!(player.health, 100); // Should not exceed max_health
    }

    #[test_case(Direction::Up, Position { x: 5, y: 4 })]
    #[test_case(Direction::Down, Position { x: 5, y: 6 })]
    #[test_case(Direction::Left, Position { x: 4, y: 5 })]
    #[test_case(Direction::Right, Position { x: 6, y: 5 })]
    fn test_player_movement(direction: Direction, expected: Position) {
        let mut player = Player::new("Hero".to_string());
        player.position = Position { x: 5, y: 5 };
        let new_pos = player.move_to(direction);
        assert_eq!(new_pos, expected);
    }

    #[test]
    fn test_monster_creation() {
        let monster = Monster::new("Goblin".to_string(), 1);
        assert_eq!(monster.name, "Goblin");
        assert_eq!(monster.health, 60); // 50 + (1 * 10)
        assert_eq!(monster.attack, 7);  // 5 + (1 * 2)
    }

    #[rstest]
    #[case(Position { x: 1, y: 1 }, true)]   // Empty space
    #[case(Position { x: 0, y: 0 }, false)]  // Wall
    #[case(Position { x: 10, y: 10 }, false)] // Out of bounds
    fn test_dungeon_walkable(#[case] pos: Position, #[case] expected: bool) {
        let map = DungeonMap::create_sample_dungeon();
        assert_eq!(map.is_walkable(pos), expected);
    }

    #[test]
    fn test_serialization() {
        let player = Player::new("Test".to_string());
        let json = serde_json::to_string(&player).unwrap();
        let deserialized: Player = serde_json::from_str(&json).unwrap();
        assert_eq!(player.name, deserialized.name);
        assert_eq!(player.health, deserialized.health);
    }
}
