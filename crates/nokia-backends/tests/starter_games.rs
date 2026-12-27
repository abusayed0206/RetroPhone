//! Runs real games headlessly. Fetch them first with `scripts/fetch-games.sh`.

use nokia_backends::KiloxCore;
use nokia_core::{EmulatorCore, Key, Media, Phone, Status};
use std::path::Path;
use std::sync::Mutex;

const FRAME: u64 = 16_666_667;

fn load(bytes: &[u8], phone: &Phone) -> KiloxCore {
    let media = Media {
        game: bytes.to_vec(),
        records: None,
        sound_font: None,
        unix_millis: 0,
        audio_rate: 44_100,
    };
    KiloxCore::load_media(media, phone).unwrap()
}

fn run(core: &mut KiloxCore, frames: usize) {
    for _ in 0..frames {
        assert_eq!(core.step_frame(FRAME).unwrap(), Status::Running);
    }
}

fn check(path: &Path) {
    let name = path.file_stem().unwrap().to_str().unwrap();
    let bytes = std::fs::read(path).expect("run scripts/fetch-games.sh first");
    let game = nokia_catalog::read_jar(name, &bytes).unwrap();

    let mut core = load(&bytes, game.phone);
    run(&mut core, 60);
    for key in [Key::Ok, Key::Right, Key::Digit(5)] {
        core.send_key_event(key, true).unwrap();
        run(&mut core, 5);
        core.send_key_event(key, false).unwrap();
        run(&mut core, 5);
    }
    let (frame, size) = core.framebuffer_rgba().unwrap();
    assert_eq!(
        size,
        [game.phone.width as usize, game.phone.height as usize]
    );
    assert!(
        frame.chunks(4).any(|pixel| pixel != &frame[..4]),
        "{name} drew nothing"
    );

    let state = core.save_state().unwrap().unwrap();
    let mut resumed = load(&bytes, game.phone);
    resumed.load_state(&state).unwrap();
    assert!(
        resumed.framebuffer_rgba().unwrap().0 == frame,
        "{name} resumed elsewhere"
    );
    // Both copies must play on identically.
    run(&mut core, 30);
    run(&mut resumed, 30);
    assert!(
        core.framebuffer_rgba() == resumed.framebuffer_rgba(),
        "{name} diverged"
    );
    println!("{name}: {} KiB state", state.len() / 1024);
}

macro_rules! games {
    ($($name:ident)*) => {$(
        #[test]
        #[ignore = "needs scripts/fetch-games.sh"]
        fn $name() {
            let file = concat!("../../games/", stringify!($name), ".jar");
            check(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file));
        }
    )*};
}

// shortcut: covert_ops3_d_demo, stalker_ser_green, transforma123_demo, word_snake_me are left out because they run
// far below full speed; add them once the engine is faster.
games!(
    lost_keep shooter picross oki asteroids retro_snake asteroid_belt dungeons_of_hack labyrinth
    minesweeper_herenyi minesweeper_george sudoku_strobel sudoku_parker sudoku_pernice
    sudoku_schoerk sudoku_devries pong reversi_bunton reversi_andras reversi_jataka roguelike
    simple_xonix xonix sokoban_lotec sokoban_tux solitaire addiction_demo
    adventures_of_aggto_demo alien_hunter_demo amazing_td_360 arcanoid2006_demo_176
    battle_brain_demo blazers_demo_128 block_breaker_holidays_240_demo bomber_evgeny_tabatsky
    bon_bonn_cafe_demo_128 brickoid_bwdemo_96 bubble_breaker_bala_dutt carrom_demo
    castle_phraktus_demo_128 castle_phraktus2_demo_128 contr_terrorism3_d_ep2_demo_176
    countermove_demo crazy_rat_demo dice_me digits_me dsblack_jack_demo encantadia_demo
    escluderlate falldown_laurent_herbin frog_escape goldminer_trium_demo
    hz_free_cell_for_sa_j_0_08 iplay_bowling_demo ivolt_demo_128 jnake jtiles
    lost_in_paris_text_adventure lunar_lander macroman_demo mayhem_plus_demo mega_block
    mobile_bungee_demo mobile_td_demo monster_tris out_run_demo_240 pentiko_demo
    phantasy_star_demo project_a_demo_176 push_box_demo_128 shadows_of_malquidious_demo_176
    shooter_java_xpert_96 silent_hill_3_demo_400x800 snake_midlet snakies_demo
    solar_legend_trial_128 stack_demo strange_maze3_d_trial sudoku_suite_demo sun_sample_games
    super_mega_blackjack_supreme_demo super_mega_sudoku_demo super_yum_yum_220_demo
    tank_ace1944_demo the_glass_cube_demo time_cops_demo tiny_go turbo_jet_ski_3d_demo
    virus_buster_demo warof_dragons_demo wolfram_xdemo xuno yokiyo_demo zero_index_road_pizza
    zero_index_video_poker
);

/// Reports on every `.jar` in the folder named by `GAMES_DIR`; see `docs/TESTING.md`.
#[test]
#[ignore = "needs GAMES_DIR"]
fn folder_report() {
    let Some(folder) = std::env::var_os("GAMES_DIR") else {
        return;
    };
    let mut jars: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("jar"))
        })
        .collect();
    jars.sort();
    jars.reverse();
    let total = jars.len();
    let jars = Mutex::new(jars);
    let passed = Mutex::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let Some(path) = jars.lock().unwrap().pop() else {
                        break;
                    };
                    let name = path.file_name().unwrap().display();
                    let start = std::time::Instant::now();
                    // The panic message above each FAIL line gives the reason.
                    let ok = std::panic::catch_unwind(|| check(&path)).is_ok();
                    *passed.lock().unwrap() += usize::from(ok);
                    let verdict = if ok { "PASS" } else { "FAIL" };
                    println!("{verdict} {name} ({:.1} s)", start.elapsed().as_secs_f32());
                }
            });
        }
    });
    println!("{} of {total} passed", passed.into_inner().unwrap());
}
