# Game library

Two groups of `.jar` files live in `test-games/` (not in git). Rules for what may be
published are in [IMPROVEMENTS.md](IMPROVEMENTS.md#licensing-before-any-public-release).

## Clear licence (open source, MIT)

The 100 games of [agneay/j2me-100-games](https://github.com/agneay/j2me-100-games)
v1.0.0, an original MIT-licensed pack. Run `sh scripts/fetch-licensed-games.sh` to fetch
them. `scripts/j2me-100-games.tsv` holds number, title, category, file name, SHA-256 and
description for each. Retro Snake and Lost Keep were already in the folder with the same
SHA-256, so they keep their old names.

Also MIT-licensed, fetched by `scripts/fetch-test-games.sh`:

- `lost_keep.jar` (Lost Keep)
- `retro_snake.jar` (Retro Snake)
- `shooter.jar` (Shooter, Rehan Saeed)
- `picross.jar`, `oki.jar`, `asteroids.jar` (szatkus/js2me)

### Other open-source games

Added by hand on 2026-12-27. Each one has its licence in its source project.

| Title | Licence | File | SHA-256 (first 12) | Source |
| --- | --- | --- | --- | --- |
| Bomber 2 | GPL | `bomber_2_gpl.jar` | `94caee667531` | https://j2mebomber.sourceforge.net/ |
| Bombman (Nokia 6131) | MIT | `bombman_nokia6131_mit.jar` | `284112f8f73e` | https://github.com/yaricom/bombman-RL-AI-J2ME |
| Bombman (Nokia N73) | MIT | `bombman_nokia_n73_mit.jar` | `b739d83ed797` | https://github.com/yaricom/bombman-RL-AI-J2ME |
| jtReversi | GPL-2.0 | `jtreversi_gpl2.jar` | `8730e35d2f4e` | https://github.com/asalamon74/jtreversi |
| MobileBG | GPL | `mobilebg_gpl.jar` | `a8447e722986` | https://mobilebg2.sourceforge.net/ |
| Pocket Sudoku 0.6 | GPL-2.0 | `pocket_sudoku_gpl2.jar` | `7ca6a83b8fdf` | https://sourceforge.net/projects/javamesudoku/ |
| Bomber (Spectrum clone) | GPL-2.0 | `bomber_spectrum_gpl2.jar` | `f65835cb8f1f` | https://sourceforge.net/projects/bomberj2me/ |
| Solitaire4j | GPL-3.0 | `solitaire4j_gpl3.jar` | `4d1efae9118d` | https://sourceforge.net/projects/solitaire4j/ |
| MegaBlock 1.0.0 | Apache-2.0 | `megablock_apache2.jar` | `3e4ac3bb5a38` | https://sourceforge.net/projects/megablock/ |

### Arcade (12)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 001 | Retro Snake | `retro_snake.jar` | `74ba3b5cdca1` | Steer a growing snake around the field, eat apples and never bite your own tail. |
| 002 | Pixel Paddle | `002_pixel_paddle.jar` | `174f9817117b` | Vertical table tennis against a CPU opponent that predicts your shots. First to 7 wins. |
| 006 | Brick Buster | `006_brick_buster.jar` | `a7cd20ba35ae` | Bounce the ball off your paddle to smash eight hand-built walls of bricks, with power-up capsules. |
| 011 | Star Defender | `011_star_defender.jar` | `b3497c2a6ff1` | Defend the planet from a marching alien formation, hiding behind shields that crumble under fire. |
| 019 | Rock Blaster | `019_rock_blaster.jar` | `b924e63ec865` | Pilot a drifting vector ship through wrap-around space, splitting tumbling rocks and dodging a sharpshooting saucer. |
| 030 | Fruit Catcher | `030_fruit_catcher.jar` | `7bc35e0d4af6` | Slide your basket to catch falling fruit, chain combos and dodge the bombs. |
| 040 | Mole Bonk | `040_mole_bonk.jar` | `84213f84b2b9` | Nine molehills laid out like your keypad: press 1-9 to bonk moles, but never the bunnies. |
| 051 | Light Trails | `051_light_trails.jar` | `ee6a27b13ec0` | Light-cycle duels: leave walls of light behind you and be the last rider standing. |
| 061 | City Shield | `061_city_shield.jar` | `a94f418987f4` | Aim a crosshair and launch interceptors to protect six cities from falling, splitting warheads. |
| 071 | Road Hopper | `071_road_hopper.jar` | `c66abb92c981` | Hop a frog across five lanes of traffic and a log-strewn river into the homes at the top. |
| 081 | Copter Cave | `081_copter_cave.jar` | `a275b4dcf65a` | Hold to climb, release to sink: fly a helicopter through an endless, narrowing cave. |
| 091 | Bubble Shot | `091_bubble_shot.jar` | `484d337c90e8` | Aim, bank off the walls and pop groups of three matching bubbles before the ceiling pushes down. |

### Puzzle (13)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 003 | Block Fall | `003_block_fall.jar` | `361e1c441ae2` | Rotate and drop falling four-block pieces to clear rows, in endless Marathon or a 40-line Sprint. |
| 004 | Mine Sweep | `004_mine_sweep.jar` | `bf7dad703f94` | Deduce where the mines are from the numbers and open every safe square. |
| 007 | Number Place | `007_number_place.jar` | `eaf2dd1c451b` | Fill the 9x9 grid so every row, column and box holds 1-9. Fresh puzzles generated on the phone, always with exactly one solution. |
| 012 | Tile Merge | `012_tile_merge.jar` | `f881ea251700` | Slide numbered tiles around the board and merge equal pairs until you build the target tile. |
| 020 | Crate Pusher | `020_crate_pusher.jar` | `86c7b6936e18` | Push crates onto targets in 20 original warehouse puzzles, each verified solvable with a known minimum push count. |
| 031 | Slide Fifteen | `031_slide_fifteen.jar` | `831cf9ab242e` | The sliding tile puzzle: put the numbers back in order by sliding tiles into the gap. |
| 041 | Gem Swap | `041_gem_swap.jar` | `ba77afb88cbc` | Swap neighbouring gems to line up three or more, setting off cascading chain reactions. |
| 052 | Pixel Logic | `052_pixel_logic.jar` | `74769bbdd819` | Picture-logic puzzles: use the number clues on every row and column to reveal hidden pixel art. |
| 062 | Switch Grid | `062_switch_grid.jar` | `95fe98a6e649` | Every switch flips its neighbours too - turn all the lights off. On the 3x3 board, the keypad is the grid. |
| 072 | Pipe Flow | `072_pipe_flow.jar` | `a02dc3569a22` | Rotate pipe tiles to connect the water inlet to the drain - every grid is generated around a guaranteed solution. |
| 082 | Code Breaker | `082_code_breaker.jar` | `bf8b71cab96e` | Deduce a hidden code of coloured pegs from black and white feedback markers. |
| 092 | Laser Mirrors | `092_laser_mirrors.jar` | `5a139295001d` | Rotate mirrors to bounce a laser beam through every crystal; fifteen generated puzzles with walls, decoys and bolted mirrors. |
| 093 | Peg Jump | `093_peg_jump.jar` | `f507af335f95` | Peg solitaire on three boards: jump pegs over each other until only one remains, with unlimited undo. |

### Platformer (8)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 008 | Pixel Jumper | `008_pixel_jumper.jar` | `66703dd6e63d` | Run, jump and stomp through eight scrolling levels of pits, spikes, springs and walking blobs. |
| 022 | Sky Hopper | `022_sky_hopper.jar` | `5d034fb75349` | An endless vertical jumper: bounce from platform to platform, steering left and right, and climb as high as you can. |
| 033 | Cave Escape | `033_cave_escape.jar` | `952ae19f1f73` | Explore six flip-screen caverns, climb ladders, collect five crystals and find the key to escape. |
| 043 | Ladder Loot | `043_ladder_loot.jar` | `c2159f54af81` | Grab every gold bar on a screen of ladders, ropes and bricks while guards chase you - dig holes to trap them. |
| 054 | Treasure Run | `054_treasure_run.jar` | `216d13f970db` | An endless temple runner: jump pits and crates, slide under beams and scoop up gems as the pace builds. |
| 064 | Gravity Flip | `064_gravity_flip.jar` | `25bd93a9eab6` | A one-button runner that cannot jump - flip gravity to fall between floor and ceiling past holes and spikes. |
| 074 | Barrel Climb | `074_barrel_climb.jar` | `a03b0533f59f` | Climb five girders by ladder while barrels roll down at you - jump them for points. |
| 084 | Wall Kick | `084_wall_kick.jar` | `2eae4ae4e4c3` | Wall-jump your way up an endless shaft, timing each kick to dodge spikes while the screen keeps rising. |

### Racing (8)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 009 | Traffic Dash | `009_traffic_dash.jar` | `3b3ddf7f840a` | Weave through highway traffic at speed, grab fuel cans and chain near-misses for a bigger score. |
| 023 | Moto Rush | `023_moto_rush.jar` | `37595e3dfffb` | A pseudo-3D motorbike race down a winding, rolling highway against the clock. |
| 034 | Checkpoint Rally | `034_checkpoint_rally.jar` | `b04e0f8a5a92` | A top-down rally time trial: steer a free-rotating car through numbered checkpoints over two laps. |
| 044 | Drag Strip | `044_drag_strip.jar` | `5ad083e29693` | Quarter-mile drag races won on launch revs and perfectly timed gear shifts, with a garage full of upgrades. |
| 055 | Snow Slalom | `055_snow_slalom.jar` | `13980053f587` | Carve down the mountain through 25 flag gates against the clock - or freeride through the forest. |
| 065 | Hill Climb | `065_hill_climb.jar` | `285c757c85c6` | Drive a little 4x4 over endless rolling hills - feather the gas, tilt in the air and land on your wheels. |
| 075 | Pixel Racer | `075_pixel_racer.jar` | `6ae128e76052` | Top-down three-lap circuit races against three AI drivers on two Grand Prix tracks. |
| 085 | Ring Racer | `085_ring_racer.jar` | `4832ccf62026` | Fly a behind-the-ship space race through a course of rings - every ring adds time to the clock. |

### Strategy (8)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 010 | Tower Guard | `010_tower_guard.jar` | `cc22aad9ee8b` | Build and upgrade Arrow, Cannon and Frost towers along the road to hold back 20 waves of monsters. |
| 024 | Sea Strike | `024_sea_strike.jar` | `2432aa7de708` | Hunt the enemy's hidden fleet on an 8x8 sea before their admiral finds yours. |
| 035 | Box Claim | `035_box_claim.jar` | `3efa3c8e61fd` | Dots and boxes: draw lines, complete boxes to claim them, and avoid handing your opponent a chain. |
| 045 | Land Grab | `045_land_grab.jar` | `53fde178ec2f` | Pick a colour to flood your territory into matching neighbours - out-grow the CPU to own the board. |
| 056 | Kingdom Ledger | `056_kingdom_ledger.jar` | `f0e7c5f06c8c` | Rule a small kingdom for ten years by deciding how much land to trade, grain to feed and acres to sow. |
| 066 | Galaxy Conquest | `066_galaxy_conquest.jar` | `235268ff64c4` | Real-time space strategy: send fleets between planets to out-produce and overwhelm the red empire. |
| 076 | Grid Tactics | `076_grid_tactics.jar` | `b5e2875b33d7` | Turn-based squad battles on an 8x8 field: move, attack, use cover and outmanoeuvre the red army. |
| 086 | Siege Lanes | `086_siege_lanes.jar` | `4e1376174283` | Three lanes, two castles: spend gold to send spearmen, archers and knights up a lane with keys 1-3. |

### Board (10)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 005 | Keypad Chess | `005_keypad_chess.jar` | `05ea0593ec76` | Full-rules chess against an alpha-beta AI with three strengths, played entirely on the keypad. |
| 013 | Four Drop | `013_four_drop.jar` | `a3582c88e798` | Drop discs into a seven-column grid and line up four before your opponent - against the CPU or a friend. |
| 021 | Noughts Grid | `021_noughts_grid.jar` | `3292511e62ed` | Noughts and crosses where the keypad is the board - plus a 5x5 four-in-a-row variant. |
| 032 | Flip Disc | `032_flip_disc.jar` | `7d2ab782badc` | Outflank and flip your opponent's discs on an 8x8 board - against a positional CPU or a friend. |
| 042 | Keypad Checkers | `042_keypad_checkers.jar` | `ab753a78eee9` | English draughts with forced captures, multi-jumps and kings, against a three-level CPU. |
| 053 | Five Stones | `053_five_stones.jar` | `98774be261d2` | Five in a row on an 11x11 board, against a CPU that weighs every open three and four. |
| 063 | Seed Sowing | `063_seed_sowing.jar` | `af426b1cb082` | A count-and-capture mancala-family game: sow seeds round the board, earn free turns and capture across. |
| 073 | Nim Sticks | `073_nim_sticks.jar` | `0308ce1464a2` | The ancient take-away game: remove sticks from one row per turn - take the last (or avoid it in misere). |
| 083 | Race Home | `083_race_home.jar` | `a39aeabf0be6` | A cross-and-circle dice race: roll a six to leave base, race round the board and knock rivals back home. |
| 087 | Domino Line | `087_domino_line.jar` | `4e51b136f4bb` | Draw dominoes against the CPU with a double-six set: match the open ends, draw when stuck, go out first. |

### Card (7)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 014 | Twenty-One | `014_twenty_one.jar` | `9ee2cb95160f` | Play the dealer at the classic 21 card game: hit, stand or double, and grow 100 chips into 1000. |
| 025 | Klondike | `025_klondike.jar` | `95b8ac901a71` | The classic patience game: build four suits from Ace to King, with Draw 1 and Draw 3 rules. |
| 036 | Hi-Lo Cards | `036_hi_lo_cards.jar` | `277e8d1598d3` | Guess higher or lower to climb a seven-card ladder, doubling the prize each rung - bank it or risk it all. |
| 046 | Draw Poker | `046_draw_poker.jar` | `aa6f19f35960` | Jacks-or-better video poker: hold cards with keys 1-5, draw once, and get paid by the table. |
| 057 | Cell Solitaire | `057_cell_solitaire.jar` | `d27927d9ef8b` | The all-cards-face-up patience game with four free cells - nearly every deal is winnable. |
| 067 | Eights Shed | `067_eights_shed.jar` | `42144b0e3628` | Shed your hand by matching suit or rank - eights are wild - against one to three CPU players. |
| 077 | Memory Cards | `077_memory_cards.jar` | `8fc5c88459b8` | Turn over cards two at a time and find all the matching pairs - solo or in a duel against a forgetful CPU. |

### RPG (8)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 015 | Dungeon Quest | `015_dungeon_quest.jar` | `97253e2636ae` | A pocket roguelike: explore ten generated dungeon floors, level up, and slay the dragon at the bottom. |
| 026 | Monster Duel | `026_monster_duel.jar` | `85778b186db9` | Raise a monster partner and battle through eight trainers with turn-based, element-driven combat. |
| 037 | Island Dig | `037_island_dig.jar` | `81ae89d1cda2` | Comb a random island with a metal detector and three compass readings to dig up three buried chests. |
| 047 | Lost Keep | `lost_keep.jar` | `7207b7560338` | A graphical text adventure: explore a ruined keep, solve item puzzles and restore the tower's gem - no typing needed. |
| 058 | Pocket Saga | `058_pocket_saga.jar` | `147c4ea7ceb2` | A tiny console-style RPG: roam the overworld, fight random battles, shop in towns and defeat the Dark Knight. |
| 068 | Arena Champion | `068_arena_champion.jar` | `38731be2e569` | Gladiator duels: read high and low wind-ups, block to stun, punish the opening, and upgrade between six bouts. |
| 078 | Deep Crawl 3D | `078_deep_crawl_3d.jar` | `75cc75a45521` | A first-person step-and-turn dungeon crawler: find three rune stones and the stairs on each of three maze floors. |
| 088 | Spell Deck | `088_spell_deck.jar` | `8d8a7f910bf7` | A pocket deck-building duel: draw four spells, spend three mana, read the foe's intent and grow your deck after each win. |

### Sports (9)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 016 | Spot Kick | `016_spot_kick.jar` | `edfca522a989` | A football penalty shoot-out where the goal is mapped onto your keypad: press 1-9 to place your shot or pick your dive. |
| 027 | Mini Golf | `027_mini_golf.jar` | `ccd15d831fa3` | Nine top-down crazy-golf holes with bank shots, bumpers, sand traps and water hazards. |
| 038 | Ten Pin | `038_ten_pin.jar` | `79c67887a25d` | Ten frames of bowling with pin-to-pin collisions and proper strike and spare scoring. |
| 048 | Hoop Shot | `048_hoop_shot.jar` | `4104fcab0467` | A 60-second basketball shoot-out: time the aim and power, bank it off the glass, and catch fire. |
| 059 | Pocket Cricket | `059_pocket_cricket.jar` | `04b2ed0175ea` | Chase down a target in a two-over, super-over or five-over run chase - pick the shot and nail the timing. |
| 069 | Court Rally | `069_court_rally.jar` | `d94a3dffdcc0` | Top-down tennis against the CPU: time your swing to aim, rally, and win a three-game set. |
| 079 | Bullseye | `079_bullseye.jar` | `449981c4c467` | Target archery: steer a swaying sight, hold your breath to steady it and allow for the wind. |
| 089 | Puck Rush | `089_puck_rush.jar` | `530e030ee096` | Fast table air hockey against a CPU opponent: slide your mallet, bank off the rails and score first to seven. |
| 094 | Volley Beach | `094_volley_beach.jar` | `23c96ae2a74d` | One-on-one beach volleyball: run, jump and head the ball over the net, with three touches a side. |

### Simulation (10)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 017 | Pocket Farm | `017_pocket_farm.jar` | `f3cf45f995b1` | Till, plant, water and harvest a 30-plot field and earn $1000 before the 28-day season ends. |
| 028 | Lake Fishing | `028_lake_fishing.jar` | `4b74b8673ebd` | Cast from the dock, strike at the bite and play the fish on a tension meter. Six species, one golden rarity. |
| 039 | Corner Shop | `039_corner_shop.jar` | `b4d8f68c67c9` | Stock the shelves, set your prices and read the weather to turn $50 into a fortune in 30 days. |
| 049 | Deep Mine | `049_deep_mine.jar` | `2c712a9f4bb9` | Drill deep for coal, gold and diamonds, sell your haul at the surface and upgrade your pod to reach the core. |
| 060 | Diner Rush | `060_diner_rush.jar` | `5eeed80182a8` | Run a busy diner single-handed: the room is laid out like your keypad, so key 1-6 sends your waiter to that table. |
| 070 | Tiny City | `070_tiny_city.jar` | `1a47245a8a0c` | Zone homes, shops and factories, lay roads and power, and grow a town of 2000 citizens in ten years. |
| 080 | Factory Line | `080_factory_line.jar` | `8f1f5305ccd9` | Run a sorting line: open the right chute with keys 1-3 as each coloured part rolls past. |
| 090 | Lemon Stand | `090_lemon_stand.jar` | `7584f57391f6` | Run a lemonade stand for fourteen days: read the forecast, tune your recipe, price and batch size, and build a reputation. |
| 095 | Pet Pal | `095_pet_pal.jar` | `9668eb3c4bcf` | Hatch an egg and raise a pixel pet to adulthood: feed it, play with it, clean up and tuck it in. |
| 096 | Space Trader | `096_space_trader.jar` | `4288b4f151bb` | Buy low and sell high across six worlds in thirty days, dodging pirates and chasing price spikes to pay off your loan. |

### Experimental (7)

| # | Title | File | SHA-256 (first 12) | Description |
| --- | --- | --- | --- | --- |
| 018 | Echo Tones | `018_echo_tones.jar` | `757d9f653933` | A light-and-sound memory game played on the keypad itself: repeat ever-longer sequences of tones. |
| 029 | Multitap Rush | `029_multitap_rush.jar` | `d6bcde92e950` | Type falling words with old-school multi-tap texting (press 2 three times for C) before they hit the ground. |
| 050 | Orbit Jump | `050_orbit_jump.jar` | `1df9d71a47e0` | A one-button space hop: break orbit at the right moment to be captured by the next planet up. |
| 097 | Rail Switcher | `097_rail_switcher.jar` | `e3d939b26bd9` | The keypad is a signal box: flip seven sets of points with keys 1-7 to route coloured trains to matching stations. |
| 098 | Morse Signal | `098_morse_signal.jar` | `37b5eceb5cf1` | Turn the 5 key into a telegraph key: tap out words in Morse code or read a flashing signal lamp against the clock. |
| 099 | Math Blitz | `099_math_blitz.jar` | `d8bd7b3f87a1` | Rapid-fire mental arithmetic typed straight on the number pad, checked the instant you enter the last digit. |
| 100 | Cell Garden | `100_cell_garden.jar` | `6fa815540d07` | Plant a handful of seeds and let them grow by cellular-automaton rules; score the plants that end up on golden soil. |

## Licence unchecked (test only, do not publish)

The other 93 files in `test-games/` come from the [J2ME Vault](https://huggingface.co/datasets/M5-Dev/j2me-vault)
and are hobbyist games or publishers' demos. Their licences are not checked. They are for
local testing only. `scripts/fetch-test-games.sh` lists them with SHA-256 values.
