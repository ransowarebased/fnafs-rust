use fnaf2_rust::minigames::{
    DreamCutscene, DreamErrorScreen, Event as MgEvent, FoxyGoGoGo, GiveGiftsGiveLife, InputState,
    MinigameCrash, MinigameEnd, MinigameKind, MinigameLoad, SaveThem, TakeCake, STEP as MG_STEP,
};
use fnaf2_rust::presentation::{
    CustomNightState, CustomPreset, DeskTrophy, SaveProgress, ScreenId, TitleMenuState,
    FRAME_HANDLES,
};
use fnaf2_rust::simulation::{
    Actor, Event as SimEvent, Game, MaskState, MonitorState, Status, Zone, NIGHT_TICKS, STEP,
};

// A state-aware automated player issuing only ordinary player controls
// (monitor, camera selection, music box wind, flashlight, Freddy mask).
#[test]
fn complete_nights_reach_a_terminal_state_with_valid_controls() {
    let mut wins = [0usize; 7];
    let mut deaths = [0usize; 7];
    for night in 1..=7u8 {
        for seed in 0..8u64 {
            let mut g = Game::new(night, seed, [20; 10]);
            for tick in 0..(NIGHT_TICKS + 60 * 30) {
                if g.status != Status::Playing {
                    break;
                }
                let foxy_hall = g.actors[Actor::WitheredFoxy as usize].zone == Zone::HallStage1;
                let office_threat = [
                    Actor::ToyBonnie,
                    Actor::ToyChica,
                    Actor::Mangle,
                    Actor::BalloonBoy,
                    Actor::WitheredFreddy,
                    Actor::WitheredBonnie,
                    Actor::WitheredChica,
                    Actor::ToyFreddy,
                ]
                .iter()
                .any(|&a| g.actors[a as usize].zone == Zone::InOffice);
                let need_mask = g.in_danger || (g.viewing == 0 && office_threat);

                if need_mask {
                    g.set_winding(false);
                    g.set_flashlight(false);
                    if g.viewing > 0 && g.monitor_state == MonitorState::Open {
                        g.toggle_monitor();
                    } else if g.mask_state == MaskState::Off
                        && g.monitor_state == MonitorState::Closed
                    {
                        g.toggle_mask();
                    }
                } else if g.mask_state == MaskState::On {
                    g.toggle_mask();
                } else if g.music_box < 1600 {
                    g.set_flashlight(false);
                    if g.monitor_state == MonitorState::Closed && g.mask_state == MaskState::Off {
                        g.toggle_monitor();
                    } else if g.viewing > 0 {
                        if g.viewing != 11 {
                            g.select_camera(11);
                        }
                        g.set_winding(true);
                    }
                } else {
                    g.set_winding(false);
                    if g.viewing > 0 && g.monitor_state == MonitorState::Open {
                        g.toggle_monitor();
                    } else if g.viewing == 0 && foxy_hall && tick % 4 < 2 {
                        g.set_flashlight(true);
                    } else {
                        g.set_flashlight(false);
                    }
                }

                g.tick(STEP);
                g.drain_events();
            }
            if let Status::Jumpscared(_) = g.status {
                for _ in 0..120 {
                    g.tick(STEP);
                    g.drain_events();
                    if g.jumpscare_finished {
                        break;
                    }
                }
            }
            assert!(
                matches!(
                    g.status,
                    Status::Won | Status::Jumpscared(_) | Status::CrashExit
                ),
                "night {night} seed {seed} did not terminate: status={:?} elapsed={}",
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
    assert!(wins[0] > 0, "Night 1 should be winnable: wins={wins:?}");
    eprintln!("56 FNAF 2 simulation runs: wins={wins:?}, deaths={deaths:?}");
}

#[test]
fn scripted_night_runs_keep_ambient_channels_and_determinism_intact() {
    let mut a = Game::new(3, 777, [0; 10]);
    let mut b = a.clone();

    let init_events = a.drain_events();
    let _ = b.drain_events();
    for (sample, channel, volume) in [
        ("In_The_Depths_C", 1, 50),
        ("buzzlight", 2, 0),
        ("CMPTR_Low_Tech_Stat", 3, 0),
        ("fansound", 6, 40),
        ("deepbreaths", 8, 0),
        ("stare", 9, 0),
        ("Music_Box_Melody_Playful", 13, 0),
        ("elec garble", 16, 0),
        ("popstatic", 30, 0),
        ("With_S2", 31, 0),
    ] {
        assert!(init_events.contains(&SimEvent::PlayChannel {
            sample,
            channel,
            volume,
            looped: true,
        }));
    }

    let mut saw_ch2_flash = false;
    let mut saw_ch2_vent = false;
    let mut saw_ch3_cam = false;
    let mut saw_ch6_cam = false;
    let mut saw_ch13_cam11 = false;
    let mut saw_ch8_mask = false;
    let mut saw_call = false;
    let mut saw_call_mute = false;

    for tick in 0..240u32 {
        if a.status != Status::Playing {
            break;
        }
        match tick {
            10 => {
                a.set_flashlight(true);
                b.set_flashlight(true);
            }
            20 => {
                a.set_flashlight(false);
                b.set_flashlight(false);
                a.set_vent_light(0, true);
                b.set_vent_light(0, true);
            }
            35 => {
                a.set_vent_light(0, false);
                b.set_vent_light(0, false);
                a.toggle_monitor();
                b.toggle_monitor();
            }
            55 => {
                a.select_camera(11);
                b.select_camera(11);
            }
            75 => {
                a.toggle_monitor();
                b.toggle_monitor();
            }
            105 => {
                a.toggle_mask();
                b.toggle_mask();
            }
            130 => {
                a.mute_call();
                b.mute_call();
            }
            150 => {
                a.toggle_mask();
                b.toggle_mask();
            }
            _ => {}
        }

        a.tick(STEP);
        b.tick(STEP * 0.5);
        b.tick(STEP * 0.5);
        let evs = a.drain_events();
        let _ = b.drain_events();

        for ev in evs {
            match ev {
                SimEvent::ChannelVolume {
                    channel: 2,
                    volume: 60,
                } => saw_ch2_flash = true,
                SimEvent::ChannelVolume {
                    channel: 2,
                    volume: 75,
                } => saw_ch2_vent = true,
                SimEvent::ChannelVolume {
                    channel: 3,
                    volume: 70,
                } => saw_ch3_cam = true,
                SimEvent::ChannelVolume {
                    channel: 6,
                    volume: 25,
                } => saw_ch6_cam = true,
                SimEvent::ChannelVolume {
                    channel: 13,
                    volume: 40,
                } => saw_ch13_cam11 = true,
                SimEvent::ChannelVolume {
                    channel: 8,
                    volume: 60,
                } => saw_ch8_mask = true,
                SimEvent::PlayChannel {
                    sample: "call 3b",
                    channel: 21,
                    volume: 60,
                    looped: false,
                } => saw_call = true,
                SimEvent::ChannelVolume {
                    channel: 21,
                    volume: 0,
                } => saw_call_mute = true,
                _ => {}
            }
        }
    }

    assert!(saw_ch2_flash);
    assert!(saw_ch2_vent);
    assert!(saw_ch3_cam);
    assert!(saw_ch6_cam);
    assert!(saw_ch13_cam11);
    assert!(saw_ch8_mask);
    assert!(saw_call);
    assert!(saw_call_mute);
    assert_eq!(
        (a.ticks, a.battery_life, a.music_box, a.hour, a.actors),
        (b.ticks, b.battery_life, b.music_box, b.hour, b.actors)
    );
}

#[test]
fn save_progress_ini_transitions_and_frame_handles_match_fusion() {
    for (handle, &frame_idx) in FRAME_HANDLES.iter().enumerate() {
        let s = ScreenId::from_frame_handle(handle).expect("valid frame handle");
        assert_eq!(s.frame_index(), frame_idx);
        assert_eq!(s.frame_handle(), handle);
    }

    let mut save = SaveProgress::default();
    assert_eq!(save.continue_night(), 1);
    assert_eq!(save.stars(), [false, false, false]);

    assert_eq!(save.apply_night_win(1, None, false), ScreenId::WhatDay);
    assert_eq!(save.level, 2);
    assert_eq!(save.cine, 1);

    assert_eq!(save.apply_night_win(2, None, false), ScreenId::Dream);
    assert_eq!(save.apply_night_win(3, None, false), ScreenId::Dream);
    assert_eq!(save.apply_night_win(4, None, false), ScreenId::Dream);
    assert_eq!(save.apply_night_win(5, None, false), ScreenId::TheEnd);
    assert!(save.beatgame);
    assert!(save.sixth_night_unlocked());
    assert!(!save.custom_night_unlocked());
    assert_eq!(save.stars(), [true, false, false]);

    assert_eq!(save.apply_night_win(6, None, false), ScreenId::TheEnd2);
    assert!(save.beat6);
    assert!(save.custom_night_unlocked());
    assert_eq!(save.stars(), [true, true, false]);

    let mut cn = CustomNightState::new();
    cn.apply_preset(CustomPreset::Twenty202020.index());
    assert_eq!(
        save.apply_night_win(7, cn.doing_custom, cn.is_all_20()),
        ScreenId::TheEnd3
    );
    assert!(save.challenges[0]);
    assert!(!save.beat7);
    assert_eq!(save.stars(), [true, true, true]);

    cn.apply_preset(CustomPreset::GoldenFreddy.index());
    assert_eq!(
        save.apply_night_win(7, cn.doing_custom, cn.is_all_20()),
        ScreenId::TheEnd3
    );
    assert!(save.beat7);
    assert!(save.has_trophy(DeskTrophy::GoldenFreddyPlush));

    let ini = save.to_ini_str();
    let parsed = SaveProgress::from_ini_str(&ini);
    assert_eq!(parsed, save);

    let mut menu = TitleMenuState::from_progress(&SaveProgress::default());
    assert!(!menu.sixth_unlocked);
    menu.apply_cheat_cd1();
    assert!(menu.sixth_unlocked && menu.stars[0] && !menu.custom_unlocked);
    menu.apply_cheat_cd2();
    assert!(menu.custom_unlocked && menu.stars[1]);

    assert!(menu.tick_delete_hold(true, 1.0, &mut save));
    assert_eq!(save.level, 1);
    assert!(!save.beatgame);
    assert_eq!(save.cine, 0);
}

#[test]
fn dream_cutscene_and_all_death_minigames_advance_cleanly() {
    // Boot dream -> ErrorErr -> Title
    let mut boot_dream = DreamCutscene::new(1, 0, 42);
    for _ in 0..(60 * 35) {
        boot_dream.step(MG_STEP, None, false);
        if boot_dream.finished.is_some() {
            break;
        }
    }
    assert_eq!(boot_dream.finished, Some(ScreenId::ErrorErr));

    let mut err = DreamErrorScreen::new(true);
    let mut incremented = false;
    for _ in 0..(60 * 4) {
        if err.step(MG_STEP) {
            incremented = true;
        }
    }
    assert!(incremented);
    assert_eq!(err.finished, Some(ScreenId::Title));

    // Night 4 dream -> Golden Freddy on left pan -> ErrorItsMe
    let mut n4_dream = DreamCutscene::new(4, 1, 7);
    for _ in 0..(60 * 35) {
        n4_dream.step(MG_STEP, Some(50.0), false);
        if n4_dream.finished.is_some() {
            break;
        }
    }
    assert!(n4_dream.yellow_visible);
    assert_eq!(n4_dream.finished, Some(ScreenId::ErrorItsMe));

    // MinigameLoad turn rotation 0..=5
    let mut load = MinigameLoad::new(0, 1);
    for _ in 0..(60 * 3) {
        if load.step(MG_STEP).is_some() {
            break;
        }
    }
    assert_eq!(load.turn, 1);
    assert_eq!(load.finished, Some(ScreenId::SaveThem8Bit));
    assert_eq!(
        MinigameKind::target_screen_for_turn(2),
        ScreenId::Minigame1TakeCake
    );
    assert_eq!(
        MinigameKind::target_screen_for_turn(3),
        ScreenId::Minigame2GiveGifts
    );
    assert_eq!(
        MinigameKind::target_screen_for_turn(5),
        ScreenId::Minigame3FoxyGo
    );

    // MinigameCrash -> ExitApplication at 1.00s
    let mut crash = MinigameCrash::new(1);
    for _ in 0..70 {
        if crash.step(MG_STEP) {
            break;
        }
    }
    assert!(crash.exited);
    assert!(crash.drain_events().contains(&MgEvent::ExitApplication));

    // MinigameEnd -> Title at 2.00s
    let mut end = MinigameEnd::new(1);
    for _ in 0..130 {
        if end.step(MG_STEP).is_some() {
            break;
        }
    }
    assert_eq!(end.finished, Some(ScreenId::Title));

    // TakeCake reaches jumpscare -> MinigameEnd
    let mut cake = TakeCake::new(9);
    for _ in 0..(60 * 50) {
        cake.step(MG_STEP, InputState::default());
        if cake.finished.is_some() {
            break;
        }
    }
    assert_eq!(cake.finished, Some(ScreenId::MinigameEnd));

    // GiveGiftsGiveLife reaches MinigameEnd once all 4 gifts + 4 heads are given
    let mut gg = GiveGiftsGiveLife::new(1);
    for target in [(228, 239), (204, 635), (830, 239), (830, 623), (526, 388)] {
        for _ in 0..600 {
            let input = InputState {
                left: gg.bear_x > target.0 + 10,
                right: gg.bear_x < target.0 - 10,
                up: gg.bear_y > target.1 + 10,
                down: gg.bear_y < target.1 - 10,
                escape: false,
            };
            gg.step(MG_STEP, input);
        }
    }
    for target in [(228, 239), (204, 635), (830, 239), (830, 623)] {
        for _ in 0..600 {
            if gg.jumpscare_active || gg.finished.is_some() {
                break;
            }
            let input = InputState {
                left: gg.bear_x > target.0 + 10,
                right: gg.bear_x < target.0 - 10,
                up: gg.bear_y > target.1 + 10,
                down: gg.bear_y < target.1 - 10,
                escape: false,
            };
            gg.step(MG_STEP, input);
        }
    }
    for _ in 0..120 {
        gg.step(MG_STEP, InputState::default());
        if gg.finished.is_some() {
            break;
        }
    }
    assert_eq!(gg.finished, Some(ScreenId::MinigameEnd));

    // FoxyGoGoGo runs 3 cycles + Withered Foxy jumpscare -> MinigameEnd
    let mut foxy = FoxyGoGoGo::new(2);
    for _ in 0..(60 * 90) {
        let input = if foxy.phase == 1 {
            if foxy.bear_x < 1020 && foxy.bear_y < 470 {
                InputState {
                    down: true,
                    ..InputState::default()
                }
            } else if foxy.bear_x < 1290 || (foxy.cycles >= 2 && foxy.bear_x < 1450) {
                InputState {
                    right: true,
                    ..InputState::default()
                }
            } else {
                InputState {
                    up: foxy.bear_y > 400,
                    ..InputState::default()
                }
            }
        } else {
            InputState::default()
        };
        foxy.step(MG_STEP, input);
        if foxy.finished.is_some() {
            break;
        }
    }
    assert_eq!(foxy.finished, Some(ScreenId::MinigameEnd));

    // SaveThem navigates rooms and terminates via `you cant` or 30s 1/3 timeout -> MinigameEnd
    let mut savethem = SaveThem::new(1);
    for _ in 0..(60 * 900) {
        savethem.step(
            MG_STEP,
            InputState {
                right: true,
                ..InputState::default()
            },
        );
        if savethem.finished.is_some() {
            break;
        }
    }
    assert!(matches!(
        savethem.finished,
        Some(ScreenId::MinigameEnd | ScreenId::MinigameCrash)
    ));
}
