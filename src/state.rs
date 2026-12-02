//! Shared state: the `State` struct behind the global lock, window handles, sizes, pomodoro maths.

use crate::prelude::*;

// ---- layout (logical px, scaled by DPI) ----
pub(crate) const PANEL_W: i32 = 340; // bubbles, cards and the hub
pub(crate) const WIN_W: i32 = PANEL_W + body::PAD_X;
pub(crate) const WIN_H: i32 = 290;
pub(crate) const FOCUS_H: i32 = 500; // taller window in focus mode (timer + tasks)
pub(crate) const MENU_H: i32 = 664; // taller window while the pixel hub menu is open
pub(crate) const PX: i32 = 6; // one sprite pixel
pub(crate) const TICK_MS: u32 = 500;
pub(crate) const FACT_EVERY: u32 = 120; // ticks (60 s)
pub(crate) const FACT_FOR: u32 = 18; // ticks (9 s)

// ======================================================================
// state
// ======================================================================

pub(crate) const SIZES: [f32; 3] = [0.75, 1.0, 1.4]; // small, medium, large

pub(crate) struct State {
    pub scale: f32, // DPI scale of the monitor the pet is on
    pub stats_size: (i32, i32), // the stats window's size at 100% scale, (0, 0) until resized
    pub max_scale: f32, // largest scale at which the tallest window fits the screen
    pub size: usize,
    pub tick: u32,
    pub speed: f64, // download, bytes per second
    pub up: f64,    // upload, bytes per second
    pub fact: usize,
    pub fact_left: u32,
    pub fact_off: u32, // the fact topics turned off, a bit each
    // pet inner life
    pub mood: Mood,
    pub stats: Stats,
    pub intro: u8,        // first-run tour step (intro::DONE when finished)
    pub intro_wait: u32,  // ticks before the next step
    pub stats_range: usize, // stats window chart: 0 = 7 days, 1 = 14, 2 = 30
    pub stats_page: u8,     // stats window: 0 = overview, 1 = history
    pub coach: Coach,
    pub watch: Watch,
    pub nudge: nudge::Nudge,
    pub focus_calm: bool,       // focus rounds: the pet reads and a small bubble keeps time
    pub game_on: bool,          // a game is offered in breaks, on the focus card (arcade)
    pub game_scores: [Vec<(u32, u32)>; 4], // each game's best (score, day), best first, at most arcade::KEEP
    pub game_xp: (u32, u32),    // (day, experience games gave that day), for arcade::DAILY_XP
    pub read_along: bool,       // the second pet: the first is reading through a focus round
    pub calm_along: bool,       // the second pet: the first is breathing with you
    pub breathe: Option<(Instant, u32)>, // a breathing session: when it began, how many seconds
    pub breathe_len: usize,     // which of BREATHE_MINS
    pub mindful: (u32, u32, u32), // minutes of breathing: (day, that day, in all)
    pub nudge_on: bool,         // a word when a focus round drifts off to a distraction
    pub distract: Vec<String>,  // the user's own distracting programs
    pub hush_on: bool,          // Windows' own do not disturb during focus rounds
    pub hushed: bool,           // the pet turned it on, and must turn it off again
    pub block_on: bool,         // cover distracting sites and programs in focus rounds
    pub block_sites: u32,       // which of nudge::SITES, one bit each
    pub block_own: Vec<String>, // sites the user added, as the word their titles show
    pub block_apps: bool,       // the programs on the distract list too
    pub block_pass: bool,       // a five-minute pass may be asked for
    pub round: crate::round::Round, // what happened in this focus round
    pub screen: screentime::Usage,
    pub screen_on: bool,        // count which programs are in front
    pub care_on: bool,
    pub updates: u8,      // look for newer versions: update::ASK, YES or NO
    pub update_told: String, // the newer version it told about
    pub question: bool,   // asking whether it may look for updates
    pub cal_before: usize, // index into calendar::BEFORE
    pub clips_on: bool,   // remembers what is copied
    pub care_every: [usize; 4], // index into care::EVERY, for each kind of break
    pub eye_left: u32,    // ticks of an eye break left
    pub water: (u32, u32), // the day, and the glasses drunk on it
    pub seasons_on: bool, // day and night, the seasons, special days
    pub south: bool,      // the seasons of the southern half of the world
    pub birthday: Option<(u32, u32)>, // the user's: month, day
    pub born: u32,        // the day the pet came, yyyymmdd
    pub greeted: u32,     // the special day it last celebrated, yyyymmdd
    pub season_said: u8,  // the season it last said had come (seasons::index), 0 = none yet
    pub look: Option<seasons::Look>, // how things are outside now
    pub garden: garden::Garden,
    pub garden_told: u32, // the day it last said the plants are thirsty
    pub files_on: bool,   // cheers for big downloads and finished copies
    pub quiet_until: i64, // do not disturb until then (local minutes), 0 = not asked for
    pub quiet_step: u8,   // which of QUIET_FOR was chosen
    pub quiet_focus: bool, // quiet during focus rounds
    pub quiet_meetings: bool, // quiet while the calendar says a meeting is on
    pub dnd_on: bool,     // hide + stay quiet while a fullscreen app/game is in front
    pub quiet: bool,      // currently in that state
    pub quiet_why: String, // why it last hid by itself
    pub shown_anyway: bool, // shown on request while it would hide by itself (until hidden again)
    pub sys_on: bool,
    pub cpu_prev: (u64, u64), // (idle, total) cpu time
    pub cpu: u32,
    pub ram: u32,
    pub msg: String, // pet's own speech bubble
    pub msg_left: u32,
    pub say_n: u32,
    pub theme: usize,        // index into THEMES
    pub opacity: usize,      // index into OPACITIES
    pub autostart: bool,     // start with Windows (mirrors the registry entry)
    pub cache_on: bool,      // count cache reads in the AI token totals
    pub tok_day: u32,        // day the token milestone below belongs to
    pub tok_mile: u32,       // highest token milestone already cheered today
    pub tok_seen: bool,      // first reading taken (so old usage is not cheered at startup)
    pub tokens_on: bool,     // show AI coding token usage (read from local Claude Code logs)
    pub walk_on: bool,       // walk around the screen by itself
    pub tricks_on: bool,     // do random little acts by itself
    pub gravity: bool,       // falls when dropped, can be thrown
    pub click_hits: bool,    // a left click hits the pet (otherwise it opens the hub)
    pub visit_on: bool,      // goes to the other monitors
    pub dance_on: bool,      // dances to music
    pub talk_on: bool,       // says things by itself
    pub sound_on: bool,
    pub react_on: bool,      // shows how the PC is doing
    pub show_now: bool,      // what is playing, in the info bubble
    pub perch_on: bool,      // walks on the tops of windows
    pub buddy_on: bool,      // works along with the user
    pub battery: Option<(u32, bool)>, // percent, plugged in
    pub hot: u32,            // half-seconds of heavy load
    pub xp: u32,             // experience (wardrobe.rs)
    pub hat: usize,          // index into wardrobe::HATS
    pub trail: usize,        // what follows it about: levels::TRAILS from 1, 0 = nothing
    pub wardrobe_tab: u8,    // the wardrobe shows 0 = hats, 1 = trails
    pub hide_for: Vec<String>, // programs to hide from
    pub last_app: String,    // program in front (not us)
    pub last_path: String,   // where it lives
    pub launch: Vec<launch::Entry>,
    pub friend: usize,       // second pet: 0 = none, otherwise its index plus one
    pub pet_page: usize,     // which page of the picker
    pub picking_friend: bool, // what the pet picker picks
    pub pack_sure: Option<usize>, // the pack that goes if it is clicked again
    pub pack_note: String,   // how the last import went
    pub keys: keys::Keys,
    pub key_wait: Option<usize>, // the action a new key is being chosen for
    pub shortcut: bool,      // Ctrl+Alt+Q opens it too
    pub nap_after: usize,    // index into NAP_AFTER
    pub body: Body,
    pub flip: (bool, bool),  // the pet sits on the left / at the top of its window
    pub placed: bool,        // flip has been worked out
    pub stroke: i32, // accumulated mouse travel over the pet (petting)
    pub last_mouse: Option<(i32, i32)>,
    pub pet: usize,
    pub facts_on: bool,
    pub show_speed: bool,    // show the download speed in the info bubble
    pub show_up: bool,
    pub bits: bool,
    pub show_pc: bool,       // show CPU and memory load in the info bubble
    // presence: how much of the screen the pet takes up
    pub minimal: bool,       // small and quiet; details only on hover
    pub hidden: bool,        // tucked away in the tray (not saved)
    pub on_top: bool,        // stay above other windows
    pub through: bool,       // mouse clicks fall through the pet
    pub hover: bool,         // minimal mode: the mouse is over the pet
    pub hover_rect: RECT,    // what counts as "over the pet" (client coordinates, recorded by paint)
    pub pos: Option<(i32, i32)>,
    // focus mode + pomodoro
    pub focus: bool,
    pub pomo_preset: usize,
    pub pomo_phase: u8, // 0 focus, 1 short break, 2 long break
    pub pomo_running: bool,
    pub pomo_end: Option<Instant>,
    pub pomo_left: u64, // seconds left while paused (u64::MAX = full length)
    pub pomo_done: u32,
    pub frects: Vec<(RECT, FAct)>,
    // todo list
    pub todos: Vec<Todo>,
    pub next_id: u32,
    pub alert: Option<u32>,
    pub view: Vec<u32>, // todo ids in list order
    pub todo_sel: Option<u32>,
    pub todo_scroll: usize,
    pub todo_prev: String,
    /// the task whose text is in the input box being edited, if any
    pub todo_edit: Option<u32>,
    // click targets recorded by paint (client coordinates)
    pub btns: Vec<(RECT, u8)>,
    pub pet_rect: RECT,
    pub fact_rect: Option<RECT>,
    // pixel hub menu (left click)
    pub menu: bool,
    pub page: u8, // 0 hub, 1 pets, 2 options, 3 position, 4.. one page per options group
    pub menu_ticks: u32,
    pub mrects: Vec<(RECT, MAct)>,
    // mouse
    pub down: bool,
    pub dragging: bool,
    pub cur0: (i32, i32),
    pub win0: (i32, i32),
    // data usage (bytes)
    pub day_key: u32,
    pub day_rx: u64,
    pub day_tx: u64,
    pub mon_key: u32,
    pub mon_rx: u64,
    pub mon_tx: u64,
}

#[derive(Clone, Copy)]
pub(crate) enum MAct {
    Close,
    Back,
    Tasks,
    Focus,
    Stats,
    Pets,
    Options,
    Group(u8),
    Minimal,
    Nap,
    FeedPage,
    Feed(usize),
    Games, // the games window
    Ball,
    Media(u32),
    PickKey(usize),
    NoKey(usize),
    LaunchPage,
    Launch(usize),
    Forget(usize),
    AddFront,
    AddLink,
    Wardrobe,
    Wear(usize),
    WearTrail(usize),
    WardrobeTab(u8),
    Calc,
    Notes,
    Code,
    Hide,
    Quit,
    SetPet(usize),
    Page(u8),
    PickFriend,
    PickFor(bool), // the picker chooses for the friend, or for the pet itself
    NoFriend,
    PetPage(usize),
    PetTab(usize),
    Clips,
    Breathe,
    Builds,
    BuildAdd,
    BuildOpen(usize),
    BuildForget(usize),
    TokenAdd,
    TokenForget,
    UpdateDaily,
    UpdateNow,
    UpdateGet,
    Cal,
    CalBefore,
    CalLink,
    CalFile,
    CalForget(usize),
    Breaks,
    BreakOn,
    BirthMonth,
    BirthDay,
    BirthForget,
    FactTopic(usize),
    BlockOn,
    BlockSitesPage,
    BlockSite(usize),
    BlockAdd,
    BlockForget(usize),
    BlockApps,
    BlockPass,
    Garden,
    GardenPot(usize),
    GardenWater,
    GardenSeed,
    BreakEvery(usize),
    EyesNow,
    Drank,
    Packs,
    Maker,
    PackAdd,
    Gallery,
    GalleryGet(usize),
    PackFolder,
    PackForget(usize),
    Opt(u8),
    Corner(u8),
    NextMonitor,
}

#[derive(Clone, Copy)]
pub(crate) enum FAct {
    Toggle,
    Reset,
    Skip,
    Exit,
    Task(u32),
    Play, // the games, in a break
}

/// (focus, short break, long break) minutes
pub(crate) const POMO: [(u64, u64, u64); 3] = [(25, 5, 15), (50, 10, 20), (15, 3, 10)];
pub(crate) const POMO_NAMES: [&str; 3] = ["25 / 5 min", "50 / 10 min", "15 / 3 min"];

pub(crate) fn pomo_len(s: &State) -> u64 {
    let p = POMO[s.pomo_preset];
    60 * match s.pomo_phase {
        0 => p.0,
        1 => p.1,
        _ => p.2,
    }
}

pub(crate) fn pomo_remaining(s: &State) -> u64 {
    if s.pomo_running {
        s.pomo_end.map_or(0, |e| e.saturating_duration_since(Instant::now()).as_secs_f64().ceil() as u64)
    } else if s.pomo_left == u64::MAX {
        pomo_len(s)
    } else {
        s.pomo_left
    }
}

pub(crate) fn pomo_reset(s: &mut State) {
    s.pomo_running = false;
    s.pomo_end = None;
    s.pomo_left = u64::MAX;
}

pub(crate) fn pomo_toggle(s: &mut State) {
    if s.pomo_running {
        s.pomo_left = pomo_remaining(s);
        s.pomo_running = false;
        s.pomo_end = None;
    } else {
        let r = pomo_remaining(s);
        s.pomo_end = Some(Instant::now() + Duration::from_secs(r));
        s.pomo_running = true;
    }
}

/// Move to the next phase (paused, waiting for START). Only a finished focus round counts.
pub(crate) fn pomo_advance(s: &mut State, finished: bool) {
    s.round = crate::round::Round::new();
    crate::block::round_over();
    if s.pomo_phase == 0 {
        if finished {
            s.pomo_done += 1;
        }
        s.pomo_phase = if finished && s.pomo_done % 4 == 0 { 2 } else { 1 };
    } else {
        s.pomo_phase = 0;
    }
    pomo_reset(s);
}

/// How long "do not disturb" lasts, in minutes; 0 = until the next morning.
pub(crate) const QUIET_FOR: [i64; 4] = [30, 60, 120, 0];

/// Until when it is quiet if step `step` (1 = the first of QUIET_FOR) is chosen at `now`.
pub(crate) fn quiet_until(step: u8, now: i64) -> i64 {
    match step {
        0 => 0,
        s => match QUIET_FOR[(s as usize - 1).min(QUIET_FOR.len() - 1)] {
            0 => {
                let six = now.div_euclid(1440) * 1440 + 360;
                if six > now { six } else { six + 1440 }
            }
            m => now + m,
        },
    }
}

/// The next choice of "do not disturb": off, half an hour, an hour, two, until morning, off.
pub(crate) fn quiet_next(s: &mut State, now: i64) {
    let step = if s.quiet_until > now { s.quiet_step } else { 0 };
    s.quiet_step = (step + 1) % (QUIET_FOR.len() as u8 + 1);
    s.quiet_until = quiet_until(s.quiet_step, now);
}

pub(crate) fn quiet_label(s: &State, now: i64) -> String {
    match s.quiet_until - now {
        ..=0 => "OFF".into(),
        _ if (s.quiet_step as usize).checked_sub(1).and_then(|i| QUIET_FOR.get(i)) == Some(&0) => "UNTIL MORNING".into(),
        m => format!("{m} MIN LEFT"),
    }
}

/// It keeps what it would say for later: asked to, in a focus round, or in a meeting. What the
/// user asked to be told (tasks and meetings) still comes.
/// How long a breathing session can be, in minutes.
pub(crate) const BREATHE_MINS: [u32; 3] = [1, 3, 5];

pub(crate) fn hushed(s: &State, now: i64) -> bool {
    s.breathe.is_some() || s.quiet_until > now || (s.quiet_focus && s.focus && s.pomo_running && s.pomo_phase == 0) || (s.quiet_meetings && calendar::in_meeting())
}

pub(crate) const NO_RECT: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

pub(crate) static ST: Mutex<State> = Mutex::new(State {
    scale: 1.0,
    stats_size: (0, 0),
    max_scale: 100.0,
    size: 1,
    tick: 0,
    speed: 0.0,
    up: 0.0,
    fact: 0,
    fact_left: 0,
    fact_off: 0,
    mood: Mood::new(),
    stats: Stats::new(),
    intro: 0,
    intro_wait: 6,
    stats_range: 0,
    stats_page: 0,
    coach: Coach::new(),
    watch: Watch::new(),
    nudge: nudge::Nudge::new(),
    focus_calm: true,
    game_on: true,
    game_scores: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
    game_xp: (0, 0),
    read_along: false,
    calm_along: false,
    breathe: None,
    breathe_len: 1,
    mindful: (0, 0, 0),
    nudge_on: true,
    distract: Vec::new(),
    hush_on: false,
    hushed: false,
    block_on: false,
    block_sites: crate::block::ALL_SITES,
    block_own: Vec::new(),
    block_apps: true,
    block_pass: true,
    round: crate::round::Round::new(),
    screen: screentime::Usage::new(),
    screen_on: true,
    care_on: true,
    updates: update::ASK,
    update_told: String::new(),
    question: false,
    cal_before: calendar::USUAL,
    clips_on: false,
    care_every: care::USUAL,
    eye_left: 0,
    water: (0, 0),
    seasons_on: true,
    south: false,
    birthday: None,
    born: 0,
    greeted: 0,
    season_said: 0,
    look: None,
    garden: garden::Garden::new(),
    garden_told: 0,
    files_on: true,
    quiet_until: 0,
    quiet_step: 0,
    quiet_focus: true,
    quiet_meetings: true,
    dnd_on: true,
    quiet: false,
    quiet_why: String::new(),
    shown_anyway: false,
    sys_on: true,
    cpu_prev: (0, 0),
    cpu: 0,
    ram: 0,
    msg: String::new(),
    msg_left: 0,
    say_n: 0,
    theme: 0,
    opacity: 0,
    autostart: false,
    cache_on: false,
    tok_day: 0,
    tok_mile: 0,
    tok_seen: false,
    tokens_on: true,
    walk_on: true,
    tricks_on: true,
    gravity: true,
    click_hits: false,
    visit_on: true,
    dance_on: true,
    talk_on: true,
    sound_on: false,
    react_on: true,
    show_now: false,
    perch_on: false,
    buddy_on: true,
    battery: None,
    hot: 0,
    xp: 0,
    hat: 0,
    trail: 0,
    wardrobe_tab: 0,
    hide_for: Vec::new(),
    last_app: String::new(),
    last_path: String::new(),
    launch: Vec::new(),
    friend: 0,
    pet_page: 0,
    picking_friend: false,
    pack_sure: None,
    pack_note: String::new(),
    keys: keys::DEFAULT,
    key_wait: None,
    shortcut: false,
    nap_after: 1,
    body: Body::new(),
    flip: (false, false),
    placed: false,
    stroke: 0,
    last_mouse: None,
    pet: 0,
    facts_on: true,
    show_speed: true,
    show_up: true,
    bits: false,
    show_pc: false,
    minimal: false,
    hidden: false,
    on_top: true,
    through: false,
    hover: false,
    hover_rect: NO_RECT,
    pos: None,
    focus: false,
    pomo_preset: 0,
    pomo_phase: 0,
    pomo_running: false,
    pomo_end: None,
    pomo_left: u64::MAX,
    pomo_done: 0,
    frects: Vec::new(),
    todos: Vec::new(),
    next_id: 1,
    alert: None,
    view: Vec::new(),
    todo_sel: None,
    todo_scroll: 0,
    todo_prev: String::new(),
    todo_edit: None,
    btns: Vec::new(),
    pet_rect: NO_RECT,
    fact_rect: None,
    menu: false,
    page: 0,
    menu_ticks: 0,
    mrects: Vec::new(),
    down: false,
    dragging: false,
    cur0: (0, 0),
    win0: (0, 0),
    day_key: 0,
    day_rx: 0,
    day_tx: 0,
    mon_key: 0,
    mon_rx: 0,
    mon_tx: 0,
});

pub(crate) static PET_WND: AtomicIsize = AtomicIsize::new(0);
pub(crate) static TODO_WND: AtomicIsize = AtomicIsize::new(0);
pub(crate) static STATS_WND: AtomicIsize = AtomicIsize::new(0);
pub(crate) static STATS_HOVER: AtomicI32 = AtomicI32::new(-1);
pub(crate) static TODO_EDIT: AtomicIsize = AtomicIsize::new(0);

pub(crate) fn hw(a: &AtomicIsize) -> HWND {
    a.load(Relaxed) as HWND
}

/// How big the words, the hub and the cards are. A small pet does not make them hard to read.
pub(crate) fn eff_scale(s: &State) -> f32 {
    (s.scale * SIZES[s.size].max(1.0)).min(s.max_scale)
}

/// How big the pet is, and everything it does.
pub(crate) fn pet_scale(s: &State) -> f32 {
    (s.scale * SIZES[s.size]).min(s.max_scale)
}

pub(crate) fn win_dims(scale: f32, focus: bool, menu: bool) -> (i32, i32) {
    let h = if focus { FOCUS_H } else if menu { MENU_H } else { WIN_H };
    ((WIN_W as f32 * scale).round() as i32, (h as f32 * scale).round() as i32)
}

pub(crate) fn win_dims_s(s: &State) -> (i32, i32) {
    win_dims(eff_scale(s), s.focus, s.menu)
}

pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

pub(crate) fn contains(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}
