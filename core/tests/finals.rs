use magouilles_core::{bot, game::*, rng::Rng};

fn city(n: usize, seed: u64) -> Game {
    let people: Vec<_> = (0..n).map(|i| (format!("P{i}"), 0)).collect();
    let mut g = Game::new(&people, Mode::Rivals, 24, 44, 6, seed);
    g.no_corp();
    g
}
fn play(g: &mut Game, rng: &mut Rng) {
    let n = g.players.len();
    for p in 0..n { g.players[p].style = Some((bot::STYLES[rng.below(6)], bot::TASTE)) }
    while g.outcome.is_none() {
        for p in 0..n { let o = bot::orders(g, p, false, 1, rng); g.set_orders(p, &o, false); }
        (0..n).for_each(|p| bot::answer(g, p, 1, rng));
        g.resolve();
    }
}
/// How often each rank of two cities wins the final, when there.
/// The prize must help, but the last qualified still win sometimes.
#[test]
fn a_better_rank_helps_in_the_final() {
    let games: u64 = std::env::var("GAMES").ok().and_then(|x| x.parse().ok()).unwrap_or(1600);
    let runs: Vec<_> = (0..4).map(|c| std::thread::spawn(move || {
        let (mut won, mut there) = ([0; 4], [0; 4]);
        for seed in (0..games).filter(|s| s % 4 == c) {
            let mut rng = Rng(seed);
            let cities: Vec<Game> = (0..2).map(|t| { let mut a = city(4, 1000 + 2 * seed + t); play(&mut a, &mut rng); a }).collect();
            let come: Vec<_> = cities.iter().flat_map(|a| a.ranking().into_iter().enumerate().map(move |(rank, p)| (rank, a.players[p].clone()))).collect();
            let mut g = city(come.len(), seed);
            for (p, (rank, old)) in come.iter().enumerate() { g.carry(p, old, "X", *rank); there[*rank] += 1; }
            play(&mut g, &mut rng);
            if let Some(&w) = g.outcome.as_ref().unwrap().firsts.first() { won[come[w as usize].0] += 1; }
        }
        (won, there)
    })).collect();
    let (mut won, mut there) = ([0; 4], [0; 4]);
    for r in runs { let (a, b) = r.join().unwrap(); for k in 0..4 { won[k] += a[k]; there[k] += b[k] } }
    let rate = [0, 1, 2, 3].map(|k| 100 * won[k] / there[k].max(1));
    println!("rank 1, 2, 3, 4 of the cities, there {there:?}, win the final {rate:?} % of the time");
    // The first two of a city are very close (18 % and 17 % with 3200 finals): compare what luck cannot reverse.
    assert!(rate[0] > rate[2] && rate[1] > rate[3] && rate[0] + 1 >= rate[1], "a better rank must help");
    assert!(rate[0] < 40 && rate[1] > 10, "the final must stay open");
}
/// The past follows: secrets, skeletons, credibility and what the others found.
#[test]
fn the_past_follows_to_the_final() {
    let (mut old, mut g) = (city(4, 1), city(4, 2));
    let q = &mut old.players[1];
    (q.dirt, q.bones, q.faith) = (vec![("deal", 7, 0), ("planted", 8, 0)], vec![3], 50);
    old.players[0].files = vec![File { p: 1, week: 9, dirt: vec![("deal", 7, 0)], bones: vec![4], quiet: vec![] }];
    let (votes, money, crew) = (g.players[2].votes, g.players[2].money, g.crew(2));
    g.carry(2, &old.players[1], "Valmont", 0);
    g.carry(3, &old.players[0], "Valmont", 1);
    g.remember(3, &old.players[0], |p| (p == 1).then_some(2));
    let q = &g.players[2];
    assert_eq!((q.secrets, &q.bones[..], q.faith), (1, &[3][..], 65));
    assert_eq!([q.votes - votes, q.money - money, g.crew(2) - crew, 15], prize(0, 24));
    assert!(g.proof(3, 2) && !g.proof(0, 2), "a proof stays a proof");
    // No new closet, nor its money.
    g.set_bones(2, &[0, 1, 2]);
    assert_eq!(g.players[2].bones, [3]);
}
/// The mayor goes first with one deputy, then the next places, then those who left the race.
#[test]
fn a_deputy_goes_before_the_runner_up() {
    let mut g = city(6, 3);
    // The last week. 2 leads, 3 follows; 4 stood down for 2, 5 brought more, 0 fell alone and 1 is in jail.
    (g.round, g.deck) = (24, vec![Event::Boom; 24]);
    for (p, votes) in [(2, 900), (3, 500)] { g.players[p].votes = votes }
    for (p, boss, brought, first) in [(4, Some(2), 30, 0), (5, Some(2), 60, 0), (0, None, 0, 90), (1, None, 0, 99)] {
        let q = &mut g.players[p];
        (q.press, q.votes, q.boss, q.brought, q.first, q.jail) = (true, 0, boss, brought, first, p == 1);
    }
    g.resolve();
    let o = g.outcome.as_ref().unwrap();
    assert_eq!((o.mayor, g.second()), (Some(2), Some(5)));
    assert_eq!(g.ranking(), [2, 5, 3, 0, 4]);
}
