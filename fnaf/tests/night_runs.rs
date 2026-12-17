use fnaf_rust::simulation::{Game, Status, STEP};

// A state-aware automated player issues only ordinary player controls; it
// never writes power, positions, AI, clock, or the random state. This exercises
// full nights without pretending to be a human gameplay/visual comparison.
#[test]
fn complete_nights_reach_a_terminal_state_with_valid_controls() {
    let mut wins = [0usize; 7];
    let mut deaths = [0usize; 7];
    for night in 1..=7u8 {
        for seed in 0..16u64 {
            let mut g = Game::new(night, seed, [20; 4]);
            for tick in 0..(60 * 610) {
                if !matches!(g.status, Status::Playing | Status::PowerOut) {
                    break;
                }
                if g.status == Status::Playing {
                    let need = [
                        g.rooms[1] == 100 || g.foxy_stage >= 3,
                        g.rooms[2] == 101 || g.rooms[0] == 42,
                    ];
                    if tick % 60 == 0 && !g.monitor {
                        g.toggle_monitor();
                        g.select_camera(42);
                    }
                    if tick % 60 == 15 && g.monitor {
                        g.toggle_monitor();
                    }
                    if !g.monitor {
                        for (side, &needed) in need.iter().enumerate() {
                            if needed != g.doors[side] {
                                g.toggle_door(side);
                            }
                        }
                    }
                }
                g.tick(STEP);
                g.drain_events();
            }
            assert!(
                matches!(g.status, Status::Won | Status::Jumpscare),
                "night{night},seed{seed},status{:?},time{}",
                g.status,
                g.elapsed()
            );
            if g.status == Status::Won {
                wins[night as usize - 1] += 1;
            } else {
                deaths[night as usize - 1] += 1;
            }
        }
    }
    eprintln!("112 complete simulation runs: wins={wins:?},deaths={deaths:?}");
}

#[test]
fn scripted_night_runs_keep_ambient_channels_and_determinism_intact() {
    let mut a = Game::new(5, 777, [3, 5, 7, 5]);
    let mut b = a.clone();
    let mut saw_ch1_office = false;
    let mut saw_ch1_monitor = false;
    let mut saw_ch2_coldpresc = false;
    let mut saw_ch3_ballast = false;

    for tick in 0..(60 * 120) {
        if a.status != Status::Playing {
            break;
        }
        if tick == 10 {
            a.set_light(0, true);
            b.set_light(0, true);
        }
        if tick == 30 {
            a.toggle_monitor();
            b.toggle_monitor();
            a.select_camera(6);
            b.select_camera(6);
        }
        if tick == 60 {
            a.toggle_monitor();
            b.toggle_monitor();
        }
        a.tick(STEP);
        b.tick(STEP * 0.5);
        b.tick(STEP * 0.5);
        let evs = a.drain_events();
        b.drain_events();
        for ev in &evs {
            match ev {
                fnaf_rust::simulation::Event::PlayChannel {
                    sample: "Buzz_Fan_Florescent2",
                    channel: 1,
                    volume: 25,
                    looped: true,
                } => saw_ch1_office = true,
                fnaf_rust::simulation::Event::ChannelVolume {
                    channel: 1,
                    volume: 10,
                } => saw_ch1_monitor = true,
                fnaf_rust::simulation::Event::PlayChannel {
                    sample: "ColdPresc B",
                    channel: 2,
                    volume: 50,
                    looped: true,
                } => saw_ch2_coldpresc = true,
                fnaf_rust::simulation::Event::ChannelVolume {
                    channel: 3,
                    volume: 100,
                } => saw_ch3_ballast = true,
                _ => {}
            }
        }
    }

    assert!(saw_ch1_office && saw_ch1_monitor && saw_ch2_coldpresc && saw_ch3_ballast);
    assert_eq!(
        (a.ticks, a.power, a.rooms, a.light_flicker, a.cam2a_lit),
        (b.ticks, b.power, b.rooms, b.light_flicker, b.cam2a_lit)
    );
}
