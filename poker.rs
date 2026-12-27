use rand::{seq::SliceRandom, Rng};
use rand_chacha::ChaCha8Rng;
use rand::SeedableRng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card { pub rank: u8, pub suit: u8 }

pub fn parse_cards(s: &str) -> Option<Vec<Card>> {
    if s.len() % 2 != 0 { return None; }
    s.as_bytes().chunks_exact(2).map(|p| {
        let r = match p[0] as char { '2'..='9' => p[0]-b'0', 'T'| 't'=>10, 'J'|'j'=>11, 'Q'|'q'=>12, 'K'|'k'=>13, 'A'|'a'=>14, _=>return None };
        let suit = match (p[1] as char).to_ascii_lowercase() { 's'=>0,'h'=>1,'d'=>2,'c'=>3,_=>return None };
        Some(Card{rank:r,suit})
    }).collect()
}
pub fn parse_card_pair(s: &str) -> Option<[Card;2]> { let v=parse_cards(s)?; if v.len()!=2{return None} Some([v[0],v[1]]) }
pub fn cards_unique(a:&[Card],b:&[Card])->bool { let mut seen=[false;52]; for c in a.iter().chain(b) { let i=(c.suit as usize)*13+(c.rank as usize-2); if seen[i]{return false} seen[i]=true; } true }

// Strength is lexicographically encoded: category, then five kickers.
pub fn score_five(cards:&[Card;5])->[u8;6] {
    let mut ranks:Vec<u8>=cards.iter().map(|c|c.rank).collect(); ranks.sort_unstable_by(|a,b|b.cmp(a));
    let flush=cards.iter().all(|c|c.suit==cards[0].suit);
    let mut unique=ranks.clone(); unique.dedup();
    let straight_high=if unique.len()==5 && unique[0]-unique[4]==4 {Some(unique[0])} else if unique==vec![14,5,4,3,2] {Some(5)} else {None};
    let mut counts:Vec<(u8,u8)>=Vec::new();
    for r in &ranks { if let Some(x)=counts.iter_mut().find(|x|x.0==*r){x.1+=1}else{counts.push((*r,1))} }
    counts.sort_unstable_by(|a,b|b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
    let mut out=[0u8;6];
    if flush && straight_high.is_some(){out[0]=8;out[1]=straight_high.unwrap();return out}
    if counts[0].1==4 {out[0]=7;out[1]=counts[0].0;out[2]=counts[1].0;return out}
    if counts[0].1==3 && counts[1].1==2 {out[0]=6;out[1]=counts[0].0;out[2]=counts[1].0;return out}
    if flush {out[0]=5;out[1..].copy_from_slice(&ranks);return out}
    if let Some(h)=straight_high {out[0]=4;out[1]=h;return out}
    if counts[0].1==3 {out[0]=3;out[1]=counts[0].0; let mut k:Vec<u8>=counts.iter().filter(|x|x.1==1).map(|x|x.0).collect();k.sort_unstable_by(|a,b|b.cmp(a));out[2..4].copy_from_slice(&k);return out}
    if counts[0].1==2 && counts[1].1==2 {out[0]=2;out[1]=counts[0].0;out[2]=counts[1].0;out[3]=counts[2].0;return out}
    if counts[0].1==2 {out[0]=1;out[1]=counts[0].0;let mut k:Vec<u8>=counts.iter().filter(|x|x.1==1).map(|x|x.0).collect();k.sort_unstable_by(|a,b|b.cmp(a));out[2..5].copy_from_slice(&k);return out}
    out[0]=0;out[1..].copy_from_slice(&ranks);out
}
pub fn best_of_seven(cards:&[Card])->[u8;6] {
    let n=cards.len(); let mut best=[0;6];
    for a in 0..n-4 {for b in a+1..n-3 {for c in b+1..n-2 {for d in c+1..n-1 {for e in d+1..n {let s=score_five(&[cards[a],cards[b],cards[c],cards[d],cards[e]]);if s>best{best=s}}}}}}
    best
}
#[derive(Debug)] pub struct Equity {pub equity:f64,pub win:f64,pub tie:f64,pub samples:u64}
pub fn estimate_equity(hero:[Card;2],board:Vec<Card>,players:usize,samples:u64)->Equity {
    let mut rng=ChaCha8Rng::seed_from_u64(0x4d414a4553544943);
    let mut deck:Vec<Card>=(0..4).flat_map(|s|(2..=14).map(move|r|Card{rank:r,suit:s})).filter(|c|!hero.contains(c)&&!board.contains(c)).collect();
    let mut win=0u64;let mut tie=0u64;let mut share=0.0f64;
    for _ in 0..samples {deck.shuffle(&mut rng);let mut h=vec![hero[0],hero[1]];h.extend(board.iter().copied());let need=5-board.len();h.extend(deck[..need].iter().copied());let hs=best_of_seven(&h);let mut best=hs;let mut winners=1usize;
        for p in 1..players {let mut hand=vec![deck[need+(p-1)*2],deck[need+(p-1)*2+1]];hand.extend(board.iter().copied());hand.extend(deck[..need].iter().copied());let s=best_of_seven(&hand);if s>best{best=s;winners=1}else if s==best{winners+=1}}
        if best==hs {share += 1.0/winners as f64;if winners==1{win+=1}else{tie+=1}}
    }
    Equity{equity:share/samples as f64,win:win as f64/samples as f64,tie:tie as f64/samples as f64,samples}
}
