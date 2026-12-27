use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use crate::poker::{Card,best_of_seven};

pub fn run(runs:u64, players:usize) {
    let mut rng=ChaCha8Rng::seed_from_u64(0x100_000_000);
    let mut net=0.0f64; let mut wins=0u64; let mut ties=0u64;
    for _ in 0..runs {
        let mut deck:Vec<Card>=(0..4).flat_map(|s|(2..=14).map(move|r|Card{rank:r,suit:s})).collect();
        for i in (1..deck.len()).rev(){let j=rng.gen_range(0..=i);deck.swap(i,j)}
        let board=&deck[players*2..players*2+5];
        let mut scores=Vec::with_capacity(players);
        for p in 0..players {let mut h=vec![deck[p*2],deck[p*2+1]];h.extend(board.iter().copied());scores.push(best_of_seven(&h));}
        let best=*scores.iter().max().unwrap();let winners=scores.iter().filter(|s|**s==best).count();
        if scores[0]==best {if winners==1{wins+=1}else{ties+=1}}
        // Equal-contribution showdown model: Hero receives 1/N share on a tie.
        net += if scores[0]==best {players as f64/winners as f64 - 1.0} else {-1.0};
    }
    println!("Симуляций: {runs}");println!("Игроков: {players}");
    println!("Победы героя: {:.3}%",wins as f64/runs as f64*100.0);
    println!("Разделённые банки: {:.3}%",ties as f64/runs as f64*100.0);
    println!("Средний результат: {:.6} условных бай-инов/раздачу",net/runs as f64);
    println!("Модель: случайные равновероятные руки, все игроки доходят до шоудауна, одинаковый вклад.");
}
