#[derive(Debug)]
pub struct Decision { pub pot_odds:f64, pub ev_call:f64, pub action:&'static str }
/// pot_before_call excludes our call; equity is share of final pot on average.
pub fn evaluate_call(pot_before_call:f64, call:f64, equity:f64) -> Decision {
    let final_pot=pot_before_call+call;
    let ev_call=equity*final_pot-call;
    let pot_odds=if final_pot>0.0 {call/final_pot} else {1.0};
    Decision{pot_odds,ev_call,action:if ev_call>0.0{"CALL"}else{"FOLD"}}
}
#[cfg(test)] mod tests {use super::*;#[test]fn positive_call(){assert_eq!(evaluate_call(100.0,25.0,0.5).action,"CALL");}}
