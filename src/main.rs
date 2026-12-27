mod poker;
mod sim;
mod ev;
mod ocr;

use eframe::egui;
use screenshots::Screen;
use std::env;
use std::process;

struct PokerApp {
    hero: String,
    board: String,
    players: String,
    result: String,
    capture_status: String,
}

impl Default for PokerApp {
    fn default() -> Self {
        Self {
            hero: "AsKh".to_string(),
            board: "QhTd4c".to_string(),
            players: "4".to_string(),
            result: "Введите карты и нажмите «Рассчитать эквити».".to_string(),
            capture_status: "Захват экрана ещё не выполнялся.".to_string(),
        }
    }
}

impl eframe::App for PokerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("MAJESTIC POKER ASSISTANT");
            ui.label("Покерный аналитический помощник");
            ui.separator();

            ui.label("Карты героя (например, AsKh):");
            ui.text_edit_singleline(&mut self.hero);

            ui.label("Общие карты (например, QhTd4c):");
            ui.text_edit_singleline(&mut self.board);

            ui.label("Всего игроков за столом (2–6):");
            ui.text_edit_singleline(&mut self.players);

            ui.add_space(12.0);

            if ui.button("Рассчитать эквити").clicked() {
                let hero = poker::parse_card_pair(&self.hero);
                let board = poker::parse_cards(&self.board);
                let players = self.players.parse::<usize>().ok();

                self.result = match (hero, board, players) {
                    (Some(hero), Some(board), Some(players))
                        if (2..=6).contains(&players)
                            && board.len() <= 5
                            && poker::cards_unique(&hero, &board) =>
                    {
                        let result =
                            poker::estimate_equity(hero, board, players, 200_000);

                        format!(
                            "Эквити: {:.2}%\nПобеды: {:.2}%\nНичьи: {:.2}%\nВыборка: {} раздач",
                            result.equity * 100.0,
                            result.win * 100.0,
                            result.tie * 100.0,
                            result.samples
                        )
                    }
                    _ => "Ошибка: проверьте карты и количество игроков.".to_string(),
                };
            }

            ui.separator();
            ui.heading("Результат");
            ui.label(&self.result);

            ui.separator();
            ui.heading("Захват экрана");

            if ui.button("Захватить экран").clicked() {
                self.capture_status = match Screen::all() {
                    Ok(screens) => {
                        match screens.first() {
                            Some(screen) => {
                                match screen.capture() {
                                    Ok(image) => {
                                        let width = image.width();
                                        let height = image.height();

                                        let path = std::env::var("USERPROFILE")
                                            .map(|p| format!("{}\\Pictures\\MajesticPokerCapture.png", p))
                                            .unwrap_or_else(|_| "MajesticPokerCapture.png".to_string());

                                        match image.save(&path) {
                                            Ok(_) => format!(
                                                "Снимок сохранён: {}\nРазрешение: {} × {}",
                                                path, width, height
                                            ),
                                            Err(error) => format!(
                                                "Ошибка сохранения снимка: {}",
                                                error
                                            ),
                                        }
                                            Ok(_) => format!(
                                                "Снимок сохранён: MajesticPokerCapture.png\nРазрешение: {} × {}",
                                                width, height
                                            ),
                                            Err(error) => format!(
                                                "Ошибка сохранения снимка: {}",
                                                error
                                            ),
                                        }
                                    }
                                    Err(error) => format!(
                                        "Ошибка захвата экрана: {}",
                                        error
                                    ),
                                }
                            }
                            None => "Экран не найден.".to_string(),
                        }
                    }
                    Err(error) => format!(
                        "Не удалось получить список экранов: {}",
                        error
                    ),
                };
            }

            ui.label(&self.capture_status);
            ui.add_space(12.0);
            ui.label("OCR и распознавание карт будут добавлены следующим этапом.");
        });
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("simulate") => {
            let runs = args.get(2)
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(1_000_000);
            let players = args.get(3)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(4);

            if !(2..=6).contains(&players) {
                eprintln!("Количество игроков должно быть от 2 до 6");
                process::exit(2);
            }

            sim::run(runs, players);
        }

        Some("equity") => {
            let hero = args.get(2).and_then(|s| poker::parse_card_pair(s));

            if let Some(hero) = hero {
                let players = args.get(3)
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(2);

                if !(2..=6).contains(&players) {
                    eprintln!("Укажите от 2 до 6 игроков");
                    process::exit(2);
                }

                let board = args.get(4)
                    .map(|s| poker::parse_cards(s))
                    .unwrap_or_default();

                match board {
                    Some(board)
                        if board.len() <= 5
                            && poker::cards_unique(&hero, &board) =>
                    {
                        let result =
                            poker::estimate_equity(hero, board, players, 200_000);

                        println!(
                            "Эквити: {:.2}% | Победы: {:.2}% | Ничьи: {:.2}%",
                            result.equity * 100.0,
                            result.win * 100.0,
                            result.tie * 100.0
                        );
                    }
                    _ => {
                        eprintln!("Некорректный борд или повторяющиеся карты");
                        process::exit(2);
                    }
                }
            } else {
                eprintln!("Формат карт: AsKh");
                process::exit(2);
            }
        }

        _ => {
            let options = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([560.0, 650.0])
                    .with_min_inner_size([420.0, 400.0]),
                ..Default::default()
            };

            if let Err(error) = eframe::run_native(
                "Majestic Poker Assistant",
                options,
                Box::new(|_cc| Ok(Box::new(PokerApp::default()))),
            ) {
                eprintln!("Ошибка запуска окна: {error}");
            }
        }
    }
}
