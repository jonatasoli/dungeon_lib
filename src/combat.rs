/// Sistema de combate para o RPG
use crate::models::{Player, Monster};
use log::info;
use serde::{Deserialize, Serialize};

/// Resultado de uma rodada de combate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatResult {
    pub player_damage: i32,
    pub monster_damage: i32,
    pub player_health: i32,
    pub monster_health: i32,
    pub combat_log: Vec<String>,
    pub combat_ended: bool,
    pub player_won: bool,
}

/// Sistema de combate
pub struct CombatSystem;

impl CombatSystem {
    /// Executa uma rodada de combate entre jogador e monstro
    pub fn execute_round(player: &mut Player, monster: &mut Monster) -> CombatResult {
        let mut log = Vec::new();
        
        // Jogador ataca primeiro
        let player_damage = Self::calculate_damage(player.attack, monster.defense);
        monster.take_damage(player_damage);
        
        log.push(format!(
            "🗡️ {} ataca {} causando {} de dano!",
            player.name, monster.name, player_damage
        ));
        info!("Player attacks: {} damage", player_damage);
        
        let mut monster_damage = 0;
        
        // Monstro contra-ataca se ainda estiver vivo
        if !monster.is_dead() {
            monster_damage = Self::calculate_damage(monster.attack, player.defense);
            player.take_damage(monster_damage);
            
            log.push(format!(
                "👾 {} contra-ataca causando {} de dano!",
                monster.name, monster_damage
            ));
            info!("Monster counter-attacks: {} damage", monster_damage);
        } else {
            log.push(format!("💀 {} foi derrotado!", monster.name));
            info!("Monster defeated: {}", monster.name);
        }
        
        let combat_ended = monster.is_dead() || player.health <= 0;
        let player_won = monster.is_dead() && player.health > 0;
        
        if player.health <= 0 {
            log.push("☠️ Você foi derrotado!".to_string());
            info!("Player defeated");
        }
        
        CombatResult {
            player_damage,
            monster_damage,
            player_health: player.health,
            monster_health: monster.health,
            combat_log: log,
            combat_ended,
            player_won,
        }
    }
    
    /// Calcula o dano considerando a defesa
    fn calculate_damage(attack: i32, defense: i32) -> i32 {
        // Simples cálculo: ataque - defesa, mínimo 1
        (attack - defense).max(1)
    }
    
    /// Simula um combate completo (para testes)
    pub fn simulate_combat(player: &mut Player, monster: &mut Monster) -> Vec<CombatResult> {
        let mut results = Vec::new();
        
        while player.health > 0 && !monster.is_dead() {
            let result = Self::execute_round(player, monster);
            let ended = result.combat_ended;
            results.push(result);
            
            if ended {
                break;
            }
        }
        
        results
    }
}

/// Parser para comandos de combate
pub struct CombatParser;

impl CombatParser {
    /// Parse de comando de combate do texto
    pub fn parse_command(input: &str) -> Option<CombatCommand> {
        let input = input.trim().to_lowercase();
        
        if input.starts_with("atacar") || input.starts_with("attack") {
            Some(CombatCommand::Attack)
        } else if input.starts_with("fugir") || input.starts_with("flee") {
            Some(CombatCommand::Flee)
        } else if input.starts_with("usar") || input.starts_with("use") {
            // Extrai o índice do item se fornecido
            let parts: Vec<&str> = input.split_whitespace().collect();
            if parts.len() > 1 {
                if let Ok(index) = parts[1].parse::<usize>() {
                    Some(CombatCommand::UseItem(index))
                } else {
                    Some(CombatCommand::UseItem(0))
                }
            } else {
                Some(CombatCommand::UseItem(0))
            }
        } else {
            None
        }
    }
}

/// Comandos disponíveis durante o combate
#[derive(Debug, Clone, PartialEq)]
pub enum CombatCommand {
    Attack,
    Flee,
    UseItem(usize),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Player, Monster};

    #[test]
    fn test_combat_damage_calculation() {
        let damage = CombatSystem::calculate_damage(10, 5);
        assert_eq!(damage, 5);
        
        let damage = CombatSystem::calculate_damage(5, 10);
        assert_eq!(damage, 1); // Minimum damage
    }

    #[test]
    fn test_combat_round() {
        let mut player = Player::new("Hero".to_string());
        let mut monster = Monster::new("Goblin".to_string(), 1);
        
        let initial_monster_health = monster.health;
        let initial_player_health = player.health;
        
        let result = CombatSystem::execute_round(&mut player, &mut monster);
        
        assert!(result.player_damage > 0);
        assert!(monster.health < initial_monster_health);
        
        if !monster.is_dead() {
            assert!(result.monster_damage > 0);
            assert!(player.health < initial_player_health);
        }
        
        assert!(!result.combat_log.is_empty());
    }

    #[test]
    fn test_combat_until_end() {
        let mut player = Player::new("Hero".to_string());
        player.attack = 50; // Alto ataque para garantir vitória
        
        let mut monster = Monster::new("Weak Goblin".to_string(), 1);
        monster.health = 20; // Pouca vida
        
        let results = CombatSystem::simulate_combat(&mut player, &mut monster);
        
        assert!(!results.is_empty());
        let last_result = results.last().unwrap();
        assert!(last_result.combat_ended);
        assert!(last_result.player_won);
        assert!(monster.is_dead());
    }

    #[test]
    fn test_combat_parser() {
        assert_eq!(
            CombatParser::parse_command("atacar"),
            Some(CombatCommand::Attack)
        );
        
        assert_eq!(
            CombatParser::parse_command("ATTACK"),
            Some(CombatCommand::Attack)
        );
        
        assert_eq!(
            CombatParser::parse_command("fugir"),
            Some(CombatCommand::Flee)
        );
        
        assert_eq!(
            CombatParser::parse_command("usar 2"),
            Some(CombatCommand::UseItem(2))
        );
        
        assert_eq!(
            CombatParser::parse_command("usar"),
            Some(CombatCommand::UseItem(0))
        );
        
        assert_eq!(
            CombatParser::parse_command("invalid"),
            None
        );
    }
}
