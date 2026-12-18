//! GHST Trainer's pages, laid out as VIper's trainer lays out its menu (viper-community/viper,
//! `mods/examples/trainer/src/lib.rs`): Spawn vehicle, Player, Vehicle, Weapons, World, in VIper's order and with
//! VIper's rows, then the pages GHST keeps from leonida-trainer (wanted level, time, teleports) and Settings. The
//! backend behind them: the menu's own size and settings, [`GameActions`] for what is done in the title.
//!
//! A row the game actions cannot do in this run stays on its page, dimmed, with the reason as its help (and in
//! `ghst-trainer.log`).
//!
//! Modified 2026-11-30 for GHST Trainer (from leonida-trainer): VIper's layout and rows; the vehicle and weapon
//! lists from [`crate::catalog`]. Original: ProjectLeonida/mandy 17d47959, d3d12/crates/leonida-menu/src/tree.rs
//! (GPL-3.0-or-later).

use std::sync::OnceLock;

use crate::actions::GameActions;
use crate::catalog::{VEHICLES, WEAPONS};
use crate::classes::{Class, Group, class_of, group_of};
use crate::kit::{
    BRAKE_LABELS, BUCKME_PRESETS, ENGINE_LABELS, NEON_LABELS, PAINT_1_LABELS, PAINT_2_LABELS,
    PAINT_3_LABELS, RIM_PREFIX, SUSPENSION_LABELS, TINT_LABELS, TRANSMISSION_LABELS, WHEEL_LABELS,
};
use crate::knobs;
use crate::model::{Backend, Id, Item, Kind, Page, Value};
use crate::peds::{self, PEDS, PINNED};

const PLAYER: usize = 0;
const CHARACTER: usize = 1;
const WEAPONS_PAGE: usize = 2;
const VEHICLES_PAGE: usize = 3;
const MOTORBIKES_PAGE: usize = 4;
const BOATS_PAGE: usize = 5;
const AIRCRAFT_PAGE: usize = 6;
const TELEPORT: usize = 7;
const WORLD: usize = 8;
const SETTINGS: usize = 9;
const WEATHER: usize = 10;
const TIME: usize = 11;
const CUSTOMIZE: usize = 12;
const INFO: usize = 13;
const ATTRIBUTES: usize = 14;
const MONEY: usize = 15;
const VEHICLE_MORE: usize = 16;
const RIMS_PAGE: usize = 17;
const PAGES: usize = RIMS_PAGE + 1;
const TABS: usize = SETTINGS + 1;

pub const SIDE_LABELS: [&str; 2] = ["右侧", "左侧"];
pub const MOTION_LABELS: [&str; 3] = ["完整", "精简", "关闭"];
pub const RELATIONSHIP_LABELS: [&str; 5] = ["剧情", "1/4 疏远", "2/4 平淡", "3/4 亲密", "4/4 深爱"];
pub const CRIMINAL_LABELS: [&str; 5] = ["剧情", "1/4 疯狂", "2/4 暴戾", "3/4 老练", "4/4 专业"];
pub const GIVE_TO: [&str; 2] = ["给自己", "放地上"];
/// Vehicles tab > Spawn mode (v0.5.3): index 0 in front of you, 1 inside (driver's seat, engine on).
pub const SPAWN_MODES: [&str; 2] = ["在你前面", "坐进车里"];
/// World > Traffic level and Pedestrian level (v0.5.5): index 1, Medium, is the game's own density.
pub const LEVEL_LABELS: [&str; 3] = ["Low", "Medium", "High"];
const LEVEL_CHOICES: [&str; 3] = ["低", "中", "高"];
pub const GRAVITY_LABELS: [&str; 4] = ["Normal", "Low", "Very low", "None"];
const GRAVITY_CHOICES: [&str; 4] = ["正常", "低", "很低", "无"];
pub const LIGHT_LABELS: [&str; 3] = ["正常", "常亮", "关闭"];
/// Money amounts for Player > Money (ONLINE/RISKY).
/// Player > Money: the preset buttons (acedeeno, v0.5.0): (row id, label, amount). Each adds its amount at once.
pub const MONEY_PRESETS: [(&str, &str, i64); 8] = [
    ("money.add.10000", "+$10,000", 10_000),
    ("money.add.20000", "+$20,000", 20_000),
    ("money.add.30000", "+$30,000", 30_000),
    ("money.add.40000", "+$40,000", 40_000),
    ("money.add.100000", "+$100,000", 100_000),
    ("money.add.200000", "+$200,000", 200_000),
    ("money.add.500000", "+$500,000", 500_000),
    ("money.add.1000000", "+$1,000,000", 1_000_000),
];

pub const NEON_ZONE_HELP: &str = "开启后装上第一套霓虹套件并显示霓虹；关闭时请求游戏隐藏霓虹（SUPPRESS_NEONS_ON_VEHICLE）。这个游戏的霓虹是整车一套，所有分区同时亮，所以前、侧、后一起开关。尚未测试，可能没用。";
/// gta6master's attribute names (`src/app.cpp:528`), in its order.
pub const ATTRIBUTE_LABELS: [&str; 4] = ["Health", "Stamina", "Melee", "Focus"];
const ATTRIBUTE_CHOICES: [&str; 4] = ["生命", "体力", "近战", "专注"];
/// ViceMenu's cheat weapon sets (`menu/menu.cpp:110-112`): row id, label, the collection's name.
pub const WEAPON_SETS: [(&str, &str, &str); 4] = [
    (
        "more.weapons_basic",
        "Weapon set: Basic",
        "LOADOUT_CHEAT_BASIC_WEAPONS",
    ),
    (
        "more.weapons_gunslinger",
        "Weapon set: Gunslinger",
        "LOADOUT_CHEAT_GUNSLINGER_WEAPONS",
    ),
    (
        "more.weapons_heavy",
        "Weapon set: Heavy",
        "LOADOUT_CHEAT_HEAVY_WEAPONS",
    ),
    (
        "more.weapons_stealth",
        "Weapon set: Stealth",
        "LOADOUT_CHEAT_STEALTH_WEAPONS",
    ),
];
const WEAPON_SET_CHOICES: [&str; 4] = [
    "武器套装：基础",
    "武器套装：枪手",
    "武器套装：重装",
    "武器套装：潜行",
];

/// The weather types VIper's World > Weather page offers: the names this game's code and weather data use, with the
/// joaat hash of each (VIper's `viper-layout` `WEATHER_NAMES`).
pub const WEATHERS: [(&str, u32); 19] = [
    ("Sunny", 0x614A_1F91),
    ("Clear", 0x36A8_3D84),
    ("Misty", 0x5974_E8E5),
    ("Fog", 0xD61B_DE01),
    ("Clouds", 0x30FD_AF5C),
    ("Overcast", 0xBB89_8D2D),
    ("Dark overcast", 0x19D4_F1D9),
    ("Drizzle", 0x995C_7F44),
    ("Shower", 0xE726_79D5),
    ("Rain", 0x54A6_9840),
    ("Thunder", 0xB677_829F),
    ("Thunderstorm", 0x7C1C_4A13),
    ("Hurricane", 0x320D_0951),
    ("Hail", 0x75A9_E268),
    ("Sandstorm", 0xB17F_6111),
    // v0.4.0: the earlier games' names, offered only if this game's weather table has them (the row says so if not).
    ("Extra sunny", 0x97AA_0A79),
    ("Foggy", 0xAE73_7644),
    ("Smog", 0x10DC_F4B5),
    ("Windy", 0x7877_710D),
];
const WEATHER_NAMES_ZH: [&str; 19] = [
    "晴天",
    "晴朗",
    "薄雾",
    "大雾",
    "多云",
    "阴天",
    "阴沉",
    "毛毛雨",
    "阵雨",
    "下雨",
    "雷声",
    "雷暴",
    "飓风",
    "冰雹",
    "沙尘暴",
    "特晴",
    "雾天",
    "烟雾",
    "大风",
];
const WEATHER_LABELS: [&str; 19] = {
    let mut out = [""; 19];
    let mut i = 0;
    while i < 19 {
        out[i] = WEATHER_NAMES_ZH[i];
        i += 1;
    }
    out
};

/// The prefix of a vehicle row's id; the rest is the model's name.
pub const MODEL_PREFIX: &str = "model.";
/// The prefix of a weapon row's id; the rest is its item hash in hex.
pub const WEAPON_PREFIX: &str = "weapon.";

/// VIper's times of day on the World page: label, hour.
pub const TIMES: [(&str, &str, i32); 4] = [
    ("world.morning", "Morning", 8),
    ("world.noon", "Noon", 12),
    ("world.evening", "Evening", 19),
    ("world.night", "Night", 0),
];
const TIME_LABELS: [&str; 4] = ["早晨", "正午", "傍晚", "深夜"];

static EXTRA_MODELS: OnceLock<Vec<String>> = OnceLock::new();

/// Models from `ghst-trainer-vehicles.txt`, listed first on the Spawn vehicle page (once, before the menu is made;
/// later calls change nothing). Names are trimmed and lower-cased.
pub fn set_vehicle_models(names: &[String]) {
    let _ = EXTRA_MODELS.set(names.to_vec());
}

/// The item hash of a weapon row's id.
pub fn weapon_hash(id: &str) -> Option<u32> {
    u32::from_str_radix(id.strip_prefix(WEAPON_PREFIX)?, 16).ok()
}

/// The items' texts live as long as the process: leaked once, when the pages are made.
pub(crate) fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// A weapon group's name as it was in the English menu: header rows keep the same ids.
fn group_key(group: &str) -> &'static str {
    match group {
        "手枪" => "pistol",
        "转轮手枪" => "revolver",
        "冲锋枪" => "smg",
        "霰弹枪" => "shotgun",
        "步枪" => "rifle",
        "狙击枪" => "sniper",
        "重机枪" => "heavy",
        "发射器" => "launcher",
        "投掷物" => "thrown",
        "近战" => "melee",
        "工具" => "tool",
        _ => "other",
    }
}

/// The Spawn vehicle rows: the user's list (its own names), then every model the title has, by the name it shows.
fn vehicle_items<'a>(extra: impl Iterator<Item = &'a str>) -> Vec<Item> {
    let mut seen: Vec<String> = Vec::new();
    let mut items = Vec::new();
    let mut add = |model: &str, label: Option<&'static str>| {
        let model = model.trim().to_ascii_lowercase();
        if model.is_empty() || seen.contains(&model) {
            return;
        }
        let id = leak(format!("{MODEL_PREFIX}{model}"));
        let label = label.unwrap_or(&id[MODEL_PREFIX.len()..]);
        let help = leak(match class_of(&model) {
            Class::Boat => format!(
                "在你附近的开放水域（40 米内）生成 {label}（{model}），用游戏自带的载具生成；不会出现在岸上。左右键翻页。"
            ),
            Class::Aircraft { floats: true } => format!(
                "在你前方生成 {label}（{model}），用游戏自带的载具生成；它会漂浮，水面上也可以。左右键翻页。"
            ),
            Class::Aircraft { floats: false } => format!(
                "在你前方生成 {label}（{model}），用游戏自带的载具生成；只能停在陆地上。左右键翻页。"
            ),
            Class::Land => format!(
                "在你前方生成 {label}（{model}），用游戏自带的载具生成。左右键翻页。"
            ),
        });
        let mut item = Item::new(id, label, help, Kind::Action);
        if MOVED_IN_V0_4_8.contains(&model.as_str()) {
            // Moved to the Boats or Aircraft tab in v0.4.8: orange, needs testing in game.
            item = item.new_test();
        }
        if RELABELED_IN_V0_5_2.contains(&model.as_str()) {
            // Renamed in v0.5.2 (the name table's text belonged to another vehicle): green and orange.
            item = item.new_ok().new_test();
        }
        items.push(item);
        seen.push(model);
    };
    for model in extra {
        add(model, None);
    }
    for (shown, model) in VEHICLES {
        add(model, Some(shown));
    }
    items
}

/// The 14 models moved out of the Vehicles tab in v0.4.8 (see [`crate::classes`]), starred orange there.
const MOVED_IN_V0_4_8: [&str; 14] = [
    "216cstreamer",
    "blade500",
    "clarion",
    "crake",
    "cretacean",
    "dzy200",
    "dzy80",
    "flatdeck",
    "fortune",
    "hemming",
    "nepa",
    "rhode",
    "tao",
    "torlan",
];

/// The 13 models whose shown name was corrected in v0.5.2 (ScriptHook VI's name table had another vehicle's standout
/// name, a description or a wrong maker for them; gta6master's catalog, joined by model key, has the right name),
/// starred green and orange.
const RELABELED_IN_V0_5_2: [&str; 13] = [
    "alvinov1",
    "ambulance2",
    "cypher",
    "dorado",
    "dubsta",
    "guardiantx2",
    "intruder",
    "nepa",
    "phantom3",
    "shuttle",
    "slamvan",
    "willard",
    "yosemite1500",
];

/// The spawn rows split by tab: the Vehicles tab's and the Motorbikes tab's, each under its group headers
/// ([`Group`], the game's own classes; models with no known class first, under "你自己的清单"), then boats and aircraft.
struct Split {
    vehicles: Vec<Item>,
    motorbikes: Vec<Item>,
    boats: Vec<Item>,
    aircraft: Vec<Item>,
}

fn by_class(items: Vec<Item>) -> Split {
    let (mut boats, mut aircraft, mut yours) = (Vec::new(), Vec::new(), Vec::new());
    let mut groups: Vec<(Group, Vec<Item>)> = Group::ALL.iter().map(|&g| (g, Vec::new())).collect();
    for item in items {
        let model = &item.id[MODEL_PREFIX.len()..];
        match (class_of(model), group_of(model)) {
            (Class::Boat, _) => boats.push(item),
            (Class::Aircraft { .. }, _) => aircraft.push(item),
            (Class::Land, Some(g)) => groups
                .iter_mut()
                .find(|(h, _)| *h == g)
                .expect("every group is listed")
                .1
                .push(item),
            (Class::Land, None) => yours.push(item),
        }
    }
    let (mut vehicles, mut motorbikes) = (Vec::new(), Vec::new());
    if !yours.is_empty() {
        vehicles.push(Item::header("hdr.cars.yours", "你自己的清单").hide_when_searching());
        vehicles.extend(yours);
    }
    for (g, rows) in groups {
        if rows.is_empty() {
            continue;
        }
        if g.motorbike() {
            // Moved to their own tab in v0.5.1: green and orange.
            motorbikes.push(Item::header(g.id(), g.label()).hide_when_searching());
            motorbikes.extend(rows.into_iter().map(|i| i.new_ok().new_test()));
        } else {
            vehicles.push(Item::header(g.id(), g.label()).hide_when_searching());
            vehicles.extend(rows);
        }
    }
    Split {
        vehicles,
        motorbikes,
        boats,
        aircraft,
    }
}

fn character_items() -> Vec<Item> {
    let mut items = vec![
        action(
            "swap.lead",
            "切换杰森 / 露西亚",
            "扮演另一位主角：游戏保留的那个搭档（你是露西亚时是杰森，你是杰森时是露西亚）。仅在步行时生效；换人进行中或画面淡出时不行。worldsmith（worldsmithh）的做法（CHANGE_PLAYER_TO_PED）。",
        )
        .new_ok()
        .new_test(),
        action(
            "swap.nearest",
            "扮演最近的人",
            "接管 10 米内最近的一个人物（不是剧情角色）。仅在步行时生效。用“本人”换回来。",
        )
        .new_ok()
        .new_test(),
        action(
            "ped.yourself",
            "本人",
            "回到第一次换人之前的那个角色。GHST 为你生成来扮演的人物会被移除。",
        )
        .new_ok()
        .new_test(),
    ];
    let mut seen =
        std::collections::HashSet::from([peds::JASON, peds::LUCIA, peds::MANDY, peds::VICKI]);
    for (name, hash) in PINNED {
        let id = leak(format!("ped.{hash:016x}"));
        let help = leak(format!(
            "扮演 {name}。仅在步行时生效。输入可筛选列表。"
        ));
        items.push(Item::new(id, name, help, Kind::Action).new_ok().new_test());
    }
    for ped in PEDS.iter().copied() {
        if !seen.insert(ped.hash) {
            continue;
        }
        let id = leak(format!("ped.{:016x}", ped.hash));
        let help = leak(format!(
            "{}（{}）。仅在步行时生效。输入可筛选列表。",
            ped.name, ped.model
        ));
        items.push(
            Item::new(id, ped.name, help, Kind::Action)
                .new_ok()
                .new_test(),
        );
    }
    items
}

/// A Character row's model hash (`ped.` plus 16 hex digits), or `None` for Yourself or another row.
pub fn ped_hash(id: &str) -> Option<u64> {
    id.strip_prefix("ped.")
        .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|h| u64::from_str_radix(h, 16).ok())
}

fn weapon_items() -> Vec<Item> {
    let mut items = vec![
        // v0.5.5: moved from Player (acedeeno picked them as weapon rows). Same ids, so the game side is unchanged.
        toggle("more.explosive", "爆炸子弹", "打中的东西会炸。")
            .pinned()
            .new_ok()
            .new_test(),
        toggle("more.one_shot", "一击必杀", "打中的人当场倒下。")
            .pinned()
            .new_ok()
            .new_test(),
        action(
            "weapons.full_mod",
            "枪械全改装",
            "把你手里这把枪的每个附件槽都装上一个随机的有效部件，并随机挑一个涂装，所以每按一次都会得到不同的配置。对比过的菜单里没有哪个在游戏里实际装配过武器部件（VINCO 的 Weapon Workshop 把它叫 Lab），所以现在什么都不会改：按键只会记进日志并说明这一点。尚未测试，可能没用。",
        )
        .new_test(),
        Item::new(
            "weapons.pickup",
            "给到",
            "给自己：武器进背包。放地上：作为可以走上去捡的掉落物放在你脚下。不保存在 ghst-trainer.ini：每次进入游戏都会恢复默认值。左右键或回车切换。",
            Kind::Choice(&GIVE_TO),
        )
        .pinned(),
        action(
            "weapons.loadout",
            "发放装备",
            "ghst-trainer.ini 里设定的武器（或手枪、步枪、霰弹枪和冲锋枪），带弹药；给到设为放地上时就作为掉落物。",
        )
        .pinned(),
    ];
    for ((id, _, _), label) in WEAPON_SETS.into_iter().zip(WEAPON_SET_CHOICES) {
        items.push(
            action(
                id,
                label,
                "游戏自带的作弊武器套装，直接发给你（ViceMenu 的做法）。",
            )
            .pinned()
            .new_test(),
        );
    }
    let mut last = "";
    for w in WEAPONS {
        if w.group != last {
            last = w.group;
            items.push(Item::header(
                leak(format!("hdr.weapon.{}", group_key(w.group))),
                w.group,
            ));
        }
        let id = leak(format!("{WEAPON_PREFIX}{:08x}", w.hash));
        let help = leak(format!(
            "{}：装备到身上，附带 250 发弹药。左右键翻页。",
            w.group
        ));
        items.push(Item::new(id, w.name, help, Kind::Action));
    }
    items
}

fn current_vehicle_items() -> Vec<Item> {
    vec![
        Item::new(
            "vehicles.spawn_mode",
            "生成方式",
            "在你前面：生成的载具出现在你前方。坐进车里：你会被放进驾驶座并启动引擎，可以直接开走（船在你附近的水面上，飞机在地面上；拖车和火车车厢总是留在前面）。对所有生成列表（载具、摩托车、船只、飞机）都生效。不保存在 ghst-trainer.ini：每次进入游戏都会恢复默认值。左右键或回车切换。",
            Kind::Choice(&SPAWN_MODES),
        )
        .hide_when_searching()
        .new_ok()
        .new_test(),
        Item::header("hdr.vehicle.current", "当前载具").hide_when_searching(),
        action(
            "vehicle.flip",
            "翻正",
            "把它翻回轮子上。",
        )
        .hide_when_searching()
        .new_test(),
        action("vehicle.boost", "推进", "把它往前推出去。")
            .hide_when_searching()
            .new_test(),
        toggle(
            "vehicle.god",
            "载具无敌",
            "你所在的车不受伤害。",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.engine",
            "引擎",
            "启动或关闭引擎；关掉后一直保持关闭。",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.power",
            "更强动力",
            "极速和牵引力提高一半。",
        )
        .hide_when_searching(),
        page(
            "go.vehicle_more",
            "更多载具选项",
            "氮气、碾压、车门、车灯、轮胎、改装等等。",
            VEHICLE_MORE,
        )
        .hide_when_searching()
        .new_test(),
        Item::header("hdr.vehicle.spawn", "生成"),
    ]
}

const fn toggle(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Toggle)
}
const fn action(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Action)
}
const fn page(id: Id, label: &'static str, help: &'static str, to: usize) -> Item {
    Item::new(id, label, help, Kind::Submenu(to))
}

/// The pages; the first nine are the icon tabs.
pub fn pages() -> Vec<Page> {
    let mut pages = vec![
        Page {
            title: "",
            items: Vec::new(),
            searchable: false,
            tab: false
        };
        PAGES
    ];
    let mark_tab = |p: &mut Page, title: &'static str, items: Vec<Item>, searchable: bool| {
        p.title = title;
        p.items = items;
        p.searchable = searchable;
        p.tab = true;
    };
    mark_tab(
        &mut pages[PLAYER],
        "玩家",
        vec![
            toggle("player.god", "无敌", "任何东西都伤不到你。").new_ok().new_test(),
            toggle("player.never_wanted", "永不通缉", "警察永远不会来找你。").new_test(),
            action(
                "player.heat_clear",
                "清除通缉",
                "甩掉警察并清除热度：你的警察事件记录、警方对你和你的载具的档案，以及警方报告（worldsmith（worldsmithh）的做法）。",
            )
            .new_ok()
            .new_test(),
            action("player.heal", "治疗", "生命和各项状态回满（用游戏的 native；没补满时用作弊码）。").new_test(),
            toggle("player.ammo", "无限弹药", "不用换弹，子弹也永远打不完。").new_test(),
            page("go.money", "金钱（线上/风险）", "预设金额，点一下立刻加上；超过 $20,000 时会先解除钱包上限。除非在 ghst-trainer.ini 的 [risky] 下写 money = no，否则默认开启。", MONEY).new_test(),
            toggle("player.stamina", "无限体力", "奔跑和游泳不会累。"),
            toggle("player.fast_run", "快速奔跑", "冲刺速度提高一半。").new_test(),
            toggle("player.proof_bullet", "防弹", "枪打不动你。"),
            toggle("player.proof_fire", "防火", "火烧不到你。"),
            toggle("player.proof_explosion", "防爆", "爆炸伤不到你。"),
            toggle("player.proof_fall", "无摔伤", "摔下来不掉血。"),
            toggle("player.no_ragdoll", "不倒地", "被打中也站得住。").new_test(),
            page("go.character", "角色", "扮演游戏里任意行人。打字可筛选列表。", CHARACTER),
            Item::new(
                "player.relationship",
                "关系状态",
                "固定杰森与露西亚的关系（1-4），或交回剧情。",
                Kind::Choice(&RELATIONSHIP_LABELS),
            ),
            Item::new(
                "player.criminal",
                "犯罪状态",
                "固定杰森与露西亚的犯罪档案（1-4），或交给剧情。",
                Kind::Choice(&CRIMINAL_LABELS),
            ),
            Item::new(
                "player.wanted",
                "通缉等级",
                "设置通缉等级（0-6 星）；立即生效。",
                Kind::Number { min: 0.0, max: 6.0, step: 1.0, decimals: 0, suffix: "" },
            )
            .new_test(),
            Item::header("hdr.player.more", "更多（v0.4.0）"),
            toggle("more.invisible", "隐身", "没人看得见你。").new_ok(),
            toggle("more.police_ignore", "警察无视你", "警察装作没看见你。").new_test(),
            toggle("more.everyone_ignore", "所有人无视你", "没人对你作出反应。").new_ok(),
            toggle("more.super_jump", "超级跳", "跳得又高又远。").new_ok(),
            toggle("more.noclip", "穿墙飞行", "穿过一切：W/S 沿视线前后，空格/Ctrl 上下，Shift 加速。").new_ok(),
            toggle("more.freeze", "原地冻结", "谁也别想推动你。").new_ok(),
            toggle("more.breath", "长呼吸", "水下能憋很久。").new_ok(),
            action("more.armour", "补满状态与护甲", "生命、体力、护甲全部拉满。").new_ok(),
            toggle("player.regen", "生命回复", "开启后生命会自动回复：受伤时每半秒回复最大值的 5%。用的是游戏自己的生命 native。").new_test(),
            page("go.attributes", "属性", "露西亚和杰森的属性等级（gta6master 的做法）。", ATTRIBUTES).new_test(),
        ],
        false,
    );
    pages[CHARACTER] = Page {
        title: "角色",
        items: character_items(),
        searchable: true,
        tab: true,
    };
    pages[WEAPONS_PAGE] = Page {
        title: "武器",
        items: weapon_items(),
        searchable: true,
        tab: true,
    };
    let extra = EXTRA_MODELS
        .get()
        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let split = by_class(vehicle_items(extra.into_iter()));
    let mut vehicles = current_vehicle_items();
    vehicles.extend(split.vehicles);
    pages[VEHICLES_PAGE] = Page {
        title: "载具",
        items: vehicles,
        searchable: true,
        tab: true,
    };
    pages[MOTORBIKES_PAGE] = Page {
        title: "摩托车",
        items: split.motorbikes,
        searchable: true,
        tab: true,
    };
    pages[BOATS_PAGE] = Page {
        title: "船只",
        items: split.boats,
        searchable: true,
        tab: true,
    };
    pages[AIRCRAFT_PAGE] = Page {
        title: "飞机",
        items: split.aircraft,
        searchable: true,
        tab: true,
    };
    pages[TELEPORT] = Page {
        title: "传送",
        items: vec![
            action(
                "world.waypoint",
                "传送到导航点",
                "把你送到地图上的导航点。v0.5.4：你在开汽车、摩托或卡车时它会跟着你（Larp 上也一样），船会放到导航点附近的开阔水面上（没有水就拒绝）。你是乘客、在飞机或火车上时不行。改写自 kk-nice 的 PR #18。",
            )
            .new_test(),
            action(
                "teleport.vehicle_waypoint",
                "把载具传送到导航点",
                "当你驾驶地面载具（汽车、摩托、卡车；不含船、飞机或火车）时：把车连同你一起挪到离地图导航点最近的道路节点上，朝向道路、贴着地面、速度为 0。没有导航点、你没在开地面载具、或找不到路时会说明（此时不会移动你）。日志里有 tpveh: 开头的行。",
            )
            .new_ok()
            .new_test(),
            action("teleport.save", "保存位置", "记住你现在在哪。"),
            action(
                "teleport.load",
                "已保存的位置",
                "回到记住的那个地方。",
            ),
            action(
                "teleport.undo",
                "撤销传送",
                "回到上一次传送之前的位置（任何传送行都算）。再按一次回到你撤销前的位置。只移动你，不移动载具。",
            )
            .new_test(),
            action("teleport.forward", "前进 10 米", "往前挪一小段。"),
            action(
                "more.tp_fwd50",
                "前进 50 米",
                "往前挪一大段（载具跟你一起）。",
            )
            .new_ok(),
            action("more.tp_up", "上升 10 米", "笔直向上。").new_ok(),
            action("more.tp_down", "下降 10 米", "笔直向下。").new_ok(),
            action(
                "more.tp_other",
                "去另一个主角那里",
                "到杰森或露西亚身边——你现在不是的那个。",
            )
            .new_ok(),
            action(
                "more.bring_other",
                "把另一主角带过来",
                "把另一个人带到你身边。",
            )
            .new_ok(),
            action(
                "more.tp_save2",
                "保存位置 2",
                "把这个地方记在第 2 个槽位。",
            )
            .new_ok(),
            action("more.tp_load2", "位置 2", "回到第 2 个槽位。").new_ok(),
            action(
                "more.tp_save3",
                "保存位置 3",
                "把这个地方记在第 3 个槽位。",
            )
            .new_ok(),
            action("more.tp_load3", "位置 3", "回到第 3 个槽位。").new_ok(),
        ],
        searchable: false,
        tab: true,
    };
    let mut world = Vec::new();
    // v0.5.5: Clear area first (acedeeno's most-used row on this page).
    world.push(action(
        "world.clear_area",
        "清理周围",
        "清掉你周围的车辆和人群。",
    ));
    // v0.5.5 (acedeeno): traffic and pedestrians, each on/off with its own level, right after Clear area. Not kept in
    // the ini: every start both are on at Medium, the game's own density, and nothing is overridden until a row changes.
    world.extend([
        toggle(
            "more.traffic_on",
            "车流",
            "开启：车流照常，按“车流密度”的档位。关闭：完全没有车流。每次启动都默认开启（不保存在 ini）。",
        )
        .new_test(),
        Item::new(
            "more.traffic_level",
            "车流密度",
            "开启车流时：低（0.3 倍）、中（1 倍，游戏原本）或高（2 倍）。每次启动都默认为中（不保存在 ini）。",
            Kind::Choice(&LEVEL_CHOICES),
        )
        .new_test(),
        toggle(
            "more.peds_on",
            "行人",
            "开启：行人照常走动，按“行人密度”的档位。关闭：完全没有随机行人。每次启动都默认开启（不保存在 ini）。",
        )
        .new_test(),
        Item::new(
            "more.peds_level",
            "行人密度",
            "开启行人时：低（0.3 倍）、中（1 倍，游戏原本）或高（2 倍）。每次启动都默认为中（不保存在 ini）。",
            Kind::Choice(&LEVEL_CHOICES),
        )
        .new_test(),
    ]);
    for ((id, _, hour), label) in TIMES.into_iter().zip(TIME_LABELS) {
        world.push(action(
            id,
            label,
            leak(format!("把时间设为 {hour}:00。")),
        ));
    }
    world.extend([
        toggle("time.paused", "冻结时间", "时钟停住不走。"),
        page("go.weather", "天气", "挑一种天气。", WEATHER),
        toggle("world.slow", "慢动作", "一切都以 0.3 倍速运行。").new_test(),
        action("world.skip_mission", "跳过任务", "通过并跳过当前剧情任务。需要“允许修改任务脚本”。").new_test(),
        toggle("world.skip_checkpoint", "失败时跳过检查点", "任务失败画面总是显示“跳过检查点”。需要“允许修改任务脚本”；要等一个任务。")
            .new_test(),
        action("world.skip_cutscene", "跳过过场", "跳过当前过场动画（允许修改任务脚本时会强制生效）。").new_test(),
        toggle(
            "world.mission_patches",
            "允许修改任务脚本",
            "“跳过任务”和“失败时跳过检查点”需要它（也让“跳过过场”能强制生效）。和设置页是同一个开关；默认关闭。",
        )
        .new_test(),
        page("go.time", "时间", "任意整点、前后一小时、跟随电脑时钟。", TIME),
        action("world.inspect", "检视", "把修改器看到的你和世界写进 ghst-trainer.log。"),
        action("world.companion", "生成同伴", "在你前方生成一个人，面向你。"),
        action("world.prop", "生成道具", "在你前方地面生成一个道具。"),
        action("world.look", "我在看什么", "你正前方是什么。"),
        action("more.sunrise", "日出", "把时间调到 6:00。").new_ok(),
        toggle("more.no_cops", "没有随机警察", "没有巡逻的警车。").new_ok(),
        toggle("more.no_trains", "没有随机列车", "没有列车。").new_ok(),
        toggle("more.no_boats", "没有随机船只", "没有船。").new_ok(),
        toggle("more.peds_flee", "人群逃跑", "所有人都躲着你跑。").new_ok(),
        Item::new("more.gravity", "重力", "所有东西的重力变轻。", Kind::Choice(&GRAVITY_CHOICES)).new_test(),
        Item::new("more.rain", "雨量", "雨下得多大。", Kind::Number { min: 0.0, max: 1.0, step: 0.25, decimals: 2, suffix: "" }).new_ok(),
        Item::new("more.wind", "风速", "风有多大。", Kind::Number { min: 0.0, max: 12.0, step: 1.0, decimals: 0, suffix: " m/s" }).new_ok(),
        action("more.clear_effects", "清除画面特效", "去掉画面滤镜。").new_ok(),
        action("more.stop_shake", "停止镜头晃动", "让镜头稳下来。").new_ok(),
        action("more.next_radio", "下一首电台", "切歌。").new_ok(),
        page("go.info", "信息", "坐标、速度、生命、通缉等级和帧率。", INFO).new_ok(),
    ]);
    pages[WORLD] = Page {
        title: "世界",
        items: world,
        searchable: false,
        tab: true,
    };
    pages[WEATHER] = Page {
        title: "天气",
        items: vec![
            Item::new(
                "weather.type",
                "天气",
                "挑一种天气；会一直保持到选“自然”。",
                Kind::Choice(&WEATHER_LABELS),
            ),
            action(
                "weather.natural",
                "自然",
                "天气重新按自己的周期变化。",
            ),
            toggle(
                "weather.freeze",
                "冻结天气",
                "天气不再变化。",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[TIME] = Page {
        title: "时间",
        items: vec![
            Item::new(
                "time.hour",
                "小时",
                "设置一天中的时间。游戏还在加载时不行。",
                Kind::Number {
                    min: 0.0,
                    max: 23.0,
                    step: 1.0,
                    decimals: 0,
                    suffix: ":00",
                },
            ),
            action("time.forward", "前进一小时", "往后一小时。"),
            action("time.back", "后退一小时", "往前一小时。"),
            toggle(
                "time.system",
                "跟随系统时间",
                "游戏时间跟随电脑时钟。",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[SETTINGS] = Page {
        title: "设置",
        items: vec![
            Item::new(
                "menu.scale",
                "菜单大小",
                "菜单相对画面高度的尺寸。",
                Kind::Number {
                    min: 0.6,
                    max: 1.6,
                    step: 0.05,
                    decimals: 2,
                    suffix: "x",
                },
            ),
            Item::new(
                "menu.side",
                "菜单位置",
                "菜单贴在画面哪一侧（默认右上）。",
                Kind::Choice(&SIDE_LABELS),
            ),
            Item::new(
                "menu.opacity",
                "面板不透明度",
                "玻璃底板有多实。90% 能在明亮场景里看清字。",
                Kind::Number {
                    min: 80.0,
                    max: 100.0,
                    step: 5.0,
                    decimals: 0,
                    suffix: "%",
                },
            ),
            Item::new(
                "menu.motion",
                "动效",
                "完整：所有动画都播；精简：只留选中底板；关闭：瞬间切换。",
                Kind::Choice(&MOTION_LABELS),
            ),
            toggle(
                "settings.mission_patches",
                "允许修改任务脚本",
                "默认关闭。“跳过任务”和“失败时跳过检查点”会改剧情脚本字节，可能和其他 mod 冲突。",
            ),
            toggle(
                "settings.previews",
                "预览图",
                "默认开启。高亮载具或武器行时，菜单下方会显示一个图片框。图片是 DLL 旁的 ghst-previews\\vehicles\\<模型名> 和 ghst-previews\\weapons\\<名字> 里的 PNG 或 JPG 文件。图片包是发布页上单独的可选下载（ghst-previews.zip）：解压到 mods 文件夹，就能得到 mods\\ghst-previews\\... 这个框本身不生成任何东西（下面的「幽灵预览」才是游戏里的副本）。",
            )
            .new_ok()
            .new_test(),
            toggle(
                "settings.ghost",
                "幽灵预览",
                "默认开启。浏览生成列表（载具、摩托车、船只、飞机）时，一个半透明、静止的高亮载具副本站在你前方：没有碰撞、不会受伤、不会旋转，一次只有一个。离开列表、关菜单、上车、死亡或读档，以及生成真正的车时，它都会消失。它是直接做出来的，不经过游戏的载具作弊，所以你上次生成的载具会保留。火车没有幽灵预览。不保存在 ghst-trainer.ini：每次进入游戏都会恢复默认值。",
            )
            .new_ok()
            .new_test(),
            action(
                "settings.badges",
                "星标",
                "绿星：新增且已验证。橙星：新增或修好，请在游戏里试。红星：失效。灰星：待定（在等某个东西）。可以同时出现。",
            )
            .new_test(),
            action("settings.about", "关于", "这个菜单是什么。"),
        ],
        searchable: false,
        tab: true,
    };
    pages[VEHICLE_MORE] = Page {
        title: "更多载具选项",
        items: vec![
        action("more.veh_fix_tyres", "修补轮胎", "补好每一条爆掉的轮胎。").new_test(),
        toggle("more.veh_tyres", "防弹轮胎", "轮胎不会爆。").new_ok(),
        toggle(
            "more.veh_autorepair",
            "自动修理",
            "每次启动游戏都默认开启（在这里关掉后会保持关闭，保存在 ghst-trainer.ini 的 auto_repair）。让你所在的车保持完好、打不坏：一受伤就修好（每秒最多一次），无敌，轮胎不会爆。你自己的无敌模式是独立的，默认关闭。",
        )
        .new_ok()
        .new_test(),
        toggle("more.veh_invisible", "载具隐身", "没人看得见你所在的车。").new_ok(),
        toggle("more.veh_seatbelt", "安全带", "不会从摩托车上摔下来，也不会从挡风玻璃飞出去。").new_ok(),
        action("more.veh_doors_open", "开车门", "打开所有车门。").new_ok(),
        action("more.veh_doors_shut", "关车门", "关上所有车门。").new_ok(),
        action("more.veh_lock", "锁车门", "锁住这辆车。").new_ok(),
        action("more.veh_unlock", "解锁车门", "解锁这辆车。").new_ok(),
        toggle("more.veh_spawn_clean", "清理生成的车辆", "默认开启。修改器生成的车辆出来时不是赃车、归你所有、已解锁，并且已移除追踪器部件，目的是让喷漆店能登记它（尚未在游戏里确认）。测一下：日志会写出它读到的值（以 spawnclean: 开头的行）。").new_ok().new_test(),
        action("more.veh_remove_tracker", "移除追踪器", "把你所在车辆的追踪器部件拆掉，并标记为不是赃车、归你所有。测一下：看追踪器图标是否消失。").new_ok().new_test(),
        action("more.veh_register", "登记载具", "把你所在的车标记成你的：不是赃车、归你所有、解锁、移除追踪器，并设置游戏的所有权标记（worldsmith（worldsmithh）的做法）。自 v0.5.5 起还会把这辆车连到你已拥有的同型号车库记录上（“我的车”用的那个连接），因为只设之前的标志会让改装店仍说它没登记。如果你没有同型号的车，就没有记录可连。尚未测试，可能没用。日志里有 register: 行。").new_ok().new_test(),
        Item::new("more.veh_lights", "车灯", "大灯正常、常亮或关闭（关闭用的是旧作的值，请试一下）。", Kind::Choice(&LIGHT_LABELS)).new_test(),
        action("more.veh_windows_down", "降下车窗", "把所有车窗降下来。").new_test(),
        action("more.veh_windows_up", "升起车窗", "把所有车窗升上去。").new_test(),
        action("more.veh_jump", "载具跳跃", "把车往上弹起来。").new_ok(),
        action("more.veh_stop", "立即停车", "让车立刻停死。").new_ok(),
        Item::new("more.veh_power", "动力倍率", "你所在的车用游戏的作弊动力提升（1 倍为原厂）。", Kind::Number { min: 1.0, max: 50.0, step: 1.0, decimals: 0, suffix: "x" }).new_test(),
        Item::new("more.veh_speed_limit", "极速上限", "限制车速；0 表示不限。", Kind::Number { min: 0.0, max: 100.0, step: 5.0, decimals: 0, suffix: " m/s" }).new_test(),
        Item::new("more.veh_dirt", "脏污程度", "车有多脏（0 干净，15 最脏）。", Kind::Number { min: 0.0, max: 15.0, step: 1.0, decimals: 0, suffix: "" }).new_ok(),
        action("more.veh_enter_nearest", "上最近的车", "钻进 50 米内最近一辆车的驾驶座。").new_ok(),
        action("more.veh_explode", "炸掉载具", "炸掉你所在的车（先下车）。").new_ok(),
        toggle("more.nos", "氮气", "开启后，在车里按住氮气键（默认左 Shift；ghst-trainer.ini 里的 nos_key）就加速。").new_test(),
        Item::new("more.nos_strength", "氮气强度", "氮气推得多猛。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        toggle("more.juggernaut", "碾压模式", "开车时：你的车不受伤害，并把 8 米内撞到的车推开。v0.4.6：先把那辆车唤醒再推；日志会记录它做了什么。").new_test(),
        Item::new("more.juggernaut_strength", "碾压强度", "把别的车推飞多狠（碾压模式开启时生效）。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        page("go.customize", "改装", "氮气、性能、喷漆、贴膜、霓虹、轮毂和轮圈（你所在的车）。", CUSTOMIZE).new_test(),
        Item::header("hdr.vehicle.mycars", "我的车"),
        action("garage.list", "列出我的车", "只读：把你拥有的车（型号、车库槽位、记录）以及数量写进 ghst-trainer.log（以 garage: 开头），并在底栏显示数量。什么都不改。这是 worldsmith（worldsmithh）读车库的方式，为 GHST 重写的。").new_ok().new_test(),
        action("garage.spawn_all", "把我的车全生成在周围", "把你拥有的每一辆车（最多 40 辆）围着你排成一圈，间距按数量平分，车头朝中间：每帧生成几辆，先加载每个型号。每一辆都是直接做出来的（像幽灵预览做车那样），所以你上一次生成的载具会保留，然后再连到它的车库记录，让它成为你的车并保留外观；游戏拒绝连接的，仍然是同一个型号。用「清除我生成的车」可以移除它们。先备份存档。").new_ok().new_test(),
        action("garage.clear", "清除我生成的车", "移除「把我的车全生成在周围」做出来、现在还存在的车（不是你正坐着的那辆）。不会动你的车库列表。").new_ok().new_test(),
        Item::header("hdr.vehicle.fuel", "燃油与仪表"),
        action("fuel.refuel", "加油", "把你所在车辆的油箱加满（游戏自己的燃油 native，Kerosene 的做法）。").new_ok().new_test(),
        toggle("fuel.infinite", "无限燃油", "你所在车辆的油箱不会消耗；你离开的那辆车会重新耗油，关掉这个开关后这辆也会。").new_ok().new_test(),
        toggle("vehicle.speedo", "速度表", "开启后，当你坐在车里且菜单关闭时，游戏右下角会显示一个小速度面板（英里/小时）。用的是游戏自己的速度读数。").new_ok().new_test(),
        Item::header("hdr.vehicle.unlocks", "解锁"),
        action("unlock.all", "解锁全部车辆部件与武器", "解锁游戏因比赛、挑战或剧情而锁着的车辆部件、武器和附件，在改装店和枪店里可以买到（Octane 的做法：游戏自己的奖励例程）。不会完成你的挑战；付费版物品不动。只在 Octane 的模拟器里测过，没在游戏里试过：先备份存档。读取存档后会重新锁上。").new_ok().new_test(),
        toggle("unlock.keep", "保持解锁", "开启后每 10 秒检查一次，把读取存档后重新锁上的再解开。关掉就停止检查；已经解开的会保持到下次读取存档。").new_ok().new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[CUSTOMIZE] = Page {
        title: "改装",
        items: vec![
            toggle(
                "more.nitrous",
                "氮气改装",
                "给你所在的车装上游戏的氮气部件，并在开启期间保持满气（gta6master 的做法）。",
            )
            .new_test(),
            Item::header("hdr.custom.performance", "性能"),
            action("custom.max_all", "性能全满", "给你所在的车装上最好的引擎（升级第 4 阶段）和变速箱（第 3 级）部件。游戏只接受为这辆车做的部件，会拒绝其它车型的。部件 id：ViceHook；名称：Kerosene。").new_ok().new_test(),
            Item::new("custom.engine", "引擎", "按编号给你所在的车选引擎部件（很多属于某个型号的套件；不合的会被游戏拒绝）。左右键切换，立刻生效。", Kind::Choice(&ENGINE_LABELS)).new_ok().new_test(),
            Item::new("custom.transmission", "变速箱", "给你所在的车选变速箱部件。", Kind::Choice(&TRANSMISSION_LABELS)).new_ok().new_test(),
            Item::new("custom.brakes", "刹车", "按编号给你所在的车选刹车部件（还没试过每个部件的具体效果）。", Kind::Choice(&BRAKE_LABELS)).new_ok().new_test(),
            Item::new("custom.suspension", "悬挂", "按编号给你所在的车选悬挂部件（还没试过每个部件的具体效果）。", Kind::Choice(&SUSPENSION_LABELS)).new_ok().new_test(),
            Item::header("hdr.custom.cosmetics", "外观"),
            Item::new("custom.primary", "主色", "给你所在的车选游戏的主色喷漆（预调色）；会替换掉原来的漆。", Kind::Choice(&PAINT_1_LABELS)).new_ok().new_test(),
            Item::new("custom.secondary", "副色", "游戏的副色喷漆（预调色）。", Kind::Choice(&PAINT_2_LABELS)).new_ok().new_test(),
            Item::new("custom.paint3", "第三色", "游戏的第三色喷漆（预调色：多数车上用作饰条或条纹）。", Kind::Choice(&PAINT_3_LABELS)).new_ok().new_test(),
            Item::new("custom.tint", "车窗贴膜", "游戏的车窗贴膜。", Kind::Choice(&TINT_LABELS)).new_ok().new_test(),
            Item::new("custom.neon_colour", "霓虹套件", "给你所在的车装这个颜色的霓虹套件：游戏的霓虹会同时点亮所有分区。在 ViceHook 的测试里能在车辆的部件清单上看到；发光本身还没有图片确认。", Kind::Choice(&NEON_LABELS)).new_ok().new_test(),
            Item::new("custom.wheels", "轮毂样式", "游戏的轮毂样式（没有名字，按编号）。", Kind::Choice(&WHEEL_LABELS)).new_ok().new_test(),
            page("go.rims", "轮圈", "游戏里全部轮圈，按商店名译为中文列出（475 个）。打字可按英文原名筛选。", RIMS_PAGE).new_ok().new_test(),
            action("custom.random", "随机改装", "随机选主色、副色、贴膜、轮毂样式和轮圈。").new_ok().new_test(),
            action("custom.stock", "原厂", "拆掉自游戏启动以来 GHST 装在你所在车上的部件。它无法恢复在 GHST 之外改过的部件的原厂外观，而且游戏的移除 native 会忽略某些部件，那些部件会留在车上。尚未测试，可能没用。").new_test(),
            toggle("custom.neon_front", "前部霓虹", NEON_ZONE_HELP).new_test(),
            toggle("custom.neon_sides", "侧部霓虹", NEON_ZONE_HELP).new_test(),
            toggle("custom.neon_rear", "后部霓虹", NEON_ZONE_HELP).new_test(),
            action("custom.light_colour", "灯光颜色", "在你所在的车上来回切换车头灯贴膜部件（车头灯贴膜槽）。v0.4.2 的做法会让游戏崩溃，已不再使用。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.livery", "涂装", "在你所在的车上来回切换涂装和贴膜。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.body", "车身部件", "在你所在的车上来回切换车身、造型、翼子板、后备箱和空气动力部件。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.plates", "车牌", "在你所在的车上来回切换车牌样式。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.horn", "喇叭", "在你所在的车上来回切换这个型号名称里带 horn 的部件。对比过的菜单里没有喇叭行，游戏文件也没有命名喇叭槽，所以这只是猜测。尚未测试，可能没用。").new_test(),
            action("custom.siren", "警笛", "在你所在的车上来回切换警笛、灯条和警笛声音部件；如果这个型号没有，会尝试 Kerosene 的四个警车警笛部件（MIT）。因为添加 native 在警车套件之外会拒绝它们，Kerosene 通过游戏内部的添加例程装上，所以可能装不上。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.tires", "轮胎", "在你所在的车上来回切换轮胎。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.spoiler", "扰流板", "在你所在的车上来回切换扰流板。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.bumpers", "保险杠", "在你所在的车上来回切换前保险杠和后保险杠。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.hood", "引擎盖", "在你所在的车上来回切换引擎盖。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.skirts", "侧裙", "在你所在的车上来回切换侧裙。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.exhaust", "排气管", "在你所在的车上来回切换排气管。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.roof", "车顶", "在你所在的车上来回切换车顶。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.interior", "内饰", "在你所在的车上来回切换内饰。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.seats", "座椅", "在你所在的车上来回切换座椅。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.tail_tint", "尾灯贴膜", "在你所在的车上来回切换尾灯贴膜。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
            action("custom.pearlescent", "珠光漆", "在你所在的车上来回切换珠光漆。每按一次会装上这辆车在这个型号套件里的下一个同类部件（列表来自 Octane，MIT；槽位来自游戏，Kerosene 的做法，MIT），并拆掉上一次按下的部件。尚未测试，可能没用：游戏会拒绝某些部件，日志会说明是哪些（custom: 行）。").new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[RIMS_PAGE] = Page {
        title: "轮圈",
        items: crate::parts_data::RIMS
            .iter()
            .zip(crate::parts_data::RIMS_EN)
            .map(|(&(name, part), name_en)| {
                Item::new(
                    leak(format!("{RIM_PREFIX}{part:08X}")),
                    name,
                    "给你所在的车装上这些轮圈（游戏的添加 native）。打字可按英文原名筛选。",
                    Kind::Action,
                )
                .alias(name_en)
                .new_ok()
                .new_test()
            })
            .collect(),
        searchable: true,
        tab: false,
    };
    pages[INFO] = Page {
        title: "信息",
        items: vec![
            action(
                "info.position",
                "坐标",
                "你在哪，写在底栏和日志里。",
            )
            .new_ok(),
            action("info.speed", "速度", "你（或你的车）跑多快。").new_ok(),
            action("info.health", "生命", "你当前生命占上限多少。").new_ok(),
            action(
                "info.wanted",
                "通缉等级",
                "你的通缉等级和上限。",
            )
            .new_ok(),
            action(
                "info.fps",
                "帧率",
                "游戏每秒更新多少次，按修改器的计数。",
            )
            .new_ok(),
        ],
        searchable: false,
        tab: false,
    };
    let mut attributes = Vec::new();
    for (c, who) in ["露西亚", "杰森"].iter().enumerate() {
        attributes.push(Item::header(leak(format!("hdr.attr.{c}")), who));
        for (a, name) in ATTRIBUTE_CHOICES.iter().enumerate() {
            attributes.push(
                Item::new(
                    leak(format!("attr.{c}.{a}")),
                    name,
                    leak(format!(
                        "{who}的{name}等级，0-100（角色进度，立即生效）。"
                    )),
                    Kind::Number {
                        min: 0.0,
                        max: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "",
                    },
                )
                .new_test(),
            );
        }
    }
    pages[ATTRIBUTES] = Page {
        title: "属性",
        items: attributes,
        searchable: false,
        tab: false,
    };
    pages[MONEY] = Page {
        title: "金钱",
        items: MONEY_PRESETS
            .iter()
            .map(|&(id, label, _)| {
                action(
                    id,
                    label,
                    "线上/风险。立刻给剧情现金加上这么多，走游戏自带的背包奖励（gta6master 的做法）。先备份存档。如果加完会超过游戏 $20,000 的钱包上限，会先解除上限（提到 $2,147,483,647），和 v0.4.9 的“无钱包上限”是同一种安全写入：只在那一项是 $20,000 或已提升过的值时才写。除非在 ghst-trainer.ini 的 [risky] 下写 money = no，否则默认开启；仅剧情模式；每一步都写日志（money: 行）。",
                )
                .new_ok()
                .new_test()
            })
            .chain(std::iter::once(
                action(
                    "money.status",
                    "钱包与银行状态",
                    "显示你手上的现金（钱包）、藏钱、银行和合计，用游戏自带的余额读取函数（KillianG 的 gta6-mod-sdk，MIT；读取前会先校验函数字节）。只读：什么都不改，所以不需要 money = yes。",
                )
                .new_ok()
                .new_test(),
            ))
            .chain(std::iter::once(Item::header("hdr.money.buckme", "BuckMe 银行")))
            .chain(BUCKME_PRESETS.iter().map(|&(id, label, _)| {
                action(
                    id,
                    label,
                    "先备份存档。通过游戏自己的存入交易把这么多钱打进你的 BuckMe 银行账户（游戏付钱时用的交易：Octane 与 Kerosene 的做法），从不直接写余额。超过账户上限的部分不会加上。仅剧情模式；在 ghst-trainer.ini 的 [risky] 下写 money = no 时关闭；日志里有 bank: 行。",
                )
                .new_ok()
                .new_test()
            }))
            .collect(),
        searchable: false,
        tab: false,
    };
    let _ = TABS;
    // v0.5.7: rows that likely can't work under SixM (6M) get the orange star and a note; none is disabled.
    crate::sixm::mark(&mut pages);
    pages
}

/// The backend: the menu's own settings, else the game actions.
pub struct Leonida {
    pub game: Box<dyn GameActions>,
}

impl Leonida {
    pub fn new(game: Box<dyn GameActions>) -> Leonida {
        Leonida { game }
    }
}

/// Rows the menu answers itself.
fn menus_own(id: Id) -> bool {
    id.starts_with("go.")
        || matches!(
            id,
            "menu.scale"
                | "menu.side"
                | "menu.opacity"
                | "menu.motion"
                | "settings.mission_patches"
                | "world.mission_patches"
                | "settings.previews"
                | "settings.ghost"
                | "vehicles.spawn_mode"
                | "settings.about"
                | "settings.badges"
        )
}

impl Backend for Leonida {
    fn value(&self, id: Id) -> Value {
        match id {
            "menu.scale" => Value::Number(f64::from(knobs::MENU_SCALE.get())),
            "menu.side" => {
                Value::Index(knobs::MENU_SIDE.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "menu.opacity" => Value::Number((f64::from(knobs::MENU_OPACITY.get()) * 100.0).round()),
            "menu.motion" => {
                Value::Index(knobs::MENU_MOTION.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "settings.mission_patches" | "world.mission_patches" => {
                Value::Bool(crate::config::mission_patches())
            }
            "weapons.pickup" => Value::Index(usize::from(crate::config::weapon_pickups())),
            "settings.previews" => {
                Value::Bool(knobs::PREVIEWS.load(std::sync::atomic::Ordering::Relaxed))
            }
            "settings.ghost" => Value::Bool(crate::config::ghost_preview()),
            "vehicles.spawn_mode" => Value::Index(usize::from(crate::config::spawn_inside())),
            id if menus_own(id) => Value::None,
            id => self.game.value(id),
        }
    }

    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        let result = self.set_row(id, value);
        crate::sixm::note_apply(id, &result);
        result
    }

    fn available(&self, id: Id) -> Result<(), String> {
        if menus_own(id) {
            Ok(())
        } else {
            self.game.available(id)
        }
    }
}

impl Leonida {
    fn set_row(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        match (id, value) {
            ("settings.previews", Value::Bool(on)) => {
                knobs::PREVIEWS.store(on, std::sync::atomic::Ordering::Relaxed);
                return Ok(Some(format!("预览图{}。", if on { "开" } else { "关" })));
            }
            ("settings.ghost", Value::Bool(on)) => {
                crate::config::set_ghost_preview(on);
                knobs::log(&format!(
                    "ghost: 幽灵预览{}",
                    if on { "开" } else { "关" }
                ));
                return Ok(Some(format!(
                    "幽灵预览{}。",
                    if on { "开" } else { "关" }
                )));
            }
            ("vehicles.spawn_mode", value) => {
                let inside = match value {
                    Value::Index(i) => i != 0,
                    Value::Bool(on) => on,
                    _ => !crate::config::spawn_inside(),
                };
                crate::config::set_spawn_inside(inside);
                knobs::log(&format!("spawnmode: {}", SPAWN_MODES[usize::from(inside)]));
                return Ok(Some(if inside {
                    "生成方式：坐进车里。你会在生成后被放进驾驶座并启动引擎。".to_owned()
                } else {
                    "生成方式：在你前面。载具会出现在你前方。".to_owned()
                }));
            }
            ("menu.scale", Value::Number(v)) => knobs::MENU_SCALE.set(v as f32),
            ("menu.side", Value::Index(i)) => {
                knobs::MENU_SIDE.store(u8::from(i != 0), std::sync::atomic::Ordering::Relaxed);
            }
            ("menu.opacity", Value::Number(v)) => {
                let v = (v / 100.0).clamp(0.80, 1.0) as f32;
                knobs::MENU_OPACITY.set(v);
            }
            ("menu.motion", Value::Index(i)) => {
                knobs::MENU_MOTION.store(i.min(2) as u8, std::sync::atomic::Ordering::Relaxed);
            }
            ("settings.mission_patches" | "world.mission_patches", Value::Bool(on)) => {
                crate::config::set_mission_patches(on);
                return Ok(Some(if on {
                    "任务脚本修改已开启：“跳过任务”和“失败时跳过检查点”现在可以改剧情脚本字节来跳过任务、失败时跳过检查点；可能和其他 mod 冲突。".to_owned()
                } else {
                    "任务脚本修改已关闭：“跳过任务”和“失败时跳过检查点”又变灰了。".to_owned()
                }));
            }
            ("settings.badges", _) => {
                return Ok(Some("星标：绿星＝新增且已验证；橙星＝新增或修好，请在游戏里试；红星＝失效；灰星＝待定（在等某个东西）。可以同时出现。".into()));
            }
            ("settings.about", _) => {
                return Ok(Some(format!(
                    "GHST Trainer 中文版 {}：VIctory-NVIDIA 的 VIper 式修改器菜单。F4 开关；方向键或小键盘移动，回车或 5 选择，退格或 0 返回。仅限单机。GPL-3.0-or-later。",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            ("weapons.pickup", value) => {
                let on = match value {
                    crate::model::Value::Index(i) => i != 0,
                    crate::model::Value::Bool(on) => on,
                    _ => false,
                };
                return self
                    .game
                    .apply("weapons.pickup", crate::model::Value::Bool(on));
            }
            (id, value) if !menus_own(id) => return self.game.apply(id, value),
            _ => {}
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_traffic_and_pedestrian_rows_follow_clear_area_with_orange_stars() {
        use crate::model::Badge;
        let p = pages();
        let ids: Vec<&str> = p[WORLD].items.iter().map(|i| i.id).collect();
        assert_eq!(
            &ids[..5],
            [
                "world.clear_area",
                "more.traffic_on",
                "more.traffic_level",
                "more.peds_on",
                "more.peds_level"
            ]
        );
        for id in &ids[1..5] {
            let item = p[WORLD].items.iter().find(|i| i.id == *id).unwrap();
            assert!(item.badge.has(Badge::TEST), "{id} has the orange star");
        }
        for id in [
            "more.population",
            "more.traffic",
            "more.peds",
            "more.no_npcs",
        ] {
            assert!(!ids.contains(&id), "{id} was replaced");
        }
        for id in ["more.no_cops", "more.no_trains", "more.no_boats"] {
            assert!(ids.contains(&id), "{id} stays");
        }
        assert_eq!(LEVEL_LABELS, ["Low", "Medium", "High"]);
        assert_eq!(LEVEL_CHOICES, ["低", "中", "高"]);
    }

    #[test]
    fn the_clean_car_rows_are_on_the_vehicle_page_with_both_stars() {
        use crate::model::Badge;
        let p = pages();
        for (id, label, kind) in [
            ("more.veh_spawn_clean", "清理生成的车辆", Kind::Toggle),
            ("more.veh_remove_tracker", "移除追踪器", Kind::Action),
            ("more.veh_register", "登记载具", Kind::Action),
        ] {
            let item = p[VEHICLE_MORE].items.iter().find(|i| i.id == id).unwrap();
            assert_eq!(item.label, label);
            assert_eq!(item.kind, kind);
            assert!(
                item.badge.has(Badge::NEW) && item.badge.has(Badge::TEST),
                "{id}"
            );
        }
    }

    #[test]
    fn the_neon_zones_are_enabled_with_orange_stars_and_the_neon_kit_is_orange() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        for (id, label) in [
            ("custom.neon_front", "前部霓虹"),
            ("custom.neon_sides", "侧部霓虹"),
            ("custom.neon_rear", "后部霓虹"),
        ] {
            let item = find(id);
            assert_eq!(item.label, label);
            assert!(
                item.badge.has(Badge::TEST) && !item.badge.has(Badge::PENDING),
                "{id}"
            );
        }
        let kit = find("custom.neon_colour");
        assert_eq!(kit.label, "霓虹套件");
        assert!(
            kit.badge.has(Badge::NEW)
                && kit.badge.has(Badge::TEST)
                && !kit.badge.has(Badge::PENDING)
        );
        let light = find("custom.light_colour");
        assert!(
            light.badge.has(Badge::TEST)
                && !light.badge.has(Badge::PENDING)
                && !light.badge.has(Badge::BROKEN)
        );
        let ids: Vec<_> = p
            .iter()
            .flat_map(|p| p.items.iter())
            .map(|i| i.id)
            .collect();
        assert!(!ids.contains(&"more.neon") && !ids.contains(&"more.light_colour"));
    }

    #[test]
    fn god_mode_is_the_new_name_of_invincibility_and_set_cash_has_both_stars() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        let god = find("player.god");
        assert_eq!(god.label, "无敌");
        assert!(god.badge.has(Badge::TEST));
        for (id, label, _) in MONEY_PRESETS {
            let row = find(id);
            assert_eq!(row.label, label);
            assert!(row.badge.has(Badge::NEW) && row.badge.has(Badge::TEST));
        }
        for gone in ["money.amount", "money.give", "money.set", "money.no_limit"] {
            assert!(
                !p.iter().flat_map(|p| p.items.iter()).any(|i| i.id == gone),
                "{gone} was removed from the Money page in v0.5.0"
            );
        }
        assert!(find("settings.badges").help.contains("灰星"));
    }
    use crate::actions::NotYet;
    use crate::model::{Input, Menu};

    #[test]
    fn every_submenu_points_at_a_page_and_ids_are_unique() {
        let pages = pages();
        let mut ids = std::collections::HashSet::new();
        for p in &pages {
            assert!(!p.title.is_empty() && !p.items.is_empty(), "{}", p.title);
            for item in &p.items {
                assert!(ids.insert(item.id), "{} twice", item.id);
                if let Kind::Submenu(to) = item.kind {
                    assert!(to < pages.len());
                }
            }
        }
        let tabs: Vec<_> = pages.iter().filter(|p| p.tab).map(|p| p.title).collect();
        assert_eq!(
            tabs,
            [
                "玩家",
                "角色",
                "武器",
                "载具",
                "摩托车",
                "船只",
                "飞机",
                "传送",
                "世界",
                "设置"
            ]
        );
        assert_eq!(pages.iter().filter(|p| p.tab).count(), TABS);
    }

    #[test]
    fn vipers_rows_are_there_in_vipers_order() {
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        assert_eq!(
            labels(PLAYER)[..13],
            [
                // v0.5.5: acedeeno's most-used rows first, in his order.
                "无敌",
                "永不通缉",
                "清除通缉",
                "治疗",
                "无限弹药",
                "金钱（线上/风险）",
                "无限体力",
                "快速奔跑",
                "防弹",
                "防火",
                "防爆",
                "无摔伤",
                "不倒地"
            ]
        );
        let vehicles = labels(VEHICLES_PAGE);
        // v0.5.3: Spawn mode is the first row of the Vehicles tab.
        assert_eq!(vehicles[0], "生成方式");
        let vehicles = &vehicles[1..];
        assert_eq!(vehicles[0], "当前载具");
        assert_eq!(
            &vehicles[1..6],
            [
                "翻正",
                "推进",
                "载具无敌",
                "引擎",
                "更强动力"
            ]
        );
        assert_eq!(vehicles[6], "更多载具选项");
        assert_eq!(vehicles[7], "生成");
        assert_eq!(
            labels(WORLD)[..15],
            [
                // v0.5.5: Clear area first, then the four traffic and pedestrian rows.
                "清理周围",
                "车流",
                "车流密度",
                "行人",
                "行人密度",
                "早晨",
                "正午",
                "傍晚",
                "深夜",
                "冻结时间",
                "天气",
                "慢动作",
                "跳过任务",
                "失败时跳过检查点",
                "跳过过场"
            ]
        );
        assert!(
            p[WEAPONS_PAGE].items.len() > 2 + WEAPONS.len(),
            "headers plus weapons"
        );
        assert_eq!(
            p[WEAPONS_PAGE].items.iter().filter(|i| !i.header).count(),
            // v0.5.5: plus Explosive bullets and One-shot kills, moved here from Player.
            // v0.5.5: plus Fully mod my gun.
            5 + WEAPON_SETS.len() + WEAPONS.len()
        );
        assert_eq!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .count()
                + p[MOTORBIKES_PAGE]
                    .items
                    .iter()
                    .filter(|i| !i.header)
                    .count()
                + p[BOATS_PAGE].items.len()
                + p[AIRCRAFT_PAGE].items.len(),
            crate::catalog::VEHICLES.len()
        );
    }

    #[test]
    fn the_character_page_lists_vipers_three_then_every_ped() {
        let p = pages();
        let items = &p[CHARACTER].items;
        assert_eq!(items[0].id, "swap.lead");
        assert_eq!(items[1].id, "swap.nearest");
        assert_eq!(items[2].id, "ped.yourself");
        assert_eq!(items[3].label, "Jason");
        assert_eq!(ped_hash(items[3].id), Some(peds::JASON));
        assert_eq!(items[4].label, "Lucia");
        assert_eq!(items[5].label, "Mandy");
        assert_eq!(items[6].label, "Vicki");
        assert_eq!(ped_hash(items[6].id), Some(peds::VICKI));
        assert_eq!(
            items.len(),
            3 + PEDS.len(),
            "Switch, nearest, Yourself + every catalog ped, Jason/Lucia/Mandy/Vicki not repeated"
        );
        for item in &items[..7] {
            assert!(
                item.badge.has(crate::model::Badge::NEW)
                    && item.badge.has(crate::model::Badge::TEST),
                "{}",
                item.id
            );
        }
        assert!(p[CHARACTER].searchable);
        assert!(p[VEHICLES_PAGE].searchable && p[WEAPONS_PAGE].searchable);
        assert!(!p[PLAYER].searchable);
        let hashes: Vec<_> = items.iter().filter_map(|i| ped_hash(i.id)).collect();
        assert_eq!(
            hashes.len(),
            hashes
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
    }

    #[test]
    fn no_boat_helicopter_or_plane_is_left_in_the_vehicles_tab_and_each_is_in_its_own() {
        use crate::classes::{AIRCRAFT, BOATS, Class, class_of};
        use crate::model::Badge;
        let p = pages();
        let models = |page: usize| -> Vec<&str> {
            p[page]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .map(|i| &i.id[MODEL_PREFIX.len()..])
                .collect()
        };
        let (mut cars, boats, air) = (
            models(VEHICLES_PAGE),
            models(BOATS_PAGE),
            models(AIRCRAFT_PAGE),
        );
        cars.extend(models(MOTORBIKES_PAGE));
        // What the game's category table says each of the 14 is (gta6master's export of it).
        let moved_boats = [
            "blade500",
            "clarion",
            "cretacean",
            "flatdeck",
            "fortune",
            "hemming",
            "nepa",
            "rhode",
            "tao",
            "torlan",
        ];
        let moved_air = ["216cstreamer", "crake", "dzy200", "dzy80"];
        for m in moved_boats {
            assert!(boats.contains(&m), "{m} is not in the Boats tab");
        }
        for m in moved_air {
            assert!(air.contains(&m), "{m} is not in the Aircraft tab");
        }
        assert!(!BOATS.is_empty() && !AIRCRAFT.is_empty());
        for m in &cars {
            assert_eq!(class_of(m), Class::Land, "{m} is in the Vehicles tab");
        }
        assert!(boats.iter().all(|m| class_of(m) == Class::Boat));
        assert!(
            air.iter()
                .all(|m| matches!(class_of(m), Class::Aircraft { .. }))
        );
        assert_eq!(boats.len(), BOATS.len());
        assert_eq!(air.len(), AIRCRAFT.len());
        for m in MOVED_IN_V0_4_8 {
            assert!(!cars.contains(&m), "{m} still in the Vehicles tab");
            let item = p
                .iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id[MODEL_PREFIX.len()..] == *m)
                .unwrap_or_else(|| panic!("{m} is in neither the Boats nor the Aircraft tab"));
            assert!(item.badge.has(Badge::TEST), "{m} is not starred orange");
        }
    }

    #[test]
    fn boats_and_aircraft_have_their_own_pages() {
        use crate::classes::{AIRCRAFT, BOATS};
        let p = pages();
        assert_eq!(p[BOATS_PAGE].items.len(), BOATS.len());
        assert_eq!(p[AIRCRAFT_PAGE].items.len(), AIRCRAFT.len());
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" && i.label == "Calder Dibnah")
        );
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .all(|i| i.help.contains("开放水域"))
        );
        assert!(
            p[AIRCRAFT_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.buzzard")
        );
        assert!(
            !p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" || i.id == "model.buzzard")
        );
        assert!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.trailerboats1")
        );
    }

    #[test]
    fn vehicle_and_weapon_rows_carry_what_the_title_needs() {
        let items = vehicle_items(["  Sanchez ", "mycar", "", "MYCAR"].into_iter());
        assert_eq!(items[0].id, "model.sanchez");
        assert_eq!(
            items[0].label, "sanchez",
            "the user's own list shows its names"
        );
        assert_eq!(items[1].id, "model.mycar");
        assert_eq!(
            items.iter().filter(|i| i.id == "model.sanchez").count(),
            1,
            "no repeat from the built-in list"
        );
        assert_eq!(items.len(), VEHICLES.len() + 1);
        let airbus = items.iter().find(|i| i.id == "model.airbus").unwrap();
        assert_eq!(airbus.label, "Whiffler Airport Bus");
        let duke = weapon_items()
            .into_iter()
            .find(|i| i.label == "Duke 1922")
            .unwrap();
        assert_eq!(weapon_hash(duke.id), Some(0x6370_1876));
        assert_eq!(weapon_hash("weapon.zz"), None);
        assert_eq!(weapon_hash("model.x"), None);
    }

    #[test]
    fn game_features_say_why_they_are_not_there() {
        let mut b = Leonida::new(Box::new(NotYet));
        let mut m = Menu::new(pages(), 11);
        m.handle(Input::Toggle, &mut b);
        let v = m.view(&b);
        assert_eq!(v.caption, "玩家");
        assert_eq!(v.tab, PLAYER);
        // v0.5.8: never greyed out; while the game is still loading, no star either
        assert!(v.rows[0].enabled && v.rows[0].badge == pages()[0].items[0].badge);
        assert!(v.footer_warns && v.footer.contains("ghst-trainer.log"));
        m.handle(Input::Select, &mut b);
        assert!(m.view(&b).footer.starts_with("不可用"));
    }

    #[test]
    fn the_menus_own_rows_work_without_the_game() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        let mut b = Leonida::new(Box::new(NotYet));
        assert!(b.available("menu.scale").is_ok());
        b.set("menu.scale", Value::Number(1.25)).unwrap();
        assert_eq!(b.value("menu.scale"), Value::Number(1.25));
        knobs::MENU_SCALE.set(1.0);
        assert!(
            b.set("settings.about", Value::None)
                .unwrap()
                .unwrap()
                .contains("F4")
        );
    }

    #[test]
    fn the_mission_patches_toggle_really_turns_them_on_and_off() {
        // v0.3.1 bug: the Settings toggle fell through to nothing, so Skip mission and Skip checkpoint stayed
        // dimmed whatever was picked (only the ini key worked).
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut b = Leonida::new(Box::new(NotYet));
        let line = b
            .set("settings.mission_patches", Value::Bool(true))
            .unwrap()
            .unwrap();
        assert!(crate::config::mission_patches());
        assert_eq!(b.value("settings.mission_patches"), Value::Bool(true));
        assert!(line.contains("跳过任务"), "{line}");
        b.set("settings.mission_patches", Value::Bool(false))
            .unwrap();
        assert!(!crate::config::mission_patches());
    }
}

#[cfg(test)]
mod duplicate_tests {
    use super::*;
    use crate::catalog::{VEHICLES, WEAPONS};
    use crate::peds::PEDS;
    use std::collections::HashMap;

    fn dups<T: std::hash::Hash + Eq + std::fmt::Debug + Clone>(
        items: impl Iterator<Item = T>,
    ) -> Vec<T> {
        let mut seen = HashMap::new();
        for i in items {
            *seen.entry(i).or_insert(0usize) += 1;
        }
        seen.into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(k, _)| k)
            .collect()
    }

    #[test]
    fn no_spawn_list_has_a_duplicate_hash_or_name() {
        assert_eq!(
            dups(VEHICLES.iter().map(|(_, m)| m.to_ascii_lowercase())),
            Vec::<String>::new(),
            "vehicle models"
        );
        assert_eq!(
            dups(VEHICLES.iter().map(|(n, _)| n.to_ascii_lowercase())),
            Vec::<String>::new(),
            "vehicle names"
        );
        assert_eq!(
            dups(WEAPONS.iter().map(|w| w.hash)),
            Vec::<u32>::new(),
            "weapon hashes"
        );
        assert_eq!(
            dups(WEAPONS.iter().map(|w| w.name.to_ascii_lowercase())),
            Vec::<String>::new(),
            "weapon names"
        );
        assert_eq!(
            dups(PEDS.iter().map(|p| p.hash)),
            Vec::<u64>::new(),
            "ped hashes"
        );
        assert_eq!(
            dups(PEDS.iter().map(|p| p.model.to_ascii_lowercase())),
            Vec::<String>::new(),
            "ped models"
        );
    }

    #[test]
    fn no_page_has_a_duplicate_row_label_or_id() {
        for page in pages() {
            // Labels are unique within a group (between two headers): the Attributes page lists the same four
            // attribute names under "露西亚" and under "杰森", which are different rows.
            let grouped = page.items.iter().scan(0usize, |g, i| {
                if i.header {
                    *g += 1;
                }
                Some((*g, i))
            });
            let labels = dups(
                grouped
                    .filter(|(_, i)| !i.header)
                    .map(|(g, i)| (g, i.label.to_ascii_lowercase())),
            );
            assert!(
                labels.is_empty(),
                "{}: duplicate row labels {labels:?}",
                page.title
            );
            let ids = dups(page.items.iter().map(|i| i.id));
            assert!(ids.is_empty(), "{}: duplicate row ids {ids:?}", page.title);
        }
    }

    /// v0.5.1: the spawn tabs (Vehicles with its class headers, Motorbikes, Boats, Aircraft) list every catalog model
    /// exactly once, each under the header of its game class, and no label twice on a tab.
    #[test]
    fn every_vehicle_is_listed_once_under_its_class() {
        use crate::classes::{Group, group_of};
        let p = pages();
        let spawn = [VEHICLES_PAGE, MOTORBIKES_PAGE, BOATS_PAGE, AIRCRAFT_PAGE];
        let mut all = Vec::new();
        for &page in &spawn {
            let mut header: Option<&str> = None;
            let mut labels = Vec::new();
            for i in &p[page].items {
                if i.header {
                    header = Some(i.id);
                    continue;
                }
                let Some(model) = i.id.strip_prefix(MODEL_PREFIX) else {
                    continue;
                };
                all.push(model);
                labels.push(i.label.to_ascii_lowercase());
                match group_of(model) {
                    Some(g) => {
                        assert_eq!(header, Some(g.id()), "{model} under the wrong header");
                        assert_eq!(
                            page == MOTORBIKES_PAGE,
                            g.motorbike(),
                            "{model} on the wrong tab"
                        );
                    }
                    None => assert!(
                        page == BOATS_PAGE || page == AIRCRAFT_PAGE,
                        "{model} has no class"
                    ),
                }
            }
            assert_eq!(
                dups(labels.into_iter()),
                Vec::<String>::new(),
                "{}: duplicate labels",
                p[page].title
            );
        }
        assert_eq!(
            dups(all.iter().copied()),
            Vec::<&str>::new(),
            "a model on two tabs or twice"
        );
        assert_eq!(all.len(), VEHICLES.len());
        for (_, m) in VEHICLES {
            assert!(all.contains(&m), "{m} missing");
        }
        // Each header once, and only with rows under it.
        for &page in &spawn {
            let headers: Vec<&str> = p[page]
                .items
                .iter()
                .filter(|i| i.header)
                .map(|i| i.id)
                .collect();
            assert_eq!(dups(headers.iter().copied()), Vec::<&str>::new());
        }
        let count = |g: Group| {
            VEHICLES
                .iter()
                .filter(|(_, m)| group_of(m) == Some(g))
                .count()
        };
        assert_eq!(count(Group::Motorcycles) + count(Group::Bicycles), 27);
        assert_eq!(
            p[MOTORBIKES_PAGE]
                .items
                .iter()
                .filter(|i| !i.header)
                .count(),
            27
        );
        assert_eq!(count(Group::Exotic), 7);
        assert_eq!(count(Group::Regular), 52);
    }

    #[test]
    fn a_listed_model_the_catalog_lacks_goes_under_your_list() {
        let split = by_class(vehicle_items(["mycar", "sanchez"].into_iter()));
        assert_eq!(split.vehicles[0].id, "hdr.cars.yours");
        assert_eq!(split.vehicles[1].id, "model.mycar");
        assert!(split.vehicles.iter().all(|i| i.id != "model.sanchez"));
        assert!(split.motorbikes.iter().any(|i| i.id == "model.sanchez"));
    }

    #[test]
    fn the_money_page_is_the_eight_presets_and_the_status() {
        let p = pages();
        let money = p.iter().find(|p| p.title == "金钱").unwrap();
        let labels: Vec<&str> = money.items.iter().map(|i| i.label).collect();
        assert_eq!(
            labels,
            [
                "+$10,000",
                "+$20,000",
                "+$30,000",
                "+$40,000",
                "+$100,000",
                "+$200,000",
                "+$500,000",
                "+$1,000,000",
                "钱包与银行状态",
                "BuckMe 银行",
                "+$10,000 到 BuckMe",
                "+$100,000 到 BuckMe",
                "+$1,000,000 到 BuckMe",
                "+$10,000,000 到 BuckMe"
            ]
        );
    }

    #[test]
    fn the_v0_5_4_rows_are_there_once_orange_and_name_no_hotkey() {
        use crate::model::Badge;
        let p = pages();
        let all: Vec<&Item> = p.iter().flat_map(|p| p.items.iter()).collect();
        let find = |id: &str| -> &Item {
            let hits: Vec<_> = all.iter().filter(|i| i.id == id).collect();
            assert_eq!(hits.len(), 1, "{id}");
            hits[0]
        };
        let orange = [
            "bank.add.10000",
            "bank.add.100000",
            "bank.add.1000000",
            "bank.add.10000000",
            "custom.max_all",
            "custom.engine",
            "custom.transmission",
            "custom.brakes",
            "custom.suspension",
            "custom.primary",
            "custom.secondary",
            "custom.paint3",
            "custom.tint",
            "custom.neon_colour",
            "custom.wheels",
            "go.rims",
            "custom.random",
            "unlock.all",
            "unlock.keep",
            "garage.list",
            "garage.spawn_all",
            "garage.clear",
            "fuel.refuel",
            "fuel.infinite",
            "vehicle.speedo",
            "player.regen",
            "teleport.undo",
            "world.waypoint",
        ];
        for id in orange {
            let item = find(id);
            assert!(item.badge.has(Badge::TEST), "{id} is not orange");
            for key in ["(F", "Shift+", "Ctrl+", "Hotkey"] {
                assert!(
                    !item.label.contains(key) && !item.help.contains(key),
                    "{id} names a hotkey"
                );
            }
        }
        for id in [
            "custom.stock",
            "custom.livery",
            "custom.body",
            "custom.plates",
            "custom.horn",
            "custom.siren",
            "custom.tires",
            "custom.spoiler",
            "custom.bumpers",
            "custom.hood",
            "custom.skirts",
            "custom.exhaust",
            "custom.roof",
            "custom.interior",
            "custom.seats",
            "custom.tail_tint",
            "custom.pearlescent",
        ] {
            let item = find(id);
            assert!(
                item.badge.has(Badge::TEST) && !item.badge.has(Badge::PENDING),
                "{id} is enabled with an orange star"
            );
            assert!(
                item.help.contains("可能没用"),
                "{id} says it may not work"
            );
        }
        assert!(
            find("bank.add.10000")
                .help
                .starts_with("先备份存档")
        );
        assert!(find("unlock.all").help.contains("先备份存档"));
        let rims: Vec<_> = p[RIMS_PAGE].items.iter().collect();
        assert_eq!(rims.len(), crate::parts_data::RIMS.len());
        assert!(
            rims.iter()
                .all(|i| crate::kit::rim_part(i.id).is_some() && i.badge.has(Badge::TEST))
        );
        assert!(p[RIMS_PAGE].searchable);
    }

    #[test]
    fn no_two_rows_share_an_id_and_only_the_known_labels_repeat() {
        let pages = pages();
        let rows: Vec<&Item> = pages.iter().flat_map(|p| p.items.iter()).collect();
        let mut ids: Vec<&str> = rows.iter().map(|i| i.id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "two rows share an id");
        // The labels that repeat on purpose (a different thing each time, or the same switch kept in two places):
        // Wanted level (set / read-out), Engine (on-off / part), Weather (page / choice), Allow mission script
        // patches (World and Settings: one switch), and the attribute names of Lucia and Jason (+ Health read-out).
        let known = [
            "通缉等级",
            "引擎",
            "天气",
            "允许修改任务脚本",
            "生命",
            "体力",
            "近战",
            "专注",
        ];
        let mut seen = std::collections::HashMap::<&str, usize>::new();
        for r in rows.iter().filter(|r| !r.header) {
            *seen.entry(r.label).or_default() += 1;
        }
        let repeated: Vec<&&str> = seen
            .iter()
            .filter(|(l, n)| **n > 1 && !known.contains(l))
            .map(|(l, _)| l)
            .collect();
        assert!(
            repeated.is_empty(),
            "a label repeats that is not on the list: {repeated:?}"
        );
    }
    #[test]
    fn the_most_used_rows_are_at_the_top_of_their_pages_and_the_rest_keep_their_order() {
        use crate::model::Badge;
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        let ids = |i: usize| p[i].items.iter().map(|i| i.id).collect::<Vec<_>>();
        // Player: his eight first, then the others in their old order, without the two moved weapon rows.
        assert_eq!(
            labels(PLAYER)[..8],
            [
                "无敌",
                "永不通缉",
                "清除通缉",
                "治疗",
                "无限弹药",
                "金钱（线上/风险）",
                "无限体力",
                "快速奔跑"
            ]
        );
        assert_eq!(
            ids(PLAYER)[8..],
            [
                "player.proof_bullet",
                "player.proof_fire",
                "player.proof_explosion",
                "player.proof_fall",
                "player.no_ragdoll",
                "go.character",
                "player.relationship",
                "player.criminal",
                "player.wanted",
                "hdr.player.more",
                "more.invisible",
                "more.police_ignore",
                "more.everyone_ignore",
                "more.super_jump",
                "more.noclip",
                "more.freeze",
                "more.breath",
                "more.armour",
                "player.regen",
                "go.attributes"
            ]
        );
        // Weapons: the two moved rows first, same ids, orange star, then the old rows.
        assert_eq!(
            labels(WEAPONS_PAGE)[..5],
            [
                "爆炸子弹",
                "一击必杀",
                "枪械全改装",
                "给到",
                "发放装备"
            ]
        );
        assert_eq!(ids(WEAPONS_PAGE)[..2], ["more.explosive", "more.one_shot"]);
        for item in &p[WEAPONS_PAGE].items[..2] {
            assert!(
                item.badge.has(Badge::TEST),
                "{} has the orange star",
                item.label
            );
            assert!(item.pinned, "{} stays while a filter is typed", item.label);
        }
        assert!(
            !ids(PLAYER).contains(&"more.explosive") && !ids(PLAYER).contains(&"more.one_shot")
        );
        // Each moved row is there once in the whole menu.
        let all: Vec<&str> = p
            .iter()
            .flat_map(|p| p.items.iter().map(|i| i.id))
            .collect();
        assert_eq!(all.iter().filter(|id| **id == "more.explosive").count(), 1);
        assert_eq!(all.iter().filter(|id| **id == "more.one_shot").count(), 1);
        // Teleport: Teleport to waypoint first (it already was).
        assert_eq!(labels(TELEPORT)[0], "传送到导航点");
        // World: Clear area first.
        assert_eq!(labels(WORLD)[0], "清理周围");
    }
}
