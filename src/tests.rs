use super::*;

fn simulate(g: &mut Game, field: Field) -> battle::Report {
    let mut b = Battle::new(g, field);
    for _ in 0..5500 {
        b.tick(1. / 60.);
        if b.end.is_some() {
            break;
        }
    }
    assert!(b.end.is_some());
    b.finish(g)
}

#[test]
fn work_constraints_and_offline_progress() {
    let mut g = Game::new("First".into(), 2);
    assert!(!g.start(Work::Build(1)));
    assert!(g.start(Work::Build(0)));
    assert!(!g.start(Work::Build(0)));
    assert!(g.start(Work::Train(1, 20)));
    assert!(!g.start(Work::Train(2, 20)));
    assert!(g.start(Work::Study(0)));
    assert!(g.start(Work::Travel(0)));
    let bytes = serde_json::to_vec(&g).unwrap();
    let mut h: Game = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(g.tick(28800.).len(), 4);
    for _ in 0..2880 {
        h.tick(10.);
    }
    assert_eq!(g.goods, h.goods);
    assert_eq!(g.jobs.len(), 0);
    assert_eq!(g.journeys, 1);
    assert_eq!(g.levels[0], 2);
    assert_eq!(g.research[0], 1);
    assert_eq!(g.units[1], 65);
    assert!(g.start(Work::Build(1)));
    assert!(!g.start(Work::Build(3)));
    g.tick(10.);
    assert_eq!(g.levels[1], 2);
    g.goods = [0; 7];
    assert!(!g.start(Work::Train(0, 100)));
    assert_eq!(g.goods, [0; 7]);
}
#[test]
fn every_clan_can_start_and_repeat() {
    for i in 0..3 {
        let mut g = Game::new("Morning".into(), i);
        let f = Field::Site(0);
        assert!(g.open(0));
        assert!(!g.open(1));
        let win = simulate(&mut g, f);
        assert!(win.won);
        assert_eq!(win.stars, 3);
        assert!(g.open(1) && g.open(2) && !g.open(3));
        assert_eq!(win.reward[0], 2 * f.loot(&g)[0]);
        assert!(simulate(&mut g, f).won);
        assert_eq!(g.wins(), 1);
        assert!(!simulate(&mut g, Field::Site(27)).won);
        assert!(g.units.iter().all(|&n| n >= 3));
    }
}
#[test]
fn choices_affect_fights() {
    let mut g = Game::new("Forest".into(), 1);
    g.team = [0, 3, 6];
    g.units[0] = 60;
    assert_eq!(g.troops(0), 20);
    assert_eq!(g.troops(1), 20);
    let mut b = Battle::new(&g, Field::Tower(1));
    b.paused = true;
    b.tick(2.);
    assert_eq!(b.time, 0.);
    b.paused = false;
    b.focus = Some(4);
    let hp = b.squads[4].hp;
    b.squads[0].mana = 1.;
    b.skill(0);
    assert!(b.squads[4].hp < hp);
    assert_eq!(b.squads[3].hp, b.squads[3].max);
    assert!(b.squads[2].shield > 0.);
    b.charge = 1.;
    b.unleash();
    assert!(b.squads[4].stun > 0.);
    assert_eq!(b.charge, 0.);
}
#[test]
fn each_hero_and_dragon_in_action() {
    for clan in 0..3 {
        for i in 0..3 {
            let mut g = Game::new("Test".into(), clan);
            g.team = [i * 3, i * 3 + 1, i * 3 + 2];
            let mut b = Battle::new(&g, Field::Site(4));
            for j in 0..3 {
                b.squads[j].mana = 1.;
                b.skill(j);
                assert_eq!(b.squads[j].mana, 0.)
            }
            b.charge = 1.;
            b.unleash();
            assert_eq!(b.charge, 0.);
            assert!(!b.fx.is_empty());
        }
    }
}
#[test]
fn all_chapters_with_earned_resources() {
    // A campaign run using only production, normal purchases and real combat rewards.
    for clan in 0..3 {
        let mut g = Game::new("Dawnlands".into(), clan);
        let work = |g: &mut Game, w| {
            let (price, dur) = g.offer(w);
            let needed = (0..4)
                .map(|i| price[i].saturating_sub(g.goods[i]) as f64 / g.rate(i))
                .fold(0., f64::max);
            if needed > 0. {
                g.tick(needed as f32 + 1.);
            }
            assert!(g.start(w), "{w:?}: {:?}", g.reason(w));
            g.tick(dur + 1.);
        };
        let mut repeats = 0;
        for n in 0..28 {
            assert_eq!(g.next(), n);
            assert!(g.open(n));
            let tier = 1 + (n as u32 + 1) / 3;
            if g.levels[0] < tier {
                for i in [0, 5, 1, 2, 3, 4, 6, 8, 7] {
                    work(&mut g, Work::Build(i))
                }
                for i in [0, 2, 3, 4] {
                    work(&mut g, Work::Study(i))
                }
            }
            for i in 0..3 {
                if g.units[i] < g.capacity() {
                    work(&mut g, Work::Train(i, 50))
                }
                while g.heroes[i] < tier * 2 && g.pay(g.hero_cost(i)) {
                    g.heroes[i] += 1;
                }
                if g.gear[i] < tier && g.pay(g.gear_cost(i)) {
                    g.gear[i] += 1
                }
            }
            if g.dragon[clan] < tier && g.pay(g.pet_cost(clan)) {
                g.dragon[clan] += 1
            }
            for i in 0..3 {
                let kind = foe(Field::Site(n), i).kind;
                g.team[i] = (kind + 1) % 3;
            }
            let mut report = simulate(&mut g, Field::Site(n));
            assert!(
                report.won,
                "clan={clan}, n={n} levels={:?} gear={:?} units={:?}",
                g.heroes, g.gear, g.units
            );
            if n % 7 == 6 {
                assert_eq!(report.story, Some(n / 7 + 1));
                g.choice[n / 7] = 2;
            }
            if report.stars < 3 {
                repeats += 1;
                report = simulate(&mut g, Field::Site(n));
                assert!(report.won);
            }
            g.tick(35.);
        }
        assert_eq!(g.wins(), 28);
        assert_eq!(g.stars.iter().sum::<u8>(), 84);
        assert!(simulate(&mut g, Field::Tower(1)).won);
        assert_eq!(g.floor, 1);
        println!(
            "House {clan}: {} stars, {} game minutes, {repeats} repeats",
            (0..4).map(|z| g.stars(z)).sum::<u32>(),
            g.played / 60.
        );
    }
}

#[test]
fn eclipse_and_tower_endgame() {
    let mut g = Game::new("Full Moon".into(), 2);
    g.stars = [3; 28];
    g.chests = [true; 4];
    g.dusk = true;
    g.levels = [10; 10];
    g.gear = [10; 3];
    g.heroes = [32; 9];
    g.dragon = [20; 3];
    g.research = [10; 6];
    g.units = [2000; 3];
    assert!(g.equip(0));
    assert!(g.equip(4));
    assert!(!g.equip(6));
    for n in 0..28 {
        let f = Field::Eclipse(n);
        assert_eq!(g.next(), n);
        g.team = std::array::from_fn(|i| (foe(f, i).kind + 1) % 3);
        let r = simulate(&mut g, f);
        assert!(r.won, "Trial {n}");
        assert_eq!(r.story, None);
    }
    assert!(g.trials[27] > 0);
    assert_eq!(g.stars, [3; 28]);
    for n in 1..=30 {
        let f = Field::Tower(n);
        g.team = std::array::from_fn(|i| (foe(f, i).kind + 1) % 3);
        assert!(simulate(&mut g, f).won, "Tower {n}")
    }
    assert!(g.ready(17));
}
#[test]
fn letter_timing_and_equipment_slots() {
    let mut g = Game::new("East".into(), 0);
    assert!(!g.equip(0));
    for i in 0..16 {
        assert_eq!(g.letter(), i % 8);
        assert!(g.decide(i % 2));
        assert!(!g.decide(0));
        g.tick(181.);
    }
    g.chests[0] = true;
    assert!(g.equip(1));
    assert!(ally(&g, 0).mana > 0.5);
    assert!(g.equip(1));
    assert!(ally(&g, 0).mana < 0.5);
}
#[test]
fn tactical_order_once_even_if_paused() {
    let g = Game::new("Night".into(), 0);
    for i in 0..3 {
        let mut b = Battle::new(&g, Field::Site(1));
        b.time = 3.;
        b.paused = true;
        b.squads[1].hp = 1.;
        b.squads[1].stun = 1.;
        b.command(i);
        b.command((i + 1) % 3);
        assert_eq!(b.order, Some(i));
        match i {
            0 => assert_eq!(b.squads[1].fury, 5.),
            1 => assert_eq!(b.squads[1].shield, 6.),
            _ => assert!(b.squads[1].hp > 1. && b.squads[1].stun == 0.),
        }
    }
}

#[test]
fn story_survives_exit_and_offline_rewards() {
    let mut a = App::new(true);
    a.start(0, true);
    assert_eq!(a.page, Story(0));
    a.saves[0] = Some(a.g.clone());
    a.start(0, false);
    assert_eq!(a.page, Story(0));
    a.back();
    assert_eq!(a.page, City);
    assert_eq!(a.g.pending_story, None);

    let mut old = serde_json::to_value(&a.g).unwrap();
    old.as_object_mut().unwrap().remove("pending_story");
    let legacy: Game = serde_json::from_value(old).unwrap();
    assert_eq!(legacy.pending_story, None);

    a.g.stars[..27].fill(3);
    a.g.levels = [10; 10];
    a.g.research = [10; 6];
    a.g.gear = [10; 3];
    a.g.units = [520; 3];
    a.g.heroes = [32; 9];
    a.g.dragon = [20; 3];
    assert_eq!(simulate(&mut a.g, Field::Site(27)).story, Some(4));
    a.g.saved = now() - 3600;
    a.saves[0] = Some(serde_json::from_slice(&serde_json::to_vec(&a.g).unwrap()).unwrap());
    a.start(0, false);
    assert_eq!(a.page, Return);
    a.back();
    assert_eq!(a.page, Story(4));
    a.back();
    assert_eq!(a.page, Council(3));
    assert_eq!(a.g.pending_story, None);
    assert_eq!(simulate(&mut a.g, Field::Site(27)).story, None);
    assert_eq!(a.g.pending_story, None);
}
