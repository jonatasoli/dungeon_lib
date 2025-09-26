/// Parser para comandos do jogo
use crate::models::Direction;
use log::debug;

/// Parser de comandos de texto
pub struct CommandParser;

/// Comandos disponíveis no jogo
#[derive(Debug, Clone, PartialEq)]
pub enum GameCommand {
    Move(Direction),
    Attack,
    UseItem(usize),
    ShowInventory,
    ShowMap,
    ShowStatus,
    Help,
    Quit,
}

impl CommandParser {
    /// Parse de um comando de texto
    pub fn parse(input: &str) -> Result<GameCommand, String> {
        let input = input.trim().to_lowercase();
        let parts: Vec<&str> = input.split_whitespace().collect();
        
        if parts.is_empty() {
            return Err("Comando vazio".to_string());
        }
        
        debug!("Parsing command: {}", input);
        
        match parts[0] {
            // Comandos de movimento
            "mover" | "move" | "ir" | "go" => {
                if parts.len() < 2 {
                    return Err("Direção não especificada. Use: mover [norte|sul|leste|oeste]".to_string());
                }
                
                match parts[1] {
                    "norte" | "north" | "n" | "cima" | "up" => Ok(GameCommand::Move(Direction::Up)),
                    "sul" | "south" | "s" | "baixo" | "down" => Ok(GameCommand::Move(Direction::Down)),
                    "leste" | "east" | "e" | "direita" | "right" => Ok(GameCommand::Move(Direction::Right)),
                    "oeste" | "west" | "w" | "esquerda" | "left" => Ok(GameCommand::Move(Direction::Left)),
                    _ => Err(format!("Direção inválida: {}", parts[1]))
                }
            }
            
            // Atalhos para movimento
            "n" | "norte" => Ok(GameCommand::Move(Direction::Up)),
            "s" | "sul" => Ok(GameCommand::Move(Direction::Down)),
            "l" | "leste" => Ok(GameCommand::Move(Direction::Right)),
            "o" | "oeste" => Ok(GameCommand::Move(Direction::Left)),
            
            // Comandos de combate
            "atacar" | "attack" | "lutar" | "fight" => Ok(GameCommand::Attack),
            
            // Comandos de item
            "usar" | "use" => {
                if parts.len() < 2 {
                    Ok(GameCommand::UseItem(0))
                } else {
                    match parts[1].parse::<usize>() {
                        Ok(index) => Ok(GameCommand::UseItem(index)),
                        Err(_) => Err(format!("Índice inválido: {}", parts[1]))
                    }
                }
            }
            
            // Comandos de informação
            "inventario" | "inventory" | "inv" | "i" => Ok(GameCommand::ShowInventory),
            "mapa" | "map" | "m" => Ok(GameCommand::ShowMap),
            "status" | "stats" | "vida" | "hp" => Ok(GameCommand::ShowStatus),
            
            // Comandos do sistema
            "ajuda" | "help" | "h" | "?" => Ok(GameCommand::Help),
            "sair" | "quit" | "exit" | "q" => Ok(GameCommand::Quit),
            
            _ => Err(format!("Comando desconhecido: {}. Digite 'ajuda' para ver os comandos.", parts[0]))
        }
    }
    
    /// Retorna texto de ajuda com todos os comandos
    pub fn get_help_text() -> String {
        r#"
🎮 COMANDOS DISPONÍVEIS:

📍 MOVIMENTO:
  • mover [direção] - Move o personagem (norte/sul/leste/oeste)
  • n/s/l/o - Atalhos para movimento rápido
  
⚔️ COMBATE:
  • atacar - Ataca o monstro atual
  • usar [índice] - Usa um item do inventário
  
📊 INFORMAÇÃO:
  • inventario (i) - Mostra seus itens
  • mapa (m) - Mostra o mapa da dungeon
  • status - Mostra HP e estatísticas
  
💡 SISTEMA:
  • ajuda (h) - Mostra esta mensagem
  • sair (q) - Sai do jogo

🎯 DICAS:
  • Use poções quando seu HP estiver baixo
  • Equipe espadas e escudos para ficar mais forte
  • Encontre a saída (🏁) para vencer!
"#.to_string()
    }
    
    /// Parse de múltiplos comandos separados por ';'
    pub fn parse_multiple(input: &str) -> Vec<Result<GameCommand, String>> {
        input.split(';')
            .map(|cmd| Self::parse(cmd.trim()))
            .filter(|result| {
                // Ignora comandos vazios
                !matches!(result, Err(msg) if msg == "Comando vazio")
            })
            .collect()
    }
}

/// Parser para respostas sim/não
pub struct ConfirmationParser;

impl ConfirmationParser {
    /// Parse de confirmação sim/não
    pub fn parse(input: &str) -> Option<bool> {
        let input = input.trim().to_lowercase();
        
        match input.as_str() {
            "sim" | "yes" | "y" | "s" | "ok" => Some(true),
            "não" | "nao" | "no" | "n" => Some(false),
            _ => None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case("mover norte", GameCommand::Move(Direction::Up))]
    #[test_case("move south", GameCommand::Move(Direction::Down))]
    #[test_case("n", GameCommand::Move(Direction::Up))]
    #[test_case("atacar", GameCommand::Attack)]
    #[test_case("inventario", GameCommand::ShowInventory)]
    #[test_case("i", GameCommand::ShowInventory)]
    #[test_case("ajuda", GameCommand::Help)]
    fn test_parse_valid_commands(input: &str, expected: GameCommand) {
        let result = CommandParser::parse(input);
        assert_eq!(result, Ok(expected));
    }

    #[test]
    fn test_parse_use_item() {
        assert_eq!(
            CommandParser::parse("usar 0"),
            Ok(GameCommand::UseItem(0))
        );
        
        assert_eq!(
            CommandParser::parse("usar 5"),
            Ok(GameCommand::UseItem(5))
        );
        
        assert_eq!(
            CommandParser::parse("usar"),
            Ok(GameCommand::UseItem(0))
        );
    }

    #[test]
    fn test_parse_invalid_commands() {
        assert!(CommandParser::parse("comando_invalido").is_err());
        assert!(CommandParser::parse("mover diagonal").is_err());
        assert!(CommandParser::parse("usar abc").is_err());
        assert!(CommandParser::parse("").is_err());
    }

    #[test]
    fn test_parse_multiple_commands() {
        let commands = CommandParser::parse_multiple("n; atacar; usar 0");
        assert_eq!(commands.len(), 3);
        assert!(commands[0].is_ok());
        assert!(commands[1].is_ok());
        assert!(commands[2].is_ok());
    }

    #[test]
    fn test_confirmation_parser() {
        assert_eq!(ConfirmationParser::parse("sim"), Some(true));
        assert_eq!(ConfirmationParser::parse("YES"), Some(true));
        assert_eq!(ConfirmationParser::parse("não"), Some(false));
        assert_eq!(ConfirmationParser::parse("n"), Some(false));
        assert_eq!(ConfirmationParser::parse("talvez"), None);
    }

    #[test]
    fn test_help_text() {
        let help = CommandParser::get_help_text();
        assert!(help.contains("COMANDOS"));
        assert!(help.contains("mover"));
        assert!(help.contains("atacar"));
        assert!(help.contains("inventario"));
    }
}
