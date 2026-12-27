mod poker;
mod sim;
mod ev;
mod ocr;

use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("simulate") => {
            let runs = args.get(2).and_then(|s| s.parse::<u64>().ok()).unwrap_or(1_000_000);
            let players = args.get(3).and_then(|s| s.parse::<usize>().ok()).unwrap_or(4);
            if !(2..=6).contains(&players) {
                eprintln!("Количество игроков должно быть от 2 до 6");
                process::exit(2);
            }
            sim::run(runs, players);
        }
        Some("equity") => {
            let hero = args.get(2).and_then(|s| poker::parse_card_pair(s));
            if let Some(hero) = hero {
                let players = args.get(3).and_then(|s| s.parse::<usize>().ok()).unwrap_or(2);
                if !(2..=6).contains(&players) {
                    eprintln!("Укажите от 2 до 6 игроков"); process::exit(2);
                }
                let board = args.get(4).map(|s| poker::parse_cards(s)).unwrap_or_default();
                match board {
                    Some(board) if board.len() <= 5 && poker::cards_unique(&hero, &board) => {
                        let result = poker::estimate_equity(hero, board, players, 200_000);
                        println!("Эквити (с долей банка при ничьих): {:.2}% | чистые победы: {:.2}% | ничьи: {:.2}% | выборка: {}", result.equity*100.0, result.win*100.0, result.tie*100.0, result.samples);
                    }
                    _ => { eprintln!("Некорректный борд или повторяющиеся карты"); process::exit(2); }
                }
            } else {
                eprintln!("Формат карт: AsKh (ранг 2-9,T,J,Q,K,A; масть s,h,d,c)"); process::exit(2);
            }
        }
        _ => {
            println!("Majestic Poker Assistant 0.1.0 — аналитическое ядро");
            println!("Команды:");
            println!("  majestic_poker_assistant equity AsKh 4 [QhTd4c]");
            println!("  majestic_poker_assistant simulate 1000000 4");
            println!("OCR/оверлей: каркас интерфейса; адаптация распознавания требует скриншота стола.");
        }
    }
}
