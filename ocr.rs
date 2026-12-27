//! OCR integration boundary. No screen capture or OCR is performed in this MVP.
//! Next adapter: Windows Graphics Capture + OCR engine, calibrated to a user-provided table screenshot.
#[derive(Debug, Default, Clone)]
pub struct TableState {
    pub hero_cards: Option<[String;2]>,
    pub community_cards: Vec<String>,
    pub pot: Option<u64>,
    pub call_amount: Option<u64>,
    pub active_players: Option<u8>,
    pub confidence: f32,
}
impl TableState {
    pub fn is_actionable(&self) -> bool {
        self.confidence >= 0.98 && self.hero_cards.is_some() && self.active_players.map(|n| (2..=6).contains(&n)).unwrap_or(false)
    }
}
