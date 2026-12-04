use crate::design::{self, palette, Palette, Theme as DTheme};
use crate::icons::{icon, BACK, MOON, PLUS, REFRESH, SEARCH, SETTINGS, SUN};
use crate::style::{button_style, field_style, fill, panel, Kind};
use iced::widget::{
    button, column, container, image, pick_list, progress_bar, row, scrollable, space, text,
    text_editor, text_input, toggler, Column, Row,
};
use iced::{Element, Fill, Font, Length, Size, Task};
use koko_core::accounts::Accounts;
use koko_core::auth::DeviceCode;
use koko_core::instance::{Instance, LoaderKind};
use koko_core::modrinth::{Hit, Modrinth};
use koko_core::mods::LocalMod;
use koko_core::settings::Settings;
use koko_core::{launcher, service, Layout};
use koko_launch::Event;
use koko_platform::Keychain;
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::sync::Arc;
use tokio::sync::Notify;

const FONT_REGULAR: &[u8] = include_bytes!("../../design/fonts/PaperMono-Regular.subset.ttf");
const FONT_MEDIUM: &[u8] = include_bytes!("../../design/fonts/PaperMono-Medium.subset.ttf");
const FAMILY: Font = Font::with_name("Paper Mono");
/// Lines of game output kept for the console.
const LOG_LIMIT: usize = 3000;

pub fn run() -> iced::Result {
    // Deck mode (settings or KOKO_DECK=1) goes fullscreen with a larger UI.
    let deck = std::env::var_os("KOKO_DECK").is_some() || {
        let layout = Layout::new(koko_platform::data_dir());
        Settings::load(&layout.settings_file())
            .map(|s| s.deck_mode)
            .unwrap_or(false)
    };
    let app = iced::application(App::boot, App::update, App::view)
        .title("Koko Launcher")
        .theme(App::theme)
        .subscription(App::subscription)
        .font(FONT_REGULAR)
        .font(FONT_MEDIUM)
        .default_font(FAMILY)
        .scale_factor(|a: &App| {
            let pct = if a.settings.deck_mode {
                a.settings.ui_scale_percent.max(140)
            } else {
                a.settings.ui_scale_percent.clamp(50, 300)
            };
            pct as f32 / 100.0
        });
    if deck {
        app.window(iced::window::Settings {
            size: Size::new(1100.0, 720.0),
            maximized: true,
            ..Default::default()
        })
        .run()
    } else {
        app.window_size(Size::new(1100.0, 720.0)).run()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Setup,
    Instances,
    Account,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Play,
    Mods,
    Worlds,
    Packs,
    Logs,
    Servers,
    Options,
}

/// Sidebar label for an account: offline ones say so.
fn account_label(r: &koko_core::accounts::AccountRecord) -> String {
    match r.kind {
        koko_core::accounts::AccountKind::Microsoft => r.name.clone(),
        koko_core::accounts::AccountKind::Offline => format!("{} (offline)", r.name),
    }
}

/// Playtime as "played 42 min" or "played 3h 12m".
fn played_line(secs: u64) -> String {
    let m = secs / 60;
    if m < 60 {
        format!("played {m} min")
    } else {
        format!("played {}h {:02}m", m / 60, m % 60)
    }
}

/// Wrapper so the loader can sit in a pick list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LoaderChoice(LoaderKind);

/// A java choice for the options pick list. Empty path means automatic.
#[derive(Debug, Clone, PartialEq, Eq)]
struct JavaChoice {
    label: String,
    path: String,
}

impl std::fmt::Display for JavaChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

impl fmt::Display for LoaderChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.label())
    }
}

const LOADERS: [LoaderChoice; 8] = [
    LoaderChoice(LoaderKind::Vanilla),
    LoaderChoice(LoaderKind::Fabric),
    LoaderChoice(LoaderKind::Quilt),
    LoaderChoice(LoaderKind::Forge),
    LoaderChoice(LoaderKind::Neoforge),
    LoaderChoice(LoaderKind::LegacyFabric),
    LoaderChoice(LoaderKind::Babric),
    LoaderChoice(LoaderKind::LiteLoader),
];

#[derive(Debug, Clone)]
enum Msg {
    GoFullscreen,
    Go(Page),
    SetupImport(usize),
    JvmPreset(&'static str),
    Optimize,
    OptimizeDone(String),
    TaskPause,
    TaskCancel,
    TaskRetry,
    TaskDismiss,
    SetupFinish,
    Pick(usize),
    Tab(Tab),
    ToggleTheme,
    Versions(Result<Vec<String>, String>),
    NewToggle,
    NewModeSet(NewMode),
    ImportPathInput(String),
    ImportPathRun,
    NewName(String),
    NewEdition(bool),
    NewVersion(String),
    NewLoader(LoaderChoice),
    NewCreate,
    Created(Result<Box<Instance>, String>),
    Delete,
    OpenFolder,
    Launch,
    Stop,
    Progress(usize, usize),
    BedrockProgress(u64, u64),
    BedrockSetupDone(Result<String, String>),
    GameLine(String),
    GameExit(Option<i32>),
    LaunchFailed(String),
    LoginStart,
    OfflineName(String),
    AddOffline,
    RenameOffline(String),
    RemoveAccount(String),
    UseAccount(String),
    LoginCode(Result<DeviceCode, String>),
    LoginDone(Result<String, String>),
    SignOut,
    ModToggle(usize),
    ModsRefresh,
    ModsLoaded(Vec<koko_core::mods::LocalMod>),
    ModIconsDone(Vec<(String, Vec<u8>)>),
    BackupWorld(String),
    LogsRefresh,
    LogSelect(usize),
    LogEdit(text_editor::Action),
    LogCopy,
    LogCopyLive,
    ServerAddr(String),
    ServerPing,
    ServerPingDone(Result<koko_core::servers::Status, String>),
    CheckUpdates,
    UpdatesFound(Result<Vec<koko_core::modupdate::Update>, String>),
    ApplyUpdates,
    UpdatesApplied(Result<String, String>),
    UndoMods,
    SearchInput(String),
    SearchTick(u64),
    SearchRun,
    SearchDone(Result<Vec<Hit>, String>),
    IconsDone(Vec<(String, Vec<u8>)>),
    BrowseKind(BrowseKind),
    ShowDetails(Hit),
    DetailsBody(Result<String, String>),
    OpenUrl(String),
    DetailsVersions(Result<Vec<koko_core::modrinth::Version>, String>),
    InstallPackVersion(Hit, String),
    CloseDetails,
    IconInput(String),
    SetIcon,
    ClearIcon,
    InstallHit(Hit),
    Installed(Result<Vec<String>, String>),
    MaxMem(String),
    ApplyMemSuggestion,
    JvmArgs(String),
    /// One Bedrock option field: (key, value). Flags use "1" or "".
    Bd(String, String),
    JavasFound(Vec<koko_core::java::JavaInstall>),
    JavaPick(JavaChoice),
    SaveOptions,
    SetClientId(String),
    SaveSettings,
    SetCfKey(String),
    ApkPath(String),
    AutoUpdate,
    GameStarted,
    OnLaunch(&'static str),
    AutoUpdateDone(Vec<String>),
    ToggleAutoKoko(bool),
    ToggleAutoMcpe(bool),
    ToggleNotify(bool),
    ImportApk,
    ImportDone(Result<(), String>),
    SetDiscordId(String),
    ToggleDiscord(bool),
    RunDoctor,
    DoctorDone(Vec<koko_core::doctor::Check>),
    CheckAppUpdate,
    PaletteToggle,
    PaletteQuery(String),
    PaletteMove(i32),
    PaletteRun(Option<usize>),
    Key(iced::keyboard::Key, iced::keyboard::Modifiers),
    AppUpdateDone(Result<koko_core::update::ReleaseInfo, String>),
}

/// What the browse list searches right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrowseKind {
    Mods,
    Modpacks,
    ResourcePacks,
    Shaders,
}

impl BrowseKind {
    fn label(self) -> &'static str {
        match self {
            BrowseKind::Mods => "mods",
            BrowseKind::Modpacks => "modpacks",
            BrowseKind::ResourcePacks => "resource packs",
            BrowseKind::Shaders => "shaders",
        }
    }
    fn project_type(self) -> &'static str {
        match self {
            BrowseKind::Mods => "mod",
            BrowseKind::Modpacks => "modpack",
            BrowseKind::ResourcePacks => "resourcepack",
            BrowseKind::Shaders => "shader",
        }
    }
    const ALL: [BrowseKind; 4] = [
        BrowseKind::Mods,
        BrowseKind::Modpacks,
        BrowseKind::ResourcePacks,
        BrowseKind::Shaders,
    ];
}

/// Which creation path the new-instance view shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NewMode {
    Blank,
    Modpack,
    Import,
}

/// The open project page in the mods tab: the hit plus its readme body once loaded.
struct ModDetail {
    hit: Hit,
    body: Option<String>,
    /// Parsed once when the body arrives; rendering reuses it so scrolling
    /// does not re-parse the whole readme every frame.
    body_items: Option<Vec<iced::widget::markdown::Item>>,
    /// Pack versions (modpacks only), newest first, for the version picker.
    versions: Option<Vec<koko_core::modrinth::Version>>,
}

struct App {
    layout: Layout,
    settings: Settings,
    theme: DTheme,
    minimized_for_game: bool,
    page: Page,
    tab: Tab,
    instances: Vec<Instance>,
    selected: Option<usize>,
    versions: Vec<String>,
    // new-instance form
    creating: bool,
    new_bedrock: bool,
    new_name: String,
    new_version: Option<String>,
    new_loader: LoaderChoice,
    // launch
    running: bool,
    progress: Option<(usize, usize)>,
    bedrock_dl: Option<(u64, u64)>,
    bedrock_busy: bool,
    log: Vec<String>,
    stop: Arc<Notify>,
    // account
    account: Option<String>,
    login: Option<DeviceCode>,
    offline_name: String,
    found_launchers: Vec<koko_core::setup::Found>,
    task: Option<TaskCtl>,
    apk_path: String,
    discord_id: String,
    presence: Option<std::sync::mpsc::Sender<crate::presence::Cmd>>,
    // mods
    mods: Vec<LocalMod>,
    query: String,
    browse_kind: BrowseKind,
    search_seq: u64,
    new_mode: NewMode,
    import_path: String,
    mods_loading: bool,
    hits: Vec<Hit>,
    icons: HashMap<String, iced::widget::image::Handle>,
    /// Icons embedded in the installed mod jars, keyed by file name. Missing
    /// entries mean the jar has no icon: the row shows text only, no placeholder.
    mod_icons: HashMap<String, iced::widget::image::Handle>,
    detail: Option<ModDetail>,
    inst_icons: Vec<Option<iced::widget::image::Handle>>,
    icon_input: String,
    updates: Vec<koko_core::modupdate::Update>,
    worlds: Vec<koko_core::worlds::World>,
    shots: Vec<koko_core::worlds::Screenshot>,
    shot_handles: Vec<iced::widget::image::Handle>,
    logs: Vec<koko_core::logs::LogFile>,
    log_sel: Option<usize>,
    /// Selected log file, prettified (log4j XML events become readable lines).
    /// Held as editor content so the view is selectable; edits are dropped.
    log_content: text_editor::Content,
    server_addr: String,
    server_status: Option<Result<koko_core::servers::Status, String>>,
    pinging: bool,
    app_update: Option<Result<koko_core::update::ReleaseInfo, String>>,
    busy: bool,
    // options
    max_mem: String,
    jvm_args: String,
    bd: std::collections::BTreeMap<String, String>,
    javas: Vec<koko_core::java::JavaInstall>,
    java_choice: Option<JavaChoice>,
    total_ram_mb: Option<u64>,
    client_id: String,
    cf_key: String,
    doctor: Option<Vec<koko_core::doctor::Check>>,
    note: Option<String>,
    // command palette (Ctrl+K)
    palette_open: bool,
    palette_query: String,
    palette_sel: usize,
}

/// The running launch or download, shown in the tasks bar so it can be paused, cancelled or retried.
struct TaskCtl {
    title: String,
    gate: Arc<koko_download::PauseGate>,
    token: koko_download::CancellationToken,
    failed: Option<String>,
}

fn load_instances(layout: &Layout) -> Vec<Instance> {
    Instance::list(&layout.instances())
        .into_iter()
        .flatten()
        .collect()
}

impl App {
    fn boot() -> (App, Task<Msg>) {
        let layout = Layout::new(koko_platform::data_dir());
        koko_download::set_activity_log(layout.root().join("activity.log"));
        let mut settings = Settings::load(&layout.settings_file()).unwrap_or_default();
        let discord_id = settings.discord_app_id.clone();
        if std::env::var_os("KOKO_DECK").is_some() {
            settings.deck_mode = true;
        }
        let theme = if settings.theme == "light" {
            DTheme::Light
        } else {
            DTheme::Dark
        };
        let account = Accounts::load(&layout.accounts_file())
            .ok()
            .and_then(|a| a.active_account().map(account_label));
        let instances = load_instances(&layout);
        let selected = if instances.is_empty() { None } else { Some(0) };
        let no_instances = instances.is_empty();
        let first_run_done = settings.setup_done;
        let (l, s) = (layout.clone(), settings.clone());
        let mut tasks = vec![Task::perform(
            async move { service::release_versions(&l, &s).await },
            Msg::Versions,
        )];
        if settings.deck_mode {
            // The window does not exist yet at boot; ask again shortly after.
            tasks.push(Task::perform(
                async { tokio::time::sleep(std::time::Duration::from_millis(400)).await },
                |_| Msg::GoFullscreen,
            ));
        }
        if settings.allows_network(koko_core::settings::NetPurpose::UpdateCheck) {
            // Let the window come up first; updates are never urgent.
            tasks.push(Task::perform(
                async { tokio::time::sleep(std::time::Duration::from_secs(4)).await },
                |_| Msg::AutoUpdate,
            ));
        }
        let task = Task::batch(tasks);
        let mut app = App {
            client_id: settings.ms_client_id.clone(),
            cf_key: settings.curseforge_api_key.clone(),
            doctor: None,
            javas: Vec::new(),
            java_choice: None,
            total_ram_mb: koko_core::tune::total_ram_mb(),
            max_mem: settings.default_max_mem_mb.to_string(),
            layout,
            settings,
            theme,
            minimized_for_game: false,
            page: if !first_run_done && no_instances {
                Page::Setup
            } else {
                Page::Instances
            },
            tab: Tab::Play,
            instances,
            selected,
            versions: Vec::new(),
            creating: false,
            new_bedrock: false,
            new_name: String::new(),
            new_version: None,
            new_loader: LoaderChoice(LoaderKind::Fabric),
            running: false,
            progress: None,
            bedrock_dl: None,
            bedrock_busy: false,
            log: Vec::new(),
            stop: Arc::new(Notify::new()),
            account,
            login: None,
            offline_name: String::new(),
            found_launchers: koko_core::setup::detect(),
            task: None,
            apk_path: String::new(),
            discord_id,
            presence: None,
            mods: Vec::new(),
            query: String::new(),
            browse_kind: BrowseKind::Mods,
            search_seq: 0,
            new_mode: NewMode::Blank,
            import_path: String::new(),
            mods_loading: false,
            hits: Vec::new(),
            icons: HashMap::new(),
            mod_icons: HashMap::new(),
            detail: None,
            inst_icons: Vec::new(),
            icon_input: String::new(),
            updates: Vec::new(),
            worlds: Vec::new(),
            shots: Vec::new(),
            shot_handles: Vec::new(),
            logs: Vec::new(),
            log_sel: None,
            log_content: text_editor::Content::new(),
            server_addr: String::new(),
            server_status: None,
            pinging: false,
            app_update: None,
            busy: false,
            jvm_args: String::new(),
            bd: Default::default(),
            note: None,
            palette_open: false,
            palette_query: String::new(),
            palette_sel: 0,
        };
        let extra = app.sync_selection();
        app.refresh_inst_icons();
        (app, Task::batch([task, extra]))
    }

    fn theme(&self) -> iced::Theme {
        let c = palette(self.theme);
        iced::Theme::custom(
            "koko".to_string(),
            iced::theme::Palette {
                background: c.bg,
                text: c.ink,
                primary: c.accent,
                success: c.ok,
                warning: c.warn,
                danger: c.danger,
            },
        )
    }

    fn java_choices(&self) -> Vec<JavaChoice> {
        let mut out = vec![JavaChoice {
            label: "automatic".into(),
            path: String::new(),
        }];
        out.extend(self.javas.iter().map(|j| JavaChoice {
            label: format!(
                "{} {} ({})",
                j.version,
                j.path.display(),
                if j.managed { "managed" } else { "system" }
            ),
            path: j.path.to_string_lossy().into_owned(),
        }));
        out
    }

    /// Rebuild the sidebar icons from whatever icon files the instances have now.
    fn refresh_inst_icons(&mut self) {
        self.inst_icons = self
            .instances
            .iter()
            .map(|i| i.icon_path().map(iced::widget::image::Handle::from_path))
            .collect();
    }

    fn current_java_choice(&self) -> Option<JavaChoice> {
        let saved = self.current().map(|i| i.config.java_path.clone())?;
        Some(
            self.java_choices()
                .into_iter()
                .find(|c| c.path == saved)
                .unwrap_or(JavaChoice {
                    label: if saved.is_empty() {
                        "automatic".into()
                    } else {
                        saved.clone()
                    },
                    path: saved,
                }),
        )
    }

    fn reload_logs(&mut self) {
        // the 2 s tick calls this while the user may be selecting text: only
        // rebuild the editor content when the selected file actually changed.
        let before = self
            .log_sel
            .and_then(|i| self.logs.get(i))
            .map(|l| (l.path.clone(), l.size_bytes, l.modified));
        let before_sel = self.log_sel;
        self.logs = self
            .current()
            .map_or_else(Vec::new, koko_core::logs::list_logs);
        if self.log_sel.is_none_or(|i| i >= self.logs.len()) {
            self.log_sel = if self.logs.is_empty() { None } else { Some(0) };
        }
        let after = self
            .log_sel
            .and_then(|i| self.logs.get(i))
            .map(|l| (l.path.clone(), l.size_bytes, l.modified));
        if before != after || before_sel != self.log_sel {
            self.load_selected_log();
        }
    }

    fn load_selected_log(&mut self) {
        let raw = self
            .log_sel
            .and_then(|i| self.logs.get(i))
            .and_then(|l| koko_core::logs::read_log_tail(&l.path, 1 << 19, 2000).ok())
            .unwrap_or_default();
        self.log_content = text_editor::Content::with_text(&koko_core::logs::prettify(&raw));
    }

    fn reload_worlds(&mut self) {
        let found = self.current().map(|i| {
            (
                koko_core::worlds::list_worlds(i),
                koko_core::worlds::list_screenshots(i),
            )
        });
        if let Some((w, s)) = found {
            self.worlds = w;
            self.shot_handles = s
                .iter()
                .take(12)
                .map(|x| iced::widget::image::Handle::from_path(&x.path))
                .collect();
            self.shots = s;
        }
    }

    fn current(&self) -> Option<&Instance> {
        self.selected.and_then(|i| self.instances.get(i))
    }

    /// Reload what depends on the selected instance.
    /// Sync UI fields to the selected instance. Mod jars are read off the UI
    /// thread (a big mods folder used to freeze the window); Msg::ModsLoaded applies them.
    fn sync_selection(&mut self) -> Task<Msg> {
        let info = self.current().map(|i| {
            (
                i.mods_dir(),
                i.config
                    .max_mem_mb
                    .unwrap_or(self.settings.default_max_mem_mb),
                i.config.jvm_args.join(" "),
            )
        });
        self.hits.clear();
        match info {
            Some((dir, mem, args)) => {
                self.max_mem = mem.to_string();
                self.jvm_args = args;
                self.load_bedrock_fields();
                self.java_choice = self.current_java_choice();
                self.mods_loading = true;
                Task::perform(async move { koko_core::mods::list(&dir) }, Msg::ModsLoaded)
            }
            None => {
                self.mods.clear();
                Task::none()
            }
        }
    }

    fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::GoFullscreen => {
                return iced::window::latest().then(|id| match id {
                    Some(id) => iced::window::set_mode(id, iced::window::Mode::Fullscreen),
                    None => Task::none(),
                });
            }
            Msg::Go(p) => self.page = p,
            Msg::SetupImport(i) => {
                if let Some(f) = self.found_launchers.get(i).cloned() {
                    let mut n = 0;
                    let mut bad = 0;
                    for d in &f.instances {
                        let groups = d.parent().map(|p| p.join("instgroups.json"));
                        match koko_core::prism::import(
                            d,
                            &self.layout.instances(),
                            groups.as_deref(),
                        ) {
                            Ok(_) => n += 1,
                            Err(_) => bad += 1,
                        }
                    }
                    self.instances = load_instances(&self.layout);
                    if self.selected.is_none() && !self.instances.is_empty() {
                        self.selected = Some(0);
                    }
                    self.note = Some(format!(
                        "imported {n} instances from {}, {bad} failed",
                        f.launcher
                    ));
                }
            }
            Msg::SetupFinish => {
                self.settings.setup_done = true;
                self.save_settings();
                self.page = Page::Instances;
            }
            Msg::PaletteToggle => {
                self.palette_open = !self.palette_open;
                self.palette_query.clear();
                self.palette_sel = 0;
                if self.palette_open {
                    return iced::widget::operation::focus(PALETTE_INPUT);
                }
            }
            Msg::PaletteQuery(q) => {
                self.palette_query = q;
                self.palette_sel = 0;
            }
            Msg::PaletteMove(d) => {
                let n = self.palette_hits().len() as i32;
                if n > 0 {
                    self.palette_sel = (self.palette_sel as i32 + d).rem_euclid(n) as usize;
                }
            }
            Msg::PaletteRun(pick) => {
                let hits = self.palette_hits();
                let at = pick.unwrap_or(self.palette_sel);
                self.palette_open = false;
                self.palette_query.clear();
                if let Some((_, m)) = hits.into_iter().nth(at) {
                    return self.update(m);
                }
            }
            Msg::Key(key, mods) => {
                use iced::keyboard::key::Named;
                use iced::keyboard::Key;
                if self.palette_open {
                    match key.as_ref() {
                        Key::Named(Named::Escape) => return self.update(Msg::PaletteToggle),
                        Key::Named(Named::ArrowDown) => return self.update(Msg::PaletteMove(1)),
                        Key::Named(Named::ArrowUp) => return self.update(Msg::PaletteMove(-1)),
                        Key::Character("k") if mods.command() => {
                            return self.update(Msg::PaletteToggle)
                        }
                        _ => {}
                    }
                } else if mods.command() {
                    match key.as_ref() {
                        Key::Character("k") => return self.update(Msg::PaletteToggle),
                        Key::Character("1") => self.page = Page::Instances,
                        Key::Character("2") => self.page = Page::Account,
                        Key::Character("3") => self.page = Page::Settings,
                        Key::Character("n") => return self.update(Msg::NewToggle),
                        Key::Named(Named::Enter) => return self.update(Msg::Launch),
                        _ => {}
                    }
                }
            }
            Msg::Pick(i) => {
                // the live log buffer belongs to the previous instance's launch
                if self.selected != Some(i) {
                    self.log.clear();
                }
                self.selected = Some(i);
                self.page = Page::Instances;
                self.tab = Tab::Play;
                self.creating = false;
                self.note = None;
                self.reload_logs();
                return self.sync_selection();
            }
            Msg::Tab(t) => {
                self.tab = t;
                self.page = Page::Instances;
                if t == Tab::Mods {
                    // The mods tab browses content FOR this instance: default
                    // back to mods (the modpack kind creates instances instead)
                    // and always have the top list loaded.
                    if self.browse_kind == BrowseKind::Modpacks {
                        self.browse_kind = BrowseKind::Mods;
                        self.hits.clear();
                    }
                    if self.hits.is_empty() && !self.busy {
                        return self.search();
                    }
                }
                if t == Tab::Worlds {
                    self.reload_worlds();
                }
                if t == Tab::Logs {
                    self.reload_logs();
                }
                if t == Tab::Options && self.javas.is_empty() {
                    let layout = self.layout.clone();
                    return Task::perform(
                        async move { koko_core::java::detect(&layout).await },
                        Msg::JavasFound,
                    );
                }
            }
            Msg::ServerAddr(s) => self.server_addr = s,
            Msg::ServerPing => {
                let addr = self.server_addr.trim().to_string();
                if !addr.is_empty() {
                    self.pinging = true;
                    self.server_status = None;
                    return Task::perform(
                        async move {
                            koko_core::servers::ping(&addr, std::time::Duration::from_secs(8))
                                .await
                                .map_err(|e| e.to_string())
                        },
                        Msg::ServerPingDone,
                    );
                }
            }
            Msg::ServerPingDone(r) => {
                self.pinging = false;
                self.server_status = Some(r);
            }
            Msg::LogsRefresh => self.reload_logs(),
            Msg::LogSelect(i) => {
                self.log_sel = Some(i);
                self.load_selected_log();
            }
            Msg::LogEdit(action) => {
                // read-only: selection and scrolling are performed, edits dropped
                if !matches!(action, text_editor::Action::Edit(_)) {
                    self.log_content.perform(action);
                }
            }
            Msg::LogCopy => {
                return iced::clipboard::write(self.log_content.text());
            }
            Msg::LogCopyLive => {
                let pretty = koko_core::logs::prettify(&self.log.join("\n"));
                return iced::clipboard::write(pretty);
            }
            Msg::BackupWorld(name) => {
                if let Some(i) = self.current() {
                    self.note = Some(match koko_core::worlds::backup_world(i, &name) {
                        Ok(p) => format!("saved {}", p.display()),
                        Err(e) => e.to_string(),
                    });
                }
            }
            Msg::ToggleTheme => {
                self.theme = if self.theme == DTheme::Dark {
                    DTheme::Light
                } else {
                    DTheme::Dark
                };
                self.settings.theme = if self.theme == DTheme::Dark {
                    "dark".into()
                } else {
                    "light".into()
                };
                self.save_settings();
            }
            Msg::Versions(r) => match r {
                Ok(v) => {
                    self.new_version = v.first().cloned();
                    self.versions = v;
                }
                Err(e) => self.note = Some(format!("could not load versions: {e}")),
            },
            Msg::NewToggle => {
                self.creating = !self.creating;
                self.page = Page::Instances;
            }
            Msg::NewModeSet(m) => {
                self.new_mode = m;
                self.detail = None;
                if m == NewMode::Modpack {
                    self.browse_kind = BrowseKind::Modpacks;
                    return self.search();
                }
            }
            Msg::ImportPathInput(s) => self.import_path = s,
            Msg::ImportPathRun => {
                let path = std::path::PathBuf::from(self.import_path.trim().trim_matches('"'));
                if path.as_os_str().is_empty() || self.busy {
                    return Task::none();
                }
                self.busy = true;
                self.note = None;
                let (root, s) = (self.layout.instances(), self.settings.clone());
                return Task::perform(
                    async move {
                        let dl = service::downloader(&s).map_err(|e| e.to_string())?;
                        let inst = if koko_core::mrpack::is_curseforge_pack(&path) {
                            let cf = koko_core::curseforge::CurseForge::new(
                                dl.clone(),
                                &s.curseforge_key(),
                            )
                            .map_err(|e| e.to_string())?;
                            cf.import_pack(&path, &root, None)
                                .await
                                .map_err(|e| e.to_string())?
                        } else if path.extension().is_some_and(|e| e == "mrpack") {
                            koko_core::mrpack::import(&path, &root, &dl, None)
                                .await
                                .map_err(|e| e.to_string())?
                        } else {
                            let groups = path.parent().map(|p| p.join("instgroups.json"));
                            koko_core::prism::import(&path, &root, groups.as_deref())
                                .map_err(|e| e.to_string())?
                        };
                        Ok(vec![format!(
                            "{} ({} {})",
                            inst.config.name,
                            inst.config.mc_version,
                            inst.config.loader.kind.label()
                        )])
                    },
                    Msg::Installed,
                );
            }
            Msg::NewName(s) => self.new_name = s,
            Msg::NewEdition(b) => self.new_bedrock = b,
            Msg::NewVersion(v) => self.new_version = Some(v),
            Msg::NewLoader(l) => self.new_loader = l,
            Msg::NewCreate => {
                if self.new_bedrock {
                    let name = self.new_name.trim().to_string();
                    if name.is_empty() {
                        self.note = Some("give it a name".into());
                        return Task::none();
                    }
                    let root = self.layout.instances();
                    return Task::perform(
                        async move {
                            let mut cfg = koko_core::instance::InstanceConfig::new(
                                &name,
                                "",
                                koko_core::instance::Loader::default(),
                            );
                            cfg.edition = koko_core::instance::Edition::Bedrock;
                            cfg.bedrock_isolated = true;
                            Instance::create(&root, cfg).map_err(|e| e.to_string())
                        },
                        |r| Msg::Created(r.map(Box::new)),
                    );
                }
                let (Some(mc), false) = (self.new_version.clone(), self.new_name.trim().is_empty())
                else {
                    self.note = Some("give it a name and a version".into());
                    return Task::none();
                };
                self.busy = true;
                let (l, s, name, kind) = (
                    self.layout.clone(),
                    self.settings.clone(),
                    self.new_name.trim().to_string(),
                    self.new_loader.0,
                );
                return Task::perform(
                    async move { service::create_instance(&l, &s, &name, &mc, kind).await },
                    |r| Msg::Created(r.map(Box::new)),
                );
            }
            Msg::Created(r) => {
                self.busy = false;
                match r {
                    Ok(inst) => {
                        let id = inst.id.clone();
                        self.instances = load_instances(&self.layout);
                        self.refresh_inst_icons();
                        self.selected = self
                            .instances
                            .iter()
                            .position(|i| i.id == id)
                            .or_else(|| self.instances.len().checked_sub(1));
                        self.creating = false;
                        self.new_bedrock = false;
                        self.new_name.clear();
                        self.note = None;
                        return self.sync_selection();
                    }
                    Err(e) => self.note = Some(e),
                }
            }
            Msg::Delete => {
                if let Some(i) = self.current().cloned() {
                    match i.delete() {
                        Ok(()) => {
                            self.instances = load_instances(&self.layout);
                            self.refresh_inst_icons();
                            self.selected = if self.instances.is_empty() {
                                None
                            } else {
                                Some(0)
                            };
                            return self.sync_selection();
                        }
                        Err(e) => self.note = Some(e.to_string()),
                    }
                }
            }
            Msg::OpenFolder => {
                if let Some(i) = self.current() {
                    let _ = koko_platform::open_folder(&i.game_dir());
                }
            }
            Msg::Launch => return self.launch(),
            Msg::Stop => self.stop.notify_one(),
            Msg::Progress(d, t) => self.progress = Some((d, t)),
            Msg::BedrockProgress(d, t) => self.bedrock_dl = Some((d, t)),
            Msg::BedrockSetupDone(r) => {
                self.bedrock_busy = false;
                self.bedrock_dl = None;
                match r {
                    Ok(label) => {
                        self.log.push(format!("{label} is ready"));
                        return self.launch();
                    }
                    Err(e) => {
                        self.note = Some(format!("could not set up mcpelauncher: {e}"));
                    }
                }
            }
            Msg::GameLine(l) => {
                self.progress = None;
                self.log.push(l);
                if self.log.len() > LOG_LIMIT {
                    self.log.drain(..self.log.len() - LOG_LIMIT);
                }
            }
            Msg::GameExit(code) => {
                let mut restore = Task::none();
                if let Some(tx) = &self.presence {
                    let _ = tx.send(crate::presence::Cmd::Stop);
                }
                self.running = false;
                self.progress = None;
                self.log.push(format!("game exited with {code:?}"));
                if self.settings.notifications {
                    let name = self
                        .selected
                        .and_then(|i| self.instances.get(i))
                        .map_or("The game".to_string(), |i| i.config.name.clone());
                    if let Some((t, b)) = koko_core::notify::game_ended(&name, code) {
                        koko_core::notify::send(&t, &b);
                    }
                }
                if std::mem::take(&mut self.minimized_for_game) {
                    restore = iced::window::latest().then(|id| match id {
                        Some(id) => iced::window::minimize(id, false),
                        None => Task::none(),
                    });
                }
                let joined = self.log.join("\n");
                for h in koko_launch::analyze(&joined) {
                    self.log.push(format!("{}: {}", h.title, h.advice));
                }
                self.instances = load_instances(&self.layout);
                self.refresh_inst_icons();
                return restore;
            }
            Msg::JvmPreset(name) => {
                self.jvm_args = launcher::preset_args(name).join(" ");
                self.note = Some(format!("{name} flags filled in. Press save to keep them."));
            }
            Msg::Optimize => {
                let Some(inst) = self.current().cloned() else {
                    return Task::none();
                };
                let kind = inst.config.loader.kind;
                if inst.is_bedrock() || kind == LoaderKind::Vanilla {
                    self.note = Some(
                        "optimized profiles need a Fabric, Quilt, Forge or NeoForge instance"
                            .into(),
                    );
                    return Task::none();
                }
                self.note = Some("installing the optimized mod list ...".into());
                let (layout, settings) = (self.layout.clone(), self.settings.clone());
                return Task::perform(
                    async move {
                        let dl = service::downloader(&settings)?;
                        let slugs = koko_core::optimize::list(&layout, kind);
                        let m = koko_core::modrinth::Modrinth::new(dl.clone());
                        let existing: BTreeSet<String> = std::fs::read_dir(inst.mods_dir())
                            .map(|d| {
                                d.flatten()
                                    .filter_map(|e| e.file_name().into_string().ok())
                                    .collect()
                            })
                            .unwrap_or_default();
                        let out = koko_core::optimize::plan(
                            &m,
                            &slugs,
                            &kind.modrinth_slug(),
                            &inst.config.mc_version,
                            &existing,
                        )
                        .await;
                        let jobs: Vec<_> = out
                            .iter()
                            .flat_map(|o| o.files.iter())
                            .map(|p| p.job(&inst.mods_dir()))
                            .collect();
                        let n = jobs.len();
                        dl.run(jobs, None).await.map_err(|e| e.to_string())?;
                        let skipped = out.iter().filter(|o| o.skipped.is_some()).count();
                        Ok::<String, String>(format!(
                            "optimized: {n} files installed, {skipped} mods skipped (not available for this version)"
                        ))
                    },
                    |r| Msg::OptimizeDone(r.unwrap_or_else(|e| format!("optimize failed: {e}"))),
                );
            }
            Msg::OptimizeDone(s) => {
                self.note = Some(s);
                if let Some(i) = self.current() {
                    self.mods = koko_core::mods::list(&i.mods_dir());
                }
            }
            Msg::TaskPause => {
                if let Some(t) = &self.task {
                    t.gate.set(!t.gate.is_paused());
                }
            }
            Msg::TaskCancel => {
                if let Some(t) = &self.task {
                    t.gate.set(false);
                    t.token.cancel();
                }
            }
            Msg::TaskDismiss => self.task = None,
            Msg::TaskRetry => {
                self.task = None;
                return self.launch();
            }
            Msg::LaunchFailed(e) => {
                if let Some(t) = &mut self.task {
                    t.failed = Some(if t.token.is_cancelled() {
                        "cancelled".to_string()
                    } else {
                        e.clone()
                    });
                }
                if let Some(tx) = &self.presence {
                    let _ = tx.send(crate::presence::Cmd::Stop);
                }
                self.running = false;
                self.progress = None;
                self.note = Some(e);
            }
            Msg::LoginStart => {
                self.note = None;
                let s = self.settings.clone();
                return Task::perform(
                    async move { service::login_begin(&s).await },
                    Msg::LoginCode,
                );
            }
            Msg::LoginCode(r) => match r {
                Ok(code) => {
                    let _ = koko_platform::open_url(&code.verification_uri);
                    self.login = Some(code.clone());
                    let (l, s) = (self.layout.clone(), self.settings.clone());
                    return Task::perform(
                        async move { service::login_finish(&l, &s, &code, &Keychain).await },
                        Msg::LoginDone,
                    );
                }
                Err(e) => self.note = Some(e),
            },
            Msg::LoginDone(r) => {
                self.login = None;
                match r {
                    Ok(name) => self.account = Some(name),
                    Err(e) => self.note = Some(e),
                }
            }
            Msg::SignOut => {
                if let Ok(mut a) = Accounts::load(&self.layout.accounts_file()) {
                    if let Some(uuid) = a.active_account().map(|r| r.uuid.clone()) {
                        let _ = a.remove(&uuid, &Keychain);
                        let _ = a.save(&self.layout.accounts_file());
                    }
                    self.account = a.active_account().map(account_label);
                }
            }
            Msg::OfflineName(v) => self.offline_name = v,
            Msg::AddOffline => {
                match Accounts::load(&self.layout.accounts_file())
                    .map_err(|e| e.to_string())
                    .and_then(|mut a| {
                        let rec = a
                            .add_offline(&self.offline_name)
                            .map_err(|e| e.to_string())?;
                        a.save(&self.layout.accounts_file())
                            .map_err(|e| e.to_string())?;
                        Ok(account_label(&rec))
                    }) {
                    Ok(label) => {
                        self.account = Some(label);
                        self.offline_name.clear();
                        self.note = Some(
                            "offline profile active. Online-mode servers and Realms need a Microsoft account."
                                .to_string(),
                        );
                    }
                    Err(e) => self.note = Some(e),
                }
            }
            Msg::RenameOffline(uuid) => {
                let r = Accounts::load(&self.layout.accounts_file())
                    .map_err(|e| e.to_string())
                    .and_then(|mut a| {
                        let rec = a
                            .rename_offline(&uuid, &self.offline_name)
                            .map_err(|e| e.to_string())?;
                        a.save(&self.layout.accounts_file())
                            .map_err(|e| e.to_string())?;
                        Ok((a.active_account().map(account_label), rec.name))
                    });
                match r {
                    Ok((label, name)) => {
                        self.account = label;
                        self.offline_name.clear();
                        self.note = Some(format!("renamed to {name}"));
                    }
                    Err(e) => self.note = Some(e),
                }
            }
            Msg::RemoveAccount(uuid) => {
                if let Ok(mut a) = Accounts::load(&self.layout.accounts_file()) {
                    let _ = a.remove(&uuid, &Keychain);
                    let _ = a.save(&self.layout.accounts_file());
                    self.account = a.active_account().map(account_label);
                }
            }
            Msg::UseAccount(uuid) => {
                if let Ok(mut a) = Accounts::load(&self.layout.accounts_file()) {
                    if a.set_active(&uuid) {
                        let _ = a.save(&self.layout.accounts_file());
                        self.account = a.active_account().map(account_label);
                    }
                }
            }
            Msg::ModToggle(i) => {
                if let Some(m) = self.mods.get(i) {
                    if let Err(e) = koko_core::mods::set_enabled(m, !m.enabled) {
                        self.note = Some(e.to_string());
                    }
                }
                return self.sync_selection();
            }
            Msg::ModsRefresh => return self.sync_selection(),
            Msg::ModsLoaded(mods) => {
                self.mods_loading = false;
                let jars: Vec<(String, std::path::PathBuf)> = mods
                    .iter()
                    .map(|m| (m.file_name.clone(), m.path.clone()))
                    .collect();
                self.mods = mods;
                return Task::perform(
                    async move {
                        jars.into_iter()
                            .filter_map(|(name, path)| {
                                koko_core::mods::read_icon(&path).map(|bytes| (name, bytes))
                            })
                            .collect::<Vec<_>>()
                    },
                    Msg::ModIconsDone,
                );
            }
            Msg::ModIconsDone(loaded) => {
                self.mod_icons = loaded
                    .into_iter()
                    .map(|(name, bytes)| (name, iced::widget::image::Handle::from_bytes(bytes)))
                    .collect();
            }
            Msg::SearchInput(s) => {
                self.query = s;
                self.search_seq += 1;
                let seq = self.search_seq;
                if self.query.trim().is_empty() {
                    self.hits.clear();
                    self.detail = None;
                    return Task::none();
                }
                return Task::perform(
                    async move { tokio::time::sleep(std::time::Duration::from_millis(350)).await },
                    move |_| Msg::SearchTick(seq),
                );
            }
            Msg::SearchTick(seq) => {
                if seq == self.search_seq && !self.query.trim().is_empty() {
                    return self.search();
                }
            }
            Msg::SearchRun => return self.search(),
            Msg::SearchDone(r) => {
                self.busy = false;
                match r {
                    Ok(h) => {
                        self.hits = h;
                        return self.load_icons();
                    }
                    Err(e) => self.note = Some(e),
                }
            }
            Msg::IconsDone(loaded) => {
                for (id, bytes) in loaded {
                    self.icons
                        .insert(id, iced::widget::image::Handle::from_bytes(bytes));
                }
            }
            Msg::ShowDetails(hit) => {
                self.detail = Some(ModDetail {
                    body: None,
                    body_items: None,
                    hit: hit.clone(),
                    versions: None,
                });
                let s = self.settings.clone();
                let pid_body = hit.project_id.clone();
                let body_task = Task::perform(
                    async move {
                        let dl = service::downloader(&s)?;
                        Modrinth::new(dl)
                            .project(&pid_body)
                            .await
                            .map(|p| p.body)
                            .map_err(|e| e.to_string())
                    },
                    Msg::DetailsBody,
                );
                if self.browse_kind != BrowseKind::Modpacks {
                    return body_task;
                }
                let s2 = self.settings.clone();
                let pid = hit.project_id.clone();
                let versions_task = Task::perform(
                    async move {
                        let dl = service::downloader(&s2).map_err(|e| e.to_string())?;
                        Modrinth::new(dl)
                            .versions(&pid, None, None)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Msg::DetailsVersions,
                );
                return Task::batch([body_task, versions_task]);
            }
            Msg::DetailsVersions(r) => {
                if let Some(d) = &mut self.detail {
                    match r {
                        Ok(v) => d.versions = Some(v),
                        Err(e) => self.note = Some(e),
                    }
                }
            }
            Msg::InstallPackVersion(hit, version_id) => {
                return self.install_pack(hit, Some(version_id));
            }
            Msg::DetailsBody(r) => {
                if let Some(d) = &mut self.detail {
                    match r {
                        Ok(b) => {
                            d.body_items = Some(iced::widget::markdown::parse(&b).collect());
                            d.body = Some(b);
                        }
                        Err(e) => self.note = Some(e),
                    }
                }
            }
            Msg::OpenUrl(u) => {
                if let Err(e) = koko_platform::open_url(&u) {
                    self.note = Some(format!("could not open link: {e}"));
                }
            }
            Msg::CloseDetails => self.detail = None,
            Msg::IconInput(s) => self.icon_input = s,
            Msg::SetIcon => {
                if let Some(i) = self.current().cloned() {
                    let src = std::path::PathBuf::from(self.icon_input.trim());
                    match std::fs::copy(&src, i.dir.join("icon.png")) {
                        Ok(_) => {
                            if let Some(inst) = self.instances.get_mut(self.selected.unwrap_or(0)) {
                                inst.config.icon = "icon.png".to_string();
                                self.note = Some(match inst.save() {
                                    Ok(()) => "icon set".to_string(),
                                    Err(e) => e.to_string(),
                                });
                            }
                            self.refresh_inst_icons();
                        }
                        Err(e) => self.note = Some(format!("cannot read that file: {e}")),
                    }
                }
            }
            Msg::ClearIcon => {
                if let Some(inst) = self.instances.get_mut(self.selected.unwrap_or(0)) {
                    let _ = std::fs::remove_file(inst.dir.join("icon.png"));
                    inst.config.icon = String::new();
                    self.note = Some(match inst.save() {
                        Ok(()) => "icon removed".to_string(),
                        Err(e) => e.to_string(),
                    });
                    self.refresh_inst_icons();
                }
            }
            Msg::BrowseKind(k) => {
                self.browse_kind = k;
                self.detail = None;
                // With an empty query this loads the top of the category, so
                // browse pages are never a blank "type to search" slate.
                return self.search();
            }
            Msg::InstallHit(hit) => return self.install_hit(hit),
            Msg::CheckUpdates => return self.check_updates(),
            Msg::UpdatesFound(r) => {
                self.busy = false;
                match r {
                    Ok(u) => {
                        self.note = Some(if u.is_empty() {
                            "everything is up to date".into()
                        } else {
                            format!("{} updates available", u.len())
                        });
                        self.updates = u;
                    }
                    Err(e) => self.note = Some(e),
                }
            }
            Msg::ApplyUpdates => return self.apply_updates(),
            Msg::UpdatesApplied(r) => {
                self.busy = false;
                self.updates.clear();
                self.note = Some(match r {
                    Ok(m) => m,
                    Err(e) => e,
                });
                return self.sync_selection();
            }
            Msg::UndoMods => {
                if let Some(i) = self.current() {
                    self.note = Some(match koko_core::modupdate::latest_snapshot(i) {
                        Some(snap) => match koko_core::modupdate::restore(i, &snap) {
                            Ok(n) => format!("restored {n} files from the last snapshot"),
                            Err(e) => e.to_string(),
                        },
                        None => "no snapshot to restore".into(),
                    });
                    self.updates.clear();
                    return self.sync_selection();
                }
            }
            Msg::Installed(r) => {
                self.busy = false;
                self.task = None;
                self.progress = None;
                match r {
                    Ok(names) => self.note = Some(format!("installed {}", names.join(", "))),
                    Err(e) => self.note = Some(e),
                }
                self.instances = load_instances(&self.layout);
                self.refresh_inst_icons();
                self.creating = false;
                return self.sync_selection();
            }
            Msg::MaxMem(s) => self.max_mem = s,
            Msg::JvmArgs(s) => self.jvm_args = s,
            Msg::Bd(k, v) => {
                self.bd.insert(k, v);
            }
            Msg::ApplyMemSuggestion => {
                let n = self.mods.len();
                self.max_mem = koko_core::tune::suggest_mem_mb(self.total_ram_mb, n).to_string();
            }
            Msg::JavasFound(found) => {
                self.javas = found;
                self.java_choice = self.current_java_choice();
            }
            Msg::JavaPick(c) => self.java_choice = Some(c),
            Msg::SaveOptions => {
                if let Some(idx) = self.selected {
                    if let Some(i) = self.instances.get_mut(idx) {
                        if let Ok(mb) = self.max_mem.trim().parse::<u32>() {
                            i.config.max_mem_mb = Some(mb.clamp(256, 65536));
                        }
                        i.config.jvm_args = launcher::split_args(&self.jvm_args);
                        if i.is_bedrock() {
                            if let Err(e) = apply_bedrock_fields(&self.bd, &mut i.config) {
                                self.note = Some(e);
                                return Task::none();
                            }
                        }
                        if let Some(c) = &self.java_choice {
                            i.config.java_path = c.path.clone();
                        }
                        self.note = Some(match i.save() {
                            Ok(()) => "saved".to_string(),
                            Err(e) => e.to_string(),
                        });
                    }
                }
            }
            Msg::SetClientId(s) => self.client_id = s,
            Msg::SaveSettings => {
                self.settings.ms_client_id = self.client_id.trim().to_string();
                self.settings.curseforge_api_key = self.cf_key.trim().to_string();
                self.save_settings();
                self.note = Some("saved".into());
            }
            Msg::SetCfKey(k) => self.cf_key = k,
            Msg::SetDiscordId(v) => self.discord_id = v,
            Msg::ApkPath(v) => self.apk_path = v,
            Msg::OnLaunch(v) => {
                self.settings.on_game_launch = v.into();
                self.save_settings();
            }
            Msg::GameStarted => {
                self.task = None;
                if self.settings.notifications {
                    let name = self
                        .current()
                        .map_or("Minecraft".to_string(), |i| i.config.name.clone());
                    koko_core::notify::send(
                        "Koko Launcher",
                        &format!("{name}: downloads finished, the game is starting"),
                    );
                }
                return match self.settings.on_game_launch.as_str() {
                    "minimize" => {
                        self.minimized_for_game = true;
                        iced::window::latest().then(|id| match id {
                            Some(id) => iced::window::minimize(id, true),
                            None => Task::none(),
                        })
                    }
                    "close" => iced::exit(),
                    _ => Task::none(),
                };
            }
            Msg::ToggleAutoKoko(on) => {
                self.settings.auto_update_koko = on;
                self.save_settings();
            }
            Msg::ToggleNotify(on) => {
                self.settings.notifications = on;
                self.save_settings();
                if on {
                    koko_core::notify::send("Koko Launcher", "Notifications are on.");
                }
            }
            Msg::ToggleAutoMcpe(on) => {
                self.settings.auto_update_mcpelauncher = on;
                self.save_settings();
            }
            Msg::AutoUpdate => {
                // Never touch anything while a game is starting or playing.
                if self.running || self.bedrock_busy || koko_core::bedrock::is_running() {
                    return Task::none();
                }
                let settings = self.settings.clone();
                let root = self.layout.root.clone();
                let has_bedrock = self.instances.iter().any(|i| i.is_bedrock());
                let stream = iced::stream::channel(
                    16,
                    async move |mut out: iced::futures::channel::mpsc::Sender<Msg>| {
                        use iced::futures::SinkExt;
                        let mut notes = Vec::new();
                        if let Ok(dl) = service::downloader(&settings) {
                            if settings.auto_update_koko {
                                match koko_core::update::apply(&dl, env!("CARGO_PKG_VERSION")).await
                                {
                                    Ok(m) if m.contains("already the latest") => {}
                                    Ok(m) => notes.push(m),
                                    Err(e) => notes.push(format!("Koko update: {e}")),
                                }
                            }
                            if settings.auto_update_mcpelauncher && has_bedrock {
                                match koko_core::bedrock::check_update(&dl, &root).await {
                                    Ok(Some(rel)) => {
                                        let tx =
                                            std::sync::Arc::new(std::sync::Mutex::new(out.clone()));
                                        let cb: koko_download::OnProgress = std::sync::Arc::new(
                                            move |p: koko_download::Progress| {
                                                if let Ok(mut tx) = tx.lock() {
                                                    let _ = tx.try_send(Msg::BedrockProgress(
                                                        p.bytes_done,
                                                        p.bytes_total,
                                                    ));
                                                }
                                            },
                                        );
                                        match koko_core::bedrock::update(&root, &dl, &rel, Some(cb))
                                            .await
                                        {
                                            Ok(_) => notes.push(format!(
                                                "mcpelauncher updated to v{}",
                                                rel.version
                                            )),
                                            Err(e) => notes.push(format!(
                                                "mcpelauncher update failed, the previous copy is kept: {e}"
                                            )),
                                        }
                                    }
                                    Ok(None) => {}
                                    Err(e) => notes.push(format!("mcpelauncher update check: {e}")),
                                }
                            }
                        }
                        let _ = out.send(Msg::AutoUpdateDone(notes)).await;
                    },
                );
                return Task::stream(stream);
            }
            Msg::AutoUpdateDone(notes) => {
                self.bedrock_dl = None;
                if !notes.is_empty() {
                    self.note = Some(notes.join(" | "));
                }
            }
            Msg::ImportApk => {
                let Some(b) = koko_core::bedrock::detect(&self.layout.root) else {
                    self.note = Some("press play first so Koko gets mcpelauncher".into());
                    return Task::none();
                };
                let root = self.layout.root.clone();
                let apks: Vec<std::path::PathBuf> = self
                    .apk_path
                    .split(',')
                    .map(|p| std::path::PathBuf::from(p.trim()))
                    .collect();
                self.bedrock_busy = true;
                self.note = Some("extracting the game files ...".into());
                return Task::perform(
                    async move {
                        koko_core::bedrock::import_apk(&b, &root, &apks)
                            .await
                            .map_err(|e| e.to_string())
                    },
                    Msg::ImportDone,
                );
            }
            Msg::ImportDone(r) => {
                self.bedrock_busy = false;
                match r {
                    Ok(()) => {
                        self.note = Some("game files imported, press play".into());
                        self.apk_path.clear();
                    }
                    Err(e) => self.note = Some(e),
                }
            }
            Msg::ToggleDiscord(on) => {
                self.settings.discord_presence = on;
                if !on {
                    if let Some(tx) = self.presence.take() {
                        let _ = tx.send(crate::presence::Cmd::Stop);
                    }
                }
                self.save_settings();
            }
            Msg::RunDoctor => {
                let layout = self.layout.clone();
                let s = self.settings.clone();
                return Task::perform(
                    async move {
                        match service::downloader(&s) {
                            Ok(dl) => koko_core::doctor::run_all(&layout, &dl).await,
                            Err(e) => vec![koko_core::doctor::Check {
                                name: "network",
                                level: koko_core::doctor::Level::Fail,
                                detail: e.to_string(),
                                fix: String::new(),
                            }],
                        }
                    },
                    Msg::DoctorDone,
                );
            }
            Msg::DoctorDone(c) => self.doctor = Some(c),
            Msg::CheckAppUpdate => {
                let s = self.settings.clone();
                return Task::perform(
                    async move {
                        match service::downloader(&s) {
                            Ok(dl) => koko_core::update::check(&dl, env!("CARGO_PKG_VERSION"))
                                .await
                                .map_err(|e| e.to_string()),
                            Err(e) => Err(e.to_string()),
                        }
                    },
                    Msg::AppUpdateDone,
                );
            }
            Msg::AppUpdateDone(r) => self.app_update = Some(r),
        }
        Task::none()
    }

    fn save_settings(&mut self) {
        if let Err(e) = self.settings.save(&self.layout.settings_file()) {
            self.note = Some(e.to_string());
        }
    }

    fn search(&mut self) -> Task<Msg> {
        let kind = self.browse_kind;
        let cur = self.current();
        if cur.is_none() && kind != BrowseKind::Modpacks {
            return Task::none();
        }
        let (mc, loader) = match cur {
            Some(i) => (Some(i.config.mc_version.clone()), i.config.loader.kind),
            None => (None, LoaderKind::Vanilla),
        };
        // Modpacks are filtered by nothing local: they create their own instance.
        let (mc, loader) = match kind {
            BrowseKind::Modpacks => (None, None),
            BrowseKind::ResourcePacks | BrowseKind::Shaders => (mc, None),
            BrowseKind::Mods => (
                mc,
                (loader != LoaderKind::Vanilla).then(|| loader.modrinth_slug()),
            ),
        };
        let q = self.query.clone();
        let s = self.settings.clone();
        self.busy = true;
        Task::perform(
            async move {
                let dl = service::downloader(&s)?;
                let pt = kind.project_type();
                Modrinth::new(dl)
                    .search(&q, pt, loader.as_deref(), mc.as_deref(), 0, 20)
                    .await
                    .map(|r| r.hits)
                    .map_err(|e| e.to_string())
            },
            Msg::SearchDone,
        )
    }

    /// Download the icon of every search hit we have not fetched yet.
    fn load_icons(&self) -> Task<Msg> {
        let want: Vec<(String, String)> = self
            .hits
            .iter()
            .filter(|h| !self.icons.contains_key(&h.project_id))
            .filter_map(|h| h.icon_url.clone().map(|u| (h.project_id.clone(), u)))
            .collect();
        if want.is_empty() {
            return Task::none();
        }
        let s = self.settings.clone();
        Task::perform(
            async move {
                let dl = service::downloader(&s).ok()?;
                let client = dl.client().clone();
                let fetches = want.into_iter().map(|(id, url)| {
                    let client = client.clone();
                    async move {
                        let bytes = client.get(&url).send().await.ok()?.bytes().await.ok()?;
                        Some((id, bytes.to_vec()))
                    }
                });
                let out: Vec<(String, Vec<u8>)> = iced::futures::future::join_all(fetches)
                    .await
                    .into_iter()
                    .flatten()
                    .collect();
                Some(out)
            },
            |r| Msg::IconsDone(r.unwrap_or_default()),
        )
    }

    fn check_updates(&mut self) -> Task<Msg> {
        let Some(i) = self.current().cloned() else {
            return Task::none();
        };
        if i.config.loader.kind == LoaderKind::Vanilla {
            self.note = Some("this instance has no mod loader".into());
            return Task::none();
        }
        self.busy = true;
        let s = self.settings.clone();
        Task::perform(
            async move {
                let dl = service::downloader(&s)?;
                koko_core::modupdate::plan(&i, &Modrinth::new(dl))
                    .await
                    .map_err(|e| e.to_string())
            },
            Msg::UpdatesFound,
        )
    }

    fn apply_updates(&mut self) -> Task<Msg> {
        let Some(i) = self.current().cloned() else {
            return Task::none();
        };
        let ups = self.updates.clone();
        self.busy = true;
        let s = self.settings.clone();
        Task::perform(
            async move {
                let dl = service::downloader(&s)?;
                koko_core::modupdate::apply(&i, &dl, &ups)
                    .await
                    .map(|_| {
                        format!(
                            "updated {} mods. Undo restores the snapshot taken first.",
                            ups.len()
                        )
                    })
                    .map_err(|e| e.to_string())
            },
            Msg::UpdatesApplied,
        )
    }

    /// Download and import a Modrinth modpack as a new instance, through the
    /// task bar. `version_id` picks an exact pack version (the details view's
    /// version picker); `None` takes the newest release.
    fn install_pack(&mut self, hit: Hit, version_id: Option<String>) -> Task<Msg> {
        let s = self.settings.clone();
        let root = self.layout.instances();
        self.busy = true;
        let gate = Arc::new(koko_download::PauseGate::default());
        let token = koko_download::CancellationToken::new();
        self.task = Some(TaskCtl {
            title: format!("installing {}", hit.title),
            gate: gate.clone(),
            token: token.clone(),
            failed: None,
        });
        self.progress = Some((0, 1));
        let stream = iced::stream::channel(
            256,
            async move |mut out: iced::futures::channel::mpsc::Sender<Msg>| {
                use iced::futures::SinkExt;
                let tx = std::sync::Mutex::new(out.clone());
                let cb: koko_download::OnProgress =
                    std::sync::Arc::new(move |p: koko_download::Progress| {
                        if let Ok(mut t) = tx.lock() {
                            let _ = t.try_send(Msg::Progress(p.files_done, p.files_total));
                        }
                    });
                let r: Result<Vec<String>, String> = async {
                    let dl = service::downloader(&s)?.with_gate(gate).with_cancel(token);
                    let api = Modrinth::new(dl.clone());
                    let version = match &version_id {
                        // the version picked in the details view
                        Some(id) => api.version_by_id(id).await.map_err(|e| e.to_string())?,
                        None => api
                            .versions(&hit.project_id, None, None)
                            .await
                            .map_err(|e| e.to_string())?
                            .into_iter()
                            .find(|v| v.version_type == "release")
                            .ok_or_else(|| "the pack has no release".to_string())?,
                    };
                    let file = version
                        .files
                        .iter()
                        .find(|f| f.primary)
                        .or_else(|| version.files.first())
                        .cloned()
                        .ok_or_else(|| "the pack has no files".to_string())?;
                    let tmp = std::env::temp_dir().join(format!("koko-pack-{}.mrpack", hit.slug));
                    dl.run(
                        vec![koko_download::Job::new(&file.url, &tmp)],
                        Some(cb.clone()),
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                    let inst = koko_core::mrpack::import(&tmp, &root, &dl, Some(cb))
                        .await
                        .map_err(|e| e.to_string())?;
                    let _ = std::fs::remove_file(&tmp);
                    Ok(vec![format!("{} (new instance)", inst.config.name)])
                }
                .await;
                let _ = out.send(Msg::Installed(r)).await;
            },
        );
        Task::run(stream, |m| m)
    }

    fn install_hit(&mut self, hit: Hit) -> Task<Msg> {
        let kind = self.browse_kind;
        let s = self.settings.clone();
        match kind {
            BrowseKind::Modpacks => self.install_pack(hit, None),
            BrowseKind::ResourcePacks | BrowseKind::Shaders => {
                let Some(i) = self.current().cloned() else {
                    return Task::none();
                };
                self.busy = true;
                Task::perform(
                    async move {
                        let dl = service::downloader(&s)?;
                        let api = Modrinth::new(dl.clone());
                        let vers = api
                            .versions(&hit.project_id, None, Some(&i.config.mc_version))
                            .await
                            .map_err(|e| e.to_string())?;
                        let file = vers
                            .into_iter()
                            .next()
                            .and_then(|v| {
                                let mut files = v.files.into_iter();
                                files.find(|f| f.primary).or_else(|| files.next())
                            })
                            .ok_or_else(|| {
                                format!(
                                    "no {} for this Minecraft version",
                                    kind.label().trim_end_matches('s')
                                )
                            })?;
                        let dir = i.game_dir().join(match kind {
                            BrowseKind::ResourcePacks => "resourcepacks",
                            _ => "shaderpacks",
                        });
                        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                        dl.run(
                            vec![koko_download::Job::new(&file.url, dir.join(&file.filename))],
                            None,
                        )
                        .await
                        .map_err(|e| e.to_string())?;
                        Ok(vec![file.filename])
                    },
                    Msg::Installed,
                )
            }
            BrowseKind::Mods => {
                let Some(i) = self.current().cloned() else {
                    return Task::none();
                };
                if i.config.loader.kind == LoaderKind::Vanilla {
                    self.note = Some("this instance has no mod loader".into());
                    return Task::none();
                }
                self.busy = true;
                Task::perform(
                    async move {
                        let dl = service::downloader(&s)?;
                        let loader = i.config.loader.kind.modrinth_slug();
                        let plan = Modrinth::new(dl.clone())
                            .plan_install(
                                &hit.slug,
                                &loader,
                                &i.config.mc_version,
                                &BTreeSet::new(),
                            )
                            .await
                            .map_err(|e| e.to_string())?;
                        let jobs = plan.iter().map(|p| p.job(&i.mods_dir())).collect();
                        dl.run(jobs, None).await.map_err(|e| e.to_string())?;
                        Ok(plan.into_iter().map(|p| p.filename).collect())
                    },
                    Msg::Installed,
                )
            }
        }
    }

    fn launch(&mut self) -> Task<Msg> {
        let Some(inst) = self.current().cloned() else {
            return Task::none();
        };
        if inst.is_bedrock() {
            match koko_core::bedrock::detect(&self.layout.root) {
                Some(b) => {
                    let label = b.label();
                    match koko_core::bedrock::launch_command(&b, &self.layout.root, &inst) {
                        Err(e) => self.note = Some(e),
                        Ok((cmd, build)) => match koko_core::bedrock::spawn_logged(cmd, &inst) {
                            Ok(_child) => {
                                self.log.push(format!(
                                    "started {label} with game build {}, straight into the game",
                                    build.id
                                ));
                            }
                            Err(e) => self.note = Some(format!("could not start the game: {e}")),
                        },
                    }
                    return Task::none();
                }
                None => {
                    // Koko sets mcpelauncher up itself: download the official
                    // build once, unpack it, then come back here to start it.
                    if self.bedrock_busy {
                        return Task::none();
                    }
                    self.bedrock_busy = true;
                    self.bedrock_dl = None;
                    self.note = None;
                    self.log.push(format!(
                        "getting mcpelauncher v{} (official build, one time) ...",
                        koko_core::bedrock::MCPE_VERSION
                    ));
                    let root = self.layout.root.clone();
                    let settings = self.settings.clone();
                    let stream = iced::stream::channel(
                        16,
                        async move |mut out: iced::futures::channel::mpsc::Sender<Msg>| {
                            use iced::futures::SinkExt;
                            let dl = match service::downloader(&settings) {
                                Ok(dl) => dl,
                                Err(e) => {
                                    let _ = out.send(Msg::BedrockSetupDone(Err(e))).await;
                                    return;
                                }
                            };
                            let tx = std::sync::Arc::new(std::sync::Mutex::new(out.clone()));
                            let cb: koko_download::OnProgress =
                                std::sync::Arc::new(move |p: koko_download::Progress| {
                                    if let Ok(mut tx) = tx.lock() {
                                        let _ = tx.try_send(Msg::BedrockProgress(
                                            p.bytes_done,
                                            p.bytes_total,
                                        ));
                                    }
                                });
                            let r = koko_core::bedrock::install(&root, &dl, Some(cb))
                                .await
                                .map(|b| b.label())
                                .map_err(|e| e.to_string());
                            let _ = out.send(Msg::BedrockSetupDone(r)).await;
                        },
                    );
                    return Task::stream(stream);
                }
            }
        }
        if self.running {
            return Task::none();
        }
        if self.account.is_none() {
            self.note = Some("add an offline profile or sign in with Microsoft (Account)".into());
            return Task::none();
        }
        self.running = true;
        self.log.clear();
        self.note = None;
        let gate = Arc::new(koko_download::PauseGate::default());
        let token = koko_download::CancellationToken::new();
        self.task = Some(TaskCtl {
            title: format!("launching {}", inst.config.name),
            gate: gate.clone(),
            token: token.clone(),
            failed: None,
        });
        if self.settings.discord_presence {
            let tx = self.presence.get_or_insert_with(crate::presence::spawn);
            let _ = tx.send(crate::presence::Cmd::Start {
                app_id: self.settings.discord_app_id.clone(),
                instance: inst.config.name.clone(),
            });
        }
        let (layout, settings, stop) = (
            self.layout.clone(),
            self.settings.clone(),
            self.stop.clone(),
        );
        let stream = iced::stream::channel(
            256,
            async move |mut out: iced::futures::channel::mpsc::Sender<Msg>| {
                use iced::futures::SinkExt;
                let _ = out.send(Msg::GameLine("signing in...".into())).await;
                let account = match service::launch_account(&layout, &settings, &Keychain).await {
                    Ok(a) => a,
                    Err(e) => {
                        let _ = out.send(Msg::LaunchFailed(e)).await;
                        return;
                    }
                };
                let _ = out.send(Msg::GameLine("account ready".into())).await;
                let dl = match service::downloader(&settings) {
                    Ok(d) => d.with_gate(gate).with_cancel(token),
                    Err(e) => {
                        let _ = out.send(Msg::LaunchFailed(e)).await;
                        return;
                    }
                };
                let installer = koko_core::install::Installer::new(layout.clone(), dl);
                let tx = std::sync::Mutex::new(out.clone());
                let cb: koko_download::OnProgress = Arc::new(move |p| {
                    if let Ok(mut t) = tx.lock() {
                        let _ = t.try_send(Msg::Progress(p.files_done, p.files_total));
                    }
                });
                let _ = out
                    .send(Msg::GameLine(
                        "checking game files (any downloads show above)".into(),
                    ))
                    .await;
                let ready =
                    match launcher::prepare(&layout, &installer, &inst, account, None, Some(cb))
                        .await
                    {
                        Ok(r) => r,
                        Err(e) => {
                            let _ = out.send(Msg::LaunchFailed(e.to_string())).await;
                            return;
                        }
                    };
                let _ = out
                    .send(Msg::GameLine("all files ready, starting the game".into()))
                    .await;
                let (etx, mut erx) = tokio::sync::mpsc::unbounded_channel();
                let proc = match koko_launch::spawn(&ready.command, &ready.env, etx) {
                    Ok(p) => p,
                    Err(e) => {
                        let _ = out.send(Msg::LaunchFailed(e.to_string())).await;
                        return;
                    }
                };
                let started = koko_core::instance::now();
                let _ = out.send(Msg::GameStarted).await;
                loop {
                    tokio::select! {
                        e = erx.recv() => match e {
                            Some(Event::Line { text, .. }) => {
                                let _ = out.send(Msg::GameLine(text)).await;
                            }
                            Some(Event::Exited { code }) => {
                                let mut inst = inst.clone();
                                let _ = inst.record_played(started, koko_core::instance::now());
                                let _ = out.send(Msg::GameExit(code)).await;
                                return;
                            }
                            None => {
                                let _ = out.send(Msg::GameExit(None)).await;
                                return;
                            }
                        },
                        _ = stop.notified() => {
                            proc.stop(std::time::Duration::from_secs(10)).await;
                        }
                    }
                }
            },
        );
        Task::run(stream, |m| m)
    }
}

// ---------------------------------------------------------------- views

fn label<'a>(p: &'static Palette, s: impl text::IntoFragment<'a>) -> iced::widget::Text<'a> {
    text(s).size(design::TEXT_SM).color(p.ink2)
}

fn heading<'a>(p: &'static Palette, s: impl text::IntoFragment<'a>) -> iced::widget::Text<'a> {
    text(s).size(design::TEXT_XL).color(p.ink)
}

fn btn<'a>(
    p: &'static Palette,
    s: &'a str,
    kind: Kind,
    on: Option<Msg>,
) -> iced::widget::Button<'a, Msg> {
    let b = button(text(s).size(design::TEXT_BASE))
        .padding([design::SPACE_2, design::SPACE_3])
        .style(move |_, st| button_style(p, kind, st));
    match on {
        Some(m) => b.on_press(m),
        None => b,
    }
}

fn field<'a>(
    p: &'static Palette,
    ph: &'a str,
    v: &'a str,
    f: fn(String) -> Msg,
) -> iced::widget::TextInput<'a, Msg> {
    text_input(ph, v)
        .on_input(f)
        .padding(design::SPACE_2)
        .size(design::TEXT_BASE)
        .style(move |_, s| field_style(p, s))
}

fn apply_bedrock_fields(
    d: &std::collections::BTreeMap<String, String>,
    c: &mut koko_core::instance::InstanceConfig,
) -> Result<(), String> {
    let g = |k: &str| d.get(k).map(|s| s.trim().to_string()).unwrap_or_default();
    let num = |k: &str| -> Result<Option<u32>, String> {
        let v = g(k);
        if v.is_empty() {
            return Ok(None);
        }
        v.parse::<u32>()
            .ok()
            .filter(|n| (100..=16384).contains(n))
            .map(Some)
            .ok_or(format!("window {k} takes a number from 100 to 16384"))
    };
    let w = num("w")?;
    let h = num("h")?;
    let gpu = g("gpu");
    if !["", "offload", "nvidia"].contains(&gpu.as_str()) {
        return Err("gpu takes offload, nvidia, or empty".into());
    }
    let vs = g("vsync");
    if !["", "on", "off"].contains(&vs.as_str()) {
        return Err("driver vsync takes on, off, or empty".into());
    }
    let mut env = std::collections::BTreeMap::new();
    for kv in launcher::split_args(&g("env")) {
        match kv.split_once('=') {
            Some((k, v)) if !k.is_empty() => {
                env.insert(k.to_string(), v.to_string());
            }
            _ => return Err(format!("environment entry {kv} must look like KEY=VALUE")),
        }
    }
    let mut opts = std::collections::BTreeMap::new();
    for k in koko_core::bedrock_options::KNOWN {
        let v = g(&format!("opt:{}", k.key));
        if !v.is_empty() {
            let n = koko_core::bedrock_options::normalise(k.key, &v).map_err(|e| e.to_string())?;
            opts.insert(k.key.to_string(), n);
        }
    }
    c.width = w;
    c.height = h;
    c.bedrock_gpu = gpu;
    c.bedrock_driver_vsync = vs;
    c.bedrock_no_audio = g("nosound") == "1";
    c.bedrock_gles = g("gles") == "1";
    c.bedrock_texture_patch = g("tp") == "1";
    c.bedrock_free_only = g("free") == "1";
    c.bedrock_software_gl = g("sw") == "1";
    c.force_x11 = g("x11") == "1";
    c.bedrock_v8_flags = g("v8");
    c.bedrock_mods = g("mods")
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    c.bedrock_extra_args = g("extra");
    c.bedrock_mesa_gl = g("mesa");
    c.wrapper = g("wrapper");
    c.tools = ["gamemode", "mangohud", "prime"]
        .iter()
        .filter(|t| g(&format!("tool:{t}")) == "1")
        .map(|t| t.to_string())
        .collect();
    c.env = env;
    c.bedrock_game_options = opts;
    Ok(())
}

const PALETTE_INPUT: &str = "palette-input";

impl App {
    fn subscription(&self) -> iced::Subscription<Msg> {
        let keys = iced::event::listen_with(|event, _status, _window| match event {
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                Some(Msg::Key(key, modifiers))
            }
            _ => None,
        });
        if self.page == Page::Instances && self.tab == Tab::Logs && !self.creating {
            let tick =
                iced::time::every(std::time::Duration::from_secs(2)).map(|_| Msg::LogsRefresh);
            iced::Subscription::batch([keys, tick])
        } else {
            keys
        }
    }

    /// Every action the palette can run, in the order shown when the query is empty.
    fn palette_commands(&self) -> Vec<(String, Msg)> {
        let mut v: Vec<(String, Msg)> = Vec::new();
        if let Some(i) = self.selected.and_then(|i| self.instances.get(i)) {
            if self.running {
                v.push((format!("Stop {}", i.config.name), Msg::Stop));
            } else {
                v.push((format!("Launch {}", i.config.name), Msg::Launch));
            }
        }
        v.push(("New instance".into(), Msg::NewToggle));
        for (i, inst) in self.instances.iter().enumerate() {
            v.push((format!("Open {}", inst.config.name), Msg::Pick(i)));
        }
        for (name, t) in [
            ("Mods", Tab::Mods),
            ("Worlds", Tab::Worlds),
            ("Packs", Tab::Packs),
            ("Logs", Tab::Logs),
            ("Servers", Tab::Servers),
            ("Options", Tab::Options),
        ] {
            v.push((format!("Show {name} tab"), Msg::Tab(t)));
        }
        v.push(("Go to Instances".into(), Msg::Go(Page::Instances)));
        v.push(("Go to Account".into(), Msg::Go(Page::Account)));
        v.push(("Go to Settings".into(), Msg::Go(Page::Settings)));
        // Settings search: each setting is a palette entry that jumps to where it lives.
        for (name, page) in [
            ("Setting: Microsoft client id", Page::Settings),
            ("Setting: CurseForge API key", Page::Settings),
            ("Setting: Discord game status", Page::Settings),
            ("Setting: what happens when a game starts", Page::Settings),
            ("Setting: automatic Koko updates", Page::Settings),
            ("Setting: crash notifications", Page::Settings),
            (
                "Setting: keep mcpelauncher up to date (Bedrock)",
                Page::Settings,
            ),
        ] {
            v.push((name.into(), Msg::Go(page)));
        }
        for name in [
            "Setting: Java version for this instance",
            "Setting: memory for this instance",
            "Setting: JVM flag presets",
            "Setting: install optimized mods",
            "Setting: Bedrock window size, GPU, graphics and game options",
        ] {
            v.push((name.into(), Msg::Tab(Tab::Options)));
        }
        v.push(("Toggle light and dark theme".into(), Msg::ToggleTheme));
        v.push(("Open instance folder".into(), Msg::OpenFolder));
        v.push(("Run doctor".into(), Msg::RunDoctor));
        v.push(("Check for Koko updates".into(), Msg::CheckAppUpdate));
        v
    }

    fn palette_hits(&self) -> Vec<(String, Msg)> {
        let all = self.palette_commands();
        let labels: Vec<String> = all.iter().map(|(l, _)| l.clone()).collect();
        crate::palette::rank(&self.palette_query, &labels)
            .into_iter()
            .map(|i| all[i].clone())
            .collect()
    }

    fn palette_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        let hits = self.palette_hits();
        let mut list = Column::new().spacing(2);
        for (i, (label, _)) in hits.iter().take(9).enumerate() {
            let sel = i == self.palette_sel;
            list = list.push(
                button(text(label.clone()).size(design::TEXT_BASE))
                    .on_press(Msg::PaletteRun(Some(i)))
                    .width(Fill)
                    .padding(design::SPACE_2)
                    .style(move |_, st| {
                        button_style(p, if sel { Kind::Selected } else { Kind::Quiet }, st)
                    }),
            );
        }
        if hits.is_empty() {
            list = list.push(
                text("nothing matches")
                    .size(design::TEXT_BASE)
                    .color(p.ink3),
            );
        }
        let input = text_input("Type a command", &self.palette_query)
            .id(PALETTE_INPUT)
            .on_input(Msg::PaletteQuery)
            .on_submit(Msg::PaletteRun(None))
            .padding(design::SPACE_2)
            .size(design::TEXT_BASE)
            .style(move |_, s| field_style(p, s));
        let card = container(column![input, list].spacing(design::SPACE_2))
            .padding(design::SPACE_3)
            .width(Length::Fixed(460.0))
            .style(move |_| panel(p));
        container(card)
            .width(Fill)
            .height(Fill)
            .align_x(iced::Center)
            .padding(iced::Padding {
                top: 80.0,
                ..Default::default()
            })
            .into()
    }

    fn view(&self) -> Element<'_, Msg> {
        let p = palette(self.theme);
        let body: Element<Msg> = if let Some(d) = &self.detail {
            // mod/modpack details overlay every page: the new-instance modpack
            // path and the browse view both open it
            self.detail_view(p, d)
        } else {
            match self.page {
                Page::Setup => self.setup_view(p),
                Page::Instances => self.instances_view(p),
                Page::Account => self.account_view(p),
                Page::Settings => self.settings_view(p),
            }
        };
        let mut main = column![].spacing(design::SPACE_3);
        if let Some(n) = &self.note {
            main = main.push(
                container(text(n.as_str()).size(design::TEXT_BASE).color(p.ink))
                    .padding(design::SPACE_2)
                    .width(Fill)
                    .style(move |_| panel(p)),
            );
        }
        if let Some(t) = &self.task {
            main = main.push(self.task_bar(p, t));
        }
        main = main.push(body);
        // The logs and play tabs size their log panels with height(Fill), which
        // only works when the page is NOT wrapped in a scrollable (inside one,
        // Fill has no bound and collapses). Their content is built to fit.
        let fills_page = self.page == Page::Instances
            && !self.creating
            && !self.instances.is_empty()
            && matches!(self.tab, Tab::Logs | Tab::Play);
        let inner: Element<Msg> = if fills_page {
            main.height(Fill).into()
        } else {
            scrollable(main).into()
        };
        let base = container(row![
            self.sidebar(p),
            container(inner)
                .padding(design::SPACE_4)
                .width(Fill)
                .height(Fill)
        ])
        .style(move |_| fill(p.bg));
        if self.palette_open {
            iced::widget::stack![base, self.palette_view(p)].into()
        } else {
            base.into()
        }
    }

    fn sidebar(&self, p: &'static Palette) -> Element<'_, Msg> {
        let mut list = Column::new().spacing(2);
        for (i, inst) in self.instances.iter().enumerate() {
            let sel = self.selected == Some(i) && self.page == Page::Instances && !self.creating;
            let icon_el: Element<'_, Msg> = match self.inst_icons.get(i).and_then(|h| h.as_ref()) {
                Some(handle) => image(handle.clone())
                    .width(Length::Fixed(28.0))
                    .height(Length::Fixed(28.0))
                    .into(),
                None => space()
                    .width(Length::Fixed(28.0))
                    .height(Length::Fixed(28.0))
                    .into(),
            };
            list = list.push(
                button(
                    row![icon_el, {
                        let mut card = column![
                            text(inst.config.name.as_str()).size(design::TEXT_BASE),
                            text(if inst.is_bedrock() {
                                "Bedrock Edition".to_string()
                            } else {
                                format!(
                                    "{} {}",
                                    inst.config.mc_version,
                                    inst.config.loader.kind.label()
                                )
                            })
                            .size(design::TEXT_XS)
                            .color(p.ink3),
                        ]
                        .spacing(2);
                        if inst.config.play_time_secs > 0 {
                            card = card.push(
                                text(played_line(inst.config.play_time_secs))
                                    .size(design::TEXT_XS)
                                    .color(p.ink3),
                            );
                        }
                        card
                    }]
                    .spacing(design::SPACE_2)
                    .align_y(iced::Center),
                )
                .on_press(Msg::Pick(i))
                .width(Fill)
                .padding(design::SPACE_2)
                .style(move |_, st| {
                    button_style(p, if sel { Kind::Selected } else { Kind::Quiet }, st)
                }),
            );
        }
        let account = self
            .account
            .clone()
            .unwrap_or_else(|| "sign in".to_string());
        let theme_icon = if self.theme == DTheme::Dark {
            SUN
        } else {
            MOON
        };
        container(
            column![
                row![
                    text("koko").size(design::TEXT_LG).color(p.ink),
                    space().width(Fill),
                    button(icon(PLUS, design::SIZE_ICON, p.ink))
                        .on_press(Msg::NewToggle)
                        .padding(design::SPACE_1)
                        .style(move |_, st| button_style(p, Kind::Quiet, st)),
                ],
                scrollable(list).height(Fill),
                row![
                    button(text(account).size(design::TEXT_BASE))
                        .on_press(Msg::Go(Page::Account))
                        .width(Fill)
                        .padding(design::SPACE_2)
                        .style(move |_, st| button_style(p, Kind::Quiet, st)),
                    button(icon(SETTINGS, design::SIZE_ICON, p.ink2))
                        .on_press(Msg::Go(Page::Settings))
                        .padding(design::SPACE_2)
                        .style(move |_, st| button_style(p, Kind::Quiet, st)),
                    button(icon(theme_icon, design::SIZE_ICON, p.ink2))
                        .on_press(Msg::ToggleTheme)
                        .padding(design::SPACE_2)
                        .style(move |_, st| button_style(p, Kind::Quiet, st)),
                ]
                .spacing(2),
            ]
            .spacing(design::SPACE_3),
        )
        .width(design::SIZE_LIST)
        .height(Fill)
        .padding(design::SPACE_3)
        .style(move |_| fill(p.surface))
        .into()
    }

    fn instances_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        if self.creating || self.instances.is_empty() {
            return self.new_view(p);
        }
        let Some(inst) = self.current() else {
            return self.new_view(p);
        };
        let tabs = row![
            self.tab_btn(p, "play", Tab::Play),
            self.tab_btn(p, "mods", Tab::Mods),
            self.tab_btn(p, "worlds", Tab::Worlds),
            self.tab_btn(p, "packs", Tab::Packs),
            self.tab_btn(p, "logs", Tab::Logs),
            self.tab_btn(p, "servers", Tab::Servers),
            self.tab_btn(p, "options", Tab::Options),
        ]
        .spacing(design::SPACE_1);
        let bedrock_only = inst.is_bedrock()
            && !matches!(
                self.tab,
                Tab::Play | Tab::Worlds | Tab::Packs | Tab::Options
            );
        let content: Element<Msg> = match (self.tab, bedrock_only) {
            (Tab::Play, _) => self.play_view(p, inst),
            (_, true) => label(
                p,
                "Bedrock instances run through mcpelauncher; this tab applies to Java Edition.",
            )
            .into(),
            (Tab::Mods, _) => self.mods_view(p, inst),
            (Tab::Worlds, _) => self.worlds_view(p, inst),
            (Tab::Packs, _) => self.packs_view(p, inst),
            (Tab::Logs, _) => self.logs_view(p),
            (Tab::Servers, _) => self.servers_view(p),
            (Tab::Options, _) => self.options_view(p),
        };
        column![
            heading(p, inst.config.name.as_str()),
            label(
                p,
                if inst.is_bedrock() {
                    "Minecraft Bedrock Edition / via mcpelauncher".to_string()
                } else {
                    format!(
                        "Minecraft {} / {} {}",
                        inst.config.mc_version,
                        inst.config.loader.kind.label(),
                        inst.config.loader.version
                    )
                }
            ),
            tabs,
            content,
        ]
        .spacing(design::SPACE_3)
        .height(Fill)
        .into()
    }

    fn tab_btn(&self, p: &'static Palette, name: &'static str, t: Tab) -> Element<'_, Msg> {
        let sel = self.tab == t;
        button(text(name).size(design::TEXT_BASE))
            .on_press(Msg::Tab(t))
            .padding([design::SPACE_1, design::SPACE_3])
            .style(move |_, st| button_style(p, if sel { Kind::Selected } else { Kind::Quiet }, st))
            .into()
    }

    fn new_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        let mode_btn = |m: NewMode, name: &'static str| {
            btn(
                p,
                name,
                if self.new_mode == m {
                    Kind::Selected
                } else {
                    Kind::Quiet
                },
                Some(Msg::NewModeSet(m)),
            )
        };
        let modes = row![
            mode_btn(NewMode::Blank, "blank"),
            mode_btn(NewMode::Modpack, "modpack"),
            mode_btn(NewMode::Import, "import"),
        ]
        .spacing(design::SPACE_1);
        match self.new_mode {
            NewMode::Modpack => return self.new_modpack_view(p, modes),
            NewMode::Import => return self.new_import_view(p, modes),
            NewMode::Blank => {}
        }
        let create = if self.busy || self.new_name.trim().is_empty() {
            None
        } else {
            Some(Msg::NewCreate)
        };
        let mut c = column![
            heading(p, "new instance"),
            modes,
            row![
                btn(
                    p,
                    "java edition",
                    if self.new_bedrock {
                        Kind::Quiet
                    } else {
                        Kind::Selected
                    },
                    Some(Msg::NewEdition(false))
                ),
                btn(
                    p,
                    "bedrock",
                    if self.new_bedrock {
                        Kind::Selected
                    } else {
                        Kind::Quiet
                    },
                    Some(Msg::NewEdition(true))
                ),
            ]
            .spacing(design::SPACE_1),
            label(p, "name"),
            field(p, "My instance", &self.new_name, Msg::NewName),
        ]
        .spacing(design::SPACE_2);
        if self.new_bedrock {
            c = c.push(
                text(koko_core::bedrock::REQUIREMENTS)
                    .size(design::TEXT_SM)
                    .color(p.ink3),
            );
        } else {
            c = c.push(label(p, "minecraft version"));
            c = c.push(pick_list(
                self.versions.clone(),
                self.new_version.clone(),
                Msg::NewVersion,
            ));
            c = c.push(label(p, "loader"));
            c = c.push(pick_list(LOADERS, Some(self.new_loader), Msg::NewLoader));
        }
        c.push(btn(
            p,
            if self.busy { "creating..." } else { "create" },
            Kind::Primary,
            create,
        ))
        .max_width(420)
        .into()
    }

    /// Modpack path of the new-instance view: live search, install creates the instance.
    fn new_modpack_view<'a>(
        &'a self,
        p: &'static Palette,
        modes: iced::widget::Row<'a, Msg>,
    ) -> Element<'a, Msg> {
        let mut found = Column::new().spacing(2);
        for h in &self.hits {
            found = found.push(
                row![
                    self.hit_icon(h, 32.0),
                    column![
                        text(h.title.as_str()).size(design::TEXT_BASE).color(p.ink),
                        text(h.description.as_str())
                            .size(design::TEXT_SM)
                            .color(p.ink3),
                    ]
                    .width(Fill),
                    btn(p, "details", Kind::Quiet, Some(Msg::ShowDetails(h.clone()))),
                    btn(
                        p,
                        "install",
                        Kind::Primary,
                        (!self.busy).then(|| Msg::InstallHit(h.clone())),
                    ),
                ]
                .spacing(design::SPACE_2)
                .align_y(iced::Center),
            );
        }
        column![
            heading(p, "new instance"),
            modes,
            field(p, "search modrinth modpacks", &self.query, Msg::SearchInput),
            if self.hits.is_empty() {
                container(label(p, "loading the top modpacks..."))
            } else {
                container(scrollable(found).height(Fill))
            },
        ]
        .spacing(design::SPACE_2)
        .into()
    }

    /// Import path of the new-instance view: .mrpack, CurseForge zip or a Prism/MultiMC folder.
    fn new_import_view<'a>(
        &'a self,
        p: &'static Palette,
        modes: iced::widget::Row<'a, Msg>,
    ) -> Element<'a, Msg> {
        column![
            heading(p, "new instance"),
            modes,
            label(p, "path to a .mrpack, a CurseForge pack zip, or a Prism/MultiMC instance folder"),
            field(
                p,
                "/path/to/pack.mrpack or instance folder",
                &self.import_path,
                Msg::ImportPathInput,
            ),
            btn(
                p,
                if self.busy { "importing..." } else { "import" },
                Kind::Primary,
                (!self.busy && !self.import_path.trim().is_empty()).then_some(Msg::ImportPathRun),
            ),
            text("A CurseForge zip needs the CurseForge API key in settings for files it cannot download. A Prism/MultiMC folder keeps its worlds, mods and settings.")
                .size(design::TEXT_SM)
                .color(p.ink3),
        ]
        .spacing(design::SPACE_2)
        .max_width(420)
        .into()
    }

    fn play_view(&self, p: &'static Palette, inst: &Instance) -> Element<'_, Msg> {
        let action = if self.running {
            btn(p, "stop", Kind::Danger, Some(Msg::Stop))
        } else {
            btn(p, "play", Kind::Primary, Some(Msg::Launch))
        };
        let mut c = column![row![
            action,
            btn(p, "open folder", Kind::Quiet, Some(Msg::OpenFolder)),
            btn(p, "delete", Kind::Quiet, Some(Msg::Delete)),
        ]
        .spacing(design::SPACE_2)]
        .spacing(design::SPACE_3);
        if inst.is_bedrock() {
            let backend = koko_core::bedrock::detect(&self.layout.root);
            c = c.push(label(
                p,
                match &backend {
                    Some(b) => b.label(),
                    None => {
                        "mcpelauncher not set up yet - press play and Koko gets it for you (headless client, one time)".to_string()
                    }
                },
            ));
            if backend.is_some() && !koko_core::bedrock::game_ready(&self.layout.root) {
                c = c.push(label(
                    p,
                    "game files: none yet. Import your own Minecraft Bedrock APK once (path, or several separated by commas)",
                ));
                c = c.push(
                    row![
                        field(p, "/path/to/minecraft.apk", &self.apk_path, Msg::ApkPath),
                        btn(
                            p,
                            "import",
                            Kind::Primary,
                            (!self.bedrock_busy).then_some(Msg::ImportApk),
                        ),
                    ]
                    .spacing(design::SPACE_2),
                );
            }
            if let Some((d, t)) = self.bedrock_dl {
                let mb = |b: u64| b / 1_000_000;
                c = c.push(label(
                    p,
                    format!("downloading mcpelauncher {} / {} MB", mb(d), mb(t)),
                ));
                c = c.push(progress_bar(0.0..=(t.max(1) as f32), d as f32));
            }
            c = c.push(
                text(koko_core::bedrock::REQUIREMENTS)
                    .size(design::TEXT_SM)
                    .color(p.ink3),
            );
            c = c.push(
                text(koko_core::bedrock::BUNDLE_NOTICE)
                    .size(design::TEXT_SM)
                    .color(p.ink3),
            );
        }
        if inst.config.play_time_secs > 0 {
            c = c.push(label(p, played_line(inst.config.play_time_secs)));
        }
        if let Some((d, t)) = self.progress {
            c = c.push(label(p, format!("downloading {d}/{t} files")));
            c = c.push(progress_bar(0.0..=(t.max(1) as f32), d as f32));
        }
        let tail = koko_core::logs::prettify(
            &self
                .log
                .iter()
                .rev()
                .take(400)
                .rev()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
        );
        c = c.height(Fill);
        c.push(
            container(
                scrollable(
                    text(tail)
                        .size(design::TEXT_SM)
                        .color(p.ink2)
                        .font(iced::Font::MONOSPACE),
                )
                .width(Fill)
                .height(Fill),
            )
            .padding(design::SPACE_2)
            .width(Fill)
            .height(Fill)
            .style(move |_| panel(p)),
        )
        .into()
    }

    fn servers_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        let ping = if self.pinging || self.server_addr.trim().is_empty() {
            None
        } else {
            Some(Msg::ServerPing)
        };
        let mut c = column![
            label(p, "server address"),
            row![
                field(p, "play.example.com", &self.server_addr, Msg::ServerAddr),
                btn(
                    p,
                    if self.pinging { "pinging..." } else { "ping" },
                    Kind::Primary,
                    ping
                ),
            ]
            .spacing(design::SPACE_2),
        ]
        .spacing(design::SPACE_3)
        .max_width(560);
        match &self.server_status {
            None => {}
            Some(Ok(s)) => {
                c = c.push(text(s.motd.as_str()).size(design::TEXT_BASE).color(p.ink));
                c = c.push(label(
                    p,
                    format!(
                        "{} (protocol {}) · {}/{} online · {} ms{}",
                        s.version,
                        s.protocol,
                        s.online,
                        s.max,
                        s.ping_ms,
                        if s.modded { " · modded" } else { "" }
                    ),
                ));
                if !s.sample.is_empty() {
                    c = c.push(label(p, format!("playing: {}", s.sample.join(", "))));
                }
            }
            Some(Err(e)) => {
                c = c.push(text(e.as_str()).size(design::TEXT_BASE).color(p.ink));
            }
        }
        c.into()
    }

    fn logs_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        let mut files = Column::new().spacing(2);
        for (i, l) in self.logs.iter().enumerate() {
            let name = if self.log_sel == Some(i) {
                text(l.name.as_str()).size(design::TEXT_SM).color(p.ink)
            } else {
                text(l.name.as_str()).size(design::TEXT_SM).color(p.ink3)
            };
            files = files.push(
                button(
                    row![
                        name.width(Fill),
                        text(format!("{:.1} KB", l.size_bytes as f64 / 1e3))
                            .size(design::TEXT_SM)
                            .color(p.ink3),
                    ]
                    .spacing(design::SPACE_2),
                )
                .width(220)
                .padding([design::SPACE_1, design::SPACE_2])
                .style(move |_, _| button::Style::default())
                .on_press(Msg::LogSelect(i)),
            );
        }
        let body = text_editor(&self.log_content)
            .font(iced::Font::MONOSPACE)
            .size(design::TEXT_SM)
            .height(Fill)
            .on_action(Msg::LogEdit);
        let mut right = column![row![
            label(p, "logs").width(Fill),
            btn(p, "copy", Kind::Quiet, Some(Msg::LogCopy)),
            btn(p, "refresh", Kind::Quiet, Some(Msg::LogsRefresh)),
        ]
        .spacing(design::SPACE_2)
        .align_y(iced::Center),]
        .spacing(design::SPACE_2)
        .width(Fill)
        .height(Fill);
        if self.running && !self.log.is_empty() {
            let tail = koko_core::logs::prettify(
                &self
                    .log
                    .iter()
                    .rev()
                    .take(200)
                    .rev()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            right = right.push(
                row![
                    label(p, "live (game is running)").width(Fill),
                    btn(p, "copy", Kind::Quiet, Some(Msg::LogCopyLive)),
                ]
                .align_y(iced::Center),
            );
            right = right.push(
                container(
                    scrollable(
                        text(tail)
                            .size(design::TEXT_SM)
                            .color(p.ink2)
                            .font(iced::Font::MONOSPACE),
                    )
                    .height(200)
                    .width(Fill),
                )
                .padding(design::SPACE_2)
                .style(move |_| panel(p)),
            );
        }
        if self.logs.is_empty() {
            right = right.push(label(p, "no logs yet. Play the instance once."));
        } else {
            right = right.push(
                container(body)
                    .padding(design::SPACE_2)
                    .width(Fill)
                    .height(Fill)
                    .style(move |_| panel(p)),
            );
        }
        row![scrollable(files).width(240).height(Fill), right]
            .spacing(design::SPACE_3)
            .height(Fill)
            .into()
    }

    fn worlds_view(&self, p: &'static Palette, inst: &Instance) -> Element<'_, Msg> {
        if inst.is_bedrock() {
            let mut c = Column::new().spacing(design::SPACE_3);
            match koko_core::bedrock_content::mojang_dir() {
                Some(mojang) => {
                    let worlds = koko_core::bedrock_content::worlds(&mojang);
                    c = c.push(label(p, format!("worlds ({})", worlds.len())));
                    let mut list = Column::new().spacing(2);
                    for w in worlds {
                        list = list.push(
                            row![
                                text(w.name)
                                    .size(design::TEXT_BASE)
                                    .color(p.ink)
                                    .width(Fill),
                                text(w.folder).size(design::TEXT_SM).color(p.ink3),
                            ]
                            .spacing(design::SPACE_2),
                        );
                    }
                    c = c.push(list);
                    c = c.push(
                        text(format!(
                            "Bedrock worlds live in mcpelauncher's folder ({}), shared by every Bedrock instance.",
                            mojang.display()
                        ))
                        .size(design::TEXT_SM)
                        .color(p.ink3),
                    );
                }
                None => {
                    c = c.push(label(
                        p,
                        "no mcpelauncher data yet - press play once, then worlds you make show up here",
                    ));
                }
            }
            return c.into();
        }
        let mut worlds = Column::new().spacing(2);
        for w in &self.worlds {
            worlds = worlds.push(
                row![
                    text(w.folder.as_str())
                        .size(design::TEXT_BASE)
                        .color(p.ink)
                        .width(Fill),
                    text(format!("{:.1} MB", w.size_bytes as f64 / 1e6))
                        .size(design::TEXT_SM)
                        .color(p.ink3),
                    btn(
                        p,
                        "back up",
                        Kind::Quiet,
                        Some(Msg::BackupWorld(w.folder.clone()))
                    ),
                ]
                .spacing(design::SPACE_2)
                .align_y(iced::Center),
            );
        }
        let mut shots = Column::new().spacing(design::SPACE_2);
        for (h, s) in self.shot_handles.iter().zip(self.shots.iter()) {
            let name = s.path.file_name().map(|n| n.to_string_lossy().into_owned());
            shots = shots.push(
                row![
                    iced::widget::image(h.clone()).width(192),
                    text(name.unwrap_or_default())
                        .size(design::TEXT_SM)
                        .color(p.ink2),
                ]
                .spacing(design::SPACE_2)
                .align_y(iced::Center),
            );
        }
        if self.shots.len() > self.shot_handles.len() {
            shots = shots.push(label(
                p,
                format!("and {} more", self.shots.len() - self.shot_handles.len()),
            ));
        }
        let mut c = column![
            label(p, format!("worlds ({})", self.worlds.len())),
            worlds,
            label(p, format!("screenshots ({})", self.shots.len())),
            shots,
        ]
        .spacing(design::SPACE_3);
        if self.worlds.is_empty() && self.shots.is_empty() {
            c = c.push(
                text("nothing here yet, play the instance first")
                    .size(design::TEXT_SM)
                    .color(p.ink3),
            );
        }
        c.into()
    }

    fn packs_view(&self, p: &'static Palette, inst: &Instance) -> Element<'_, Msg> {
        let pack_list = |title: String, packs: Vec<koko_core::bedrock_content::Pack>| {
            let mut list = Column::new().spacing(2);
            for pk in packs {
                list = list.push(
                    row![
                        text(pk.name)
                            .size(design::TEXT_BASE)
                            .color(p.ink)
                            .width(Fill),
                        text(if pk.is_file { "file" } else { "folder" })
                            .size(design::TEXT_SM)
                            .color(p.ink3),
                    ]
                    .spacing(design::SPACE_2),
                );
            }
            column![label(p, title), list].spacing(design::SPACE_2)
        };
        if inst.is_bedrock() {
            let mut c = Column::new().spacing(design::SPACE_3);
            match koko_core::bedrock_content::mojang_dir() {
                Some(mojang) => {
                    c = c.push(pack_list(
                        format!(
                            "resource packs ({})",
                            koko_core::bedrock_content::resource_packs(&mojang).len()
                        ),
                        koko_core::bedrock_content::resource_packs(&mojang),
                    ));
                    c = c.push(pack_list(
                        format!(
                            "behavior packs ({})",
                            koko_core::bedrock_content::behavior_packs(&mojang).len()
                        ),
                        koko_core::bedrock_content::behavior_packs(&mojang),
                    ));
                    c = c.push(
                        text(format!(
                            "Packs live in mcpelauncher's folder ({}), shared by every Bedrock instance. Drop .mcpack files there to add them.",
                            mojang.display()
                        ))
                        .size(design::TEXT_SM)
                        .color(p.ink3),
                    );
                }
                None => {
                    c = c.push(label(
                        p,
                        "no mcpelauncher data yet - press play once, then packs show up here",
                    ));
                }
            }
            return c.into();
        }
        column![
            pack_list(
                format!(
                    "resource packs ({})",
                    koko_core::bedrock_content::java_packs(&inst.dir, "resourcepacks").len()
                ),
                koko_core::bedrock_content::java_packs(&inst.dir, "resourcepacks"),
            ),
            pack_list(
                format!(
                    "shader packs ({})",
                    koko_core::bedrock_content::java_packs(&inst.dir, "shaderpacks").len()
                ),
                koko_core::bedrock_content::java_packs(&inst.dir, "shaderpacks"),
            ),
            text("Drop packs into the instance folder's resourcepacks or shaderpacks directory (play tab, open folder).")
                .size(design::TEXT_SM)
                .color(p.ink3),
        ]
        .spacing(design::SPACE_3)
        .into()
    }

    /// The hit's icon, or a blank square while it downloads (or when the project has none).
    fn hit_icon<'a>(&'a self, h: &'a Hit, size: f32) -> Element<'a, Msg> {
        match self.icons.get(&h.project_id) {
            Some(handle) => image(handle.clone())
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .into(),
            None => space()
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .into(),
        }
    }

    /// The search box plus results, or the open project page instead.
    fn detail_view<'a>(&'a self, p: &'static Palette, d: &'a ModDetail) -> Element<'a, Msg> {
        let mut detail_col = column![
            row![
                button(icon(BACK, design::SIZE_ICON, p.ink2))
                    .on_press(Msg::CloseDetails)
                    .padding(design::SPACE_1)
                    .style(move |_, st| button_style(p, Kind::Quiet, st)),
                text(d.hit.title.as_str())
                    .size(design::TEXT_LG)
                    .color(p.ink),
            ]
            .spacing(design::SPACE_2)
            .align_y(iced::Center),
            row![
                self.hit_icon(&d.hit, 48.0),
                column![
                    text(format!(
                        "by {}  ·  {} downloads",
                        d.hit.author,
                        crate::readme::thousands(d.hit.downloads)
                    ))
                    .size(design::TEXT_SM)
                    .color(p.ink3),
                    text(d.hit.description.as_str())
                        .size(design::TEXT_SM)
                        .color(p.ink2),
                ]
                .width(Fill),
                btn(
                    p,
                    "install",
                    Kind::Primary,
                    (!self.busy).then(|| Msg::InstallHit(d.hit.clone()))
                ),
            ]
            .spacing(design::SPACE_2)
            .align_y(iced::Center),
        ];
        if self.browse_kind == BrowseKind::Modpacks {
            detail_col = detail_col.push({
                let mut versions_col = Column::new().spacing(2);
                match &d.versions {
                    Some(vs) => {
                        for v in vs.iter().take(40) {
                            versions_col = versions_col.push(
                                row![
                                    text(v.version_number.as_str())
                                        .size(design::TEXT_SM)
                                        .color(p.ink),
                                    text(format!(
                                        "{}  ·  {}",
                                        v.game_versions.join(", "),
                                        v.loaders.join("/")
                                    ))
                                    .size(design::TEXT_SM)
                                    .color(p.ink3)
                                    .width(Fill),
                                    btn(
                                        p,
                                        "install",
                                        Kind::Quiet,
                                        (!self.busy).then(|| {
                                            Msg::InstallPackVersion(d.hit.clone(), v.id.clone())
                                        })
                                    ),
                                ]
                                .spacing(design::SPACE_2)
                                .align_y(iced::Center),
                            );
                        }
                    }
                    None => {
                        versions_col = versions_col.push(
                            text("loading versions...")
                                .size(design::TEXT_SM)
                                .color(p.ink3),
                        );
                    }
                }
                column![
                    label(p, "versions"),
                    scrollable(versions_col).height(Length::Fixed(170.0))
                ]
                .spacing(design::SPACE_1)
            });
        }
        let body_el: Element<'a, Msg> = match &d.body_items {
            Some(items) => {
                let style = iced::widget::markdown::Style {
                    font: FAMILY,
                    inline_code_highlight: iced::widget::markdown::Highlight {
                        background: p.surface2.into(),
                        border: iced::Border::default().rounded(2.0),
                    },
                    inline_code_padding: iced::Padding::from([0, 4]),
                    inline_code_color: p.accent,
                    inline_code_font: FAMILY,
                    code_block_font: FAMILY,
                    link_color: p.accent,
                };
                let settings = iced::widget::markdown::Settings::with_text_size(
                    iced::Pixels(design::TEXT_SM),
                    style,
                );
                iced::widget::markdown::view(items.iter(), settings).map(Msg::OpenUrl)
            }
            None => text("loading...")
                .size(design::TEXT_SM)
                .color(p.ink3)
                .into(),
        };
        detail_col
            .push(scrollable(body_el).height(Fill))
            .spacing(design::SPACE_2)
            .into()
    }

    fn browse_view<'a>(&'a self, p: &'static Palette, found: Column<'a, Msg>) -> Element<'a, Msg> {
        let mut kinds = row![].spacing(design::SPACE_1);
        for k in BrowseKind::ALL {
            kinds = kinds.push(btn(
                p,
                k.label(),
                if k == self.browse_kind {
                    Kind::Selected
                } else {
                    Kind::Quiet
                },
                Some(Msg::BrowseKind(k)),
            ));
        }
        column![
            kinds,
            row![
                text_input(
                    match self.browse_kind {
                        BrowseKind::Mods => "search mods",
                        BrowseKind::Modpacks => "search modpacks",
                        BrowseKind::ResourcePacks => "search resource packs",
                        BrowseKind::Shaders => "search shaders",
                    },
                    &self.query
                )
                .on_input(Msg::SearchInput)
                .on_submit(Msg::SearchRun)
                .padding(design::SPACE_2)
                .size(design::TEXT_BASE)
                .width(Fill)
                .style(move |_, s| field_style(p, s)),
                button(icon(SEARCH, design::SIZE_ICON, p.ink))
                    .on_press(Msg::SearchRun)
                    .padding(design::SPACE_2)
                    .style(move |_, st| button_style(p, Kind::Selected, st)),
            ]
            .spacing(design::SPACE_2),
            found,
        ]
        .spacing(design::SPACE_2)
        .into()
    }

    fn mods_view(&self, p: &'static Palette, _inst: &Instance) -> Element<'_, Msg> {
        let mut installed = Column::new().spacing(2);
        for (i, m) in self.mods.iter().enumerate() {
            let name = if m.meta.name.is_empty() {
                m.file_name.as_str()
            } else {
                m.meta.name.as_str()
            };
            let mut mod_row = Row::new().spacing(design::SPACE_2).align_y(iced::Center);
            if let Some(h) = self.mod_icons.get(&m.file_name) {
                mod_row = mod_row.push(
                    image(h.clone())
                        .width(Length::Fixed(20.0))
                        .height(Length::Fixed(20.0)),
                );
            }
            mod_row = mod_row
                .push(
                    text(name)
                        .size(design::TEXT_BASE)
                        .color(if m.enabled { p.ink } else { p.ink3 })
                        .width(Fill),
                )
                .push(
                    text(m.meta.version.as_str())
                        .size(design::TEXT_SM)
                        .color(p.ink3),
                )
                .push(btn(
                    p,
                    if m.enabled { "disable" } else { "enable" },
                    Kind::Quiet,
                    Some(Msg::ModToggle(i)),
                ));
            installed = installed.push(mod_row);
        }
        let mut updates_col = Column::new().spacing(2);
        for u in &self.updates {
            updates_col = updates_col.push(
                text(format!("{}  ->  {}", u.old_name, u.new.filename))
                    .size(design::TEXT_SM)
                    .color(p.ink2),
            );
        }
        let mut found = Column::new().spacing(2);
        for h in &self.hits {
            found = found.push(
                row![
                    self.hit_icon(h, 32.0),
                    column![
                        text(h.title.as_str()).size(design::TEXT_BASE).color(p.ink),
                        text(h.description.as_str())
                            .size(design::TEXT_SM)
                            .color(p.ink3),
                    ]
                    .width(Fill),
                    btn(p, "details", Kind::Quiet, Some(Msg::ShowDetails(h.clone()))),
                    btn(
                        p,
                        "install",
                        Kind::Primary,
                        (!self.busy).then(|| Msg::InstallHit(h.clone()))
                    ),
                ]
                .spacing(design::SPACE_2)
                .align_y(iced::Center),
            );
        }
        column![
            row![
                label(
                    p,
                    if self.mods_loading {
                        "loading mods...".to_string()
                    } else {
                        format!("installed ({})", self.mods.len())
                    },
                )
                .width(Fill),
                button(icon(REFRESH, design::SIZE_ICON, p.ink2))
                    .on_press(Msg::ModsRefresh)
                    .style(move |_, st| button_style(p, Kind::Quiet, st)),
            ],
            installed,
            row![
                btn(
                    p,
                    "check for updates",
                    Kind::Quiet,
                    (!self.busy).then_some(Msg::CheckUpdates)
                ),
                btn(
                    p,
                    "update all",
                    Kind::Primary,
                    (!self.busy && !self.updates.is_empty()).then_some(Msg::ApplyUpdates)
                ),
                btn(p, "undo last update", Kind::Quiet, Some(Msg::UndoMods)),
            ]
            .spacing(design::SPACE_2),
            updates_col,
            label(p, "find on modrinth"),
            self.browse_view(p, found),
        ]
        .spacing(design::SPACE_2)
        .into()
    }

    fn load_bedrock_fields(&mut self) {
        self.bd.clear();
        let Some(c) = self
            .current()
            .filter(|i| i.is_bedrock())
            .map(|i| i.config.clone())
        else {
            return;
        };
        let flag = |b: bool| if b { "1" } else { "" }.to_string();
        let d = &mut self.bd;
        d.insert(
            "w".into(),
            c.width.map(|v| v.to_string()).unwrap_or_default(),
        );
        d.insert(
            "h".into(),
            c.height.map(|v| v.to_string()).unwrap_or_default(),
        );
        d.insert("gpu".into(), c.bedrock_gpu.clone());
        d.insert("nosound".into(), flag(c.bedrock_no_audio));
        d.insert("gles".into(), flag(c.bedrock_gles));
        d.insert("tp".into(), flag(c.bedrock_texture_patch));
        d.insert("free".into(), flag(c.bedrock_free_only));
        d.insert("sw".into(), flag(c.bedrock_software_gl));
        d.insert("x11".into(), flag(c.force_x11));
        d.insert("v8".into(), c.bedrock_v8_flags.clone());
        d.insert("mods".into(), c.bedrock_mods.join(", "));
        d.insert("extra".into(), c.bedrock_extra_args.clone());
        d.insert("mesa".into(), c.bedrock_mesa_gl.clone());
        d.insert("vsync".into(), c.bedrock_driver_vsync.clone());
        d.insert("wrapper".into(), c.wrapper.clone());
        for t in ["gamemode", "mangohud", "prime"] {
            d.insert(format!("tool:{t}"), flag(c.tools.iter().any(|x| x == t)));
        }
        let env: Vec<String> = c.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
        d.insert("env".into(), env.join(" "));
        for (k, v) in &c.bedrock_game_options {
            d.insert(format!("opt:{k}"), v.clone());
        }
    }

    fn bd_get(&self, k: &str) -> &str {
        self.bd.get(k).map(|s| s.as_str()).unwrap_or("")
    }

    fn bd_field(
        &self,
        p: &'static Palette,
        name: &str,
        ph: &'static str,
        key: &str,
    ) -> Element<'_, Msg> {
        let k = key.to_string();
        column![
            label(p, name.to_string()),
            text_input(ph, self.bd_get(key))
                .on_input(move |s| Msg::Bd(k.clone(), s))
                .padding(design::SPACE_2)
                .size(design::TEXT_BASE)
                .style(move |_, s| field_style(p, s)),
        ]
        .spacing(2)
        .into()
    }

    fn bd_flag(&self, name: &str, key: &str) -> Element<'_, Msg> {
        let k = key.to_string();
        toggler(self.bd_get(key) == "1")
            .label(name.to_string())
            .on_toggle(move |b| Msg::Bd(k.clone(), if b { "1" } else { "" }.into()))
            .text_size(design::TEXT_BASE)
            .into()
    }

    fn bedrock_options_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        let mut c = column![
            label(p, "client options (real mcpelauncher-client flags and environment)"),
            row![
                self.bd_field(p, "window width", "default", "w"),
                self.bd_field(p, "window height", "default", "h"),
            ]
            .spacing(design::SPACE_2),
            self.bd_field(p, "gpu: empty, offload or nvidia", "", "gpu"),
            self.bd_flag("disable FMOD audio (-df)", "nosound"),
            self.bd_flag("force OpenGL ES (-fes)", "gles"),
            self.bd_flag("texture patch (-tp)", "tp"),
            self.bd_flag("free-only features (-f)", "free"),
            self.bd_flag("software rendering (LIBGL_ALWAYS_SOFTWARE)", "sw"),
            self.bd_flag("force X11 under Wayland", "x11"),
            self.bd_flag("gamemode", "tool:gamemode"),
            self.bd_flag("mangohud", "tool:mangohud"),
            self.bd_flag("prime offload tool", "tool:prime"),
            self.bd_field(p, "V8 flags (-v8f)", "", "v8"),
            self.bd_field(p, "mod folders (-m), comma separated", "/path/a, /path/b", "mods"),
            self.bd_field(p, "extra client arguments", "", "extra"),
            self.bd_field(p, "Mesa GL version override", "4.6", "mesa"),
            self.bd_field(p, "driver vsync: empty, on or off", "", "vsync"),
            self.bd_field(p, "environment, KEY=VALUE separated by spaces", "A=1 B=2", "env"),
            self.bd_field(p, "wrapper command", "", "wrapper"),
            label(p, "game options (written to the game's options.txt before start)"),
            text("The client has no flag for fullscreen, UI scale or FPS cap. These keys come from the Minecraft wiki. They are a request: the game may clamp or rewrite them, and they are not verified against a running game. Blank means leave unchanged.")
                .size(design::TEXT_SM)
                .color(p.ink3),
        ]
        .spacing(design::SPACE_2);
        for k in koko_core::bedrock_options::KNOWN {
            let key = format!("opt:{}", k.key);
            c = c.push(match k.kind {
                koko_core::bedrock_options::Kind::Bool => {
                    let kk = key.clone();
                    toggler(matches!(self.bd_get(&key), "1" | "on" | "true"))
                        .label(k.label.to_string())
                        .on_toggle(move |b| Msg::Bd(kk.clone(), if b { "1" } else { "0" }.into()))
                        .text_size(design::TEXT_BASE)
                        .into()
                }
                _ => self.bd_field(p, k.label, "", &key),
            });
        }
        c = c.push(btn(p, "save", Kind::Primary, Some(Msg::SaveOptions)));
        scrollable(
            c.max_width(480)
                .padding(iced::Padding::from([0.0, design::SPACE_3])),
        )
        .into()
    }

    fn options_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        if self.current().is_some_and(|i| i.is_bedrock()) {
            return self.bedrock_options_view(p);
        }
        column![
            label(p, "java"),
            pick_list(self.java_choices(), self.java_choice.clone(), Msg::JavaPick),
            label(p, "max memory (MB)"),
            field(p, "4096", &self.max_mem, Msg::MaxMem),
            row![
                label(
                    p,
                    match self.total_ram_mb {
                        Some(r) => format!(
                            "suggested: {} MB ({} MB RAM, {} mods)",
                            koko_core::tune::suggest_mem_mb(self.total_ram_mb, self.mods.len()),
                            r,
                            self.mods.len()
                        ),
                        None => format!(
                            "suggested: {} MB ({} mods)",
                            koko_core::tune::suggest_mem_mb(None, self.mods.len()),
                            self.mods.len()
                        ),
                    }
                ),
                btn(p, "apply", Kind::Quiet, Some(Msg::ApplyMemSuggestion)),
            ]
            .spacing(design::SPACE_2)
            .align_y(iced::Center),
            label(p, "extra java arguments"),
            field(p, "-XX:+UseG1GC", &self.jvm_args, Msg::JvmArgs),
            row(launcher::PRESETS
                .iter()
                .map(|pr| { btn(p, pr.name, Kind::Quiet, Some(Msg::JvmPreset(pr.name))).into() }))
            .spacing(design::SPACE_2),
            text("presets fill the field; press save to keep them")
                .size(design::TEXT_SM)
                .color(p.ink3),
            btn(
                p,
                "install optimized mods (Fabric, Quilt, Forge, NeoForge)",
                Kind::Quiet,
                Some(Msg::Optimize),
            ),
            label(p, "instance icon (path to an image file)"),
            row![
                field(
                    p,
                    "/home/you/pictures/icon.png",
                    &self.icon_input,
                    Msg::IconInput
                )
                .width(Fill),
                btn(p, "set", Kind::Quiet, Some(Msg::SetIcon)),
                btn(
                    p,
                    "clear",
                    Kind::Quiet,
                    self.current()
                        .and_then(|i| i.icon_path())
                        .map(|_| Msg::ClearIcon)
                ),
            ]
            .spacing(design::SPACE_2)
            .align_y(iced::Center),
            text("or drop an icon.png into the instance folder")
                .size(design::TEXT_SM)
                .color(p.ink3),
            btn(p, "save", Kind::Primary, Some(Msg::SaveOptions)),
        ]
        .spacing(design::SPACE_2)
        .max_width(480)
        .into()
    }

    fn task_bar<'a>(&'a self, p: &'static Palette, t: &'a TaskCtl) -> Element<'a, Msg> {
        let mut r = row![].spacing(design::SPACE_2).align_y(iced::Center);
        if let Some(why) = &t.failed {
            r = r.push(
                text(if why == "cancelled" {
                    format!("{} cancelled", t.title)
                } else {
                    format!("{} failed: {why}", t.title)
                })
                .size(design::TEXT_BASE)
                .color(p.ink)
                .width(Fill),
            );
            r = r.push(btn(p, "retry", Kind::Primary, Some(Msg::TaskRetry)));
            r = r.push(btn(p, "dismiss", Kind::Quiet, Some(Msg::TaskDismiss)));
        } else {
            let (d, n) = self.progress.unwrap_or((0, 0));
            let state = if t.gate.is_paused() {
                "paused"
            } else {
                "running"
            };
            r = r.push(
                text(format!("{} ({state}, {d}/{n} files)", t.title))
                    .size(design::TEXT_BASE)
                    .color(p.ink)
                    .width(Fill),
            );
            r = r.push(btn(
                p,
                if t.gate.is_paused() {
                    "resume"
                } else {
                    "pause"
                },
                Kind::Quiet,
                Some(Msg::TaskPause),
            ));
            r = r.push(btn(p, "cancel", Kind::Quiet, Some(Msg::TaskCancel)));
        }
        container(r)
            .padding(design::SPACE_2)
            .width(Fill)
            .style(move |_| panel(p))
            .into()
    }

    fn setup_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        let mut c = column![
            heading(p, "welcome to koko"),
            label(p, "Three quick steps. Every one is optional."),
            label(p, "1. account"),
            text(match &self.account {
                Some(a) => format!("active: {a}"),
                None => "No account yet. An offline profile needs no sign-in. Online servers and Realms need Microsoft.".to_string(),
            })
            .size(design::TEXT_BASE)
            .color(p.ink),
            row![
                field(p, "offline profile name", &self.offline_name, Msg::OfflineName).width(Fill),
                btn(p, "add offline", Kind::Quiet, Some(Msg::AddOffline)),
                btn(p, "sign in with Microsoft", Kind::Quiet, Some(Msg::Go(Page::Account))),
            ]
            .spacing(design::SPACE_2),
            label(p, "2. java"),
            text("Koko uses Java it finds on this computer, or downloads the right one when a game needs it.")
                .size(design::TEXT_BASE)
                .color(p.ink),
            label(p, "3. import from another launcher"),
        ]
        .spacing(design::SPACE_2)
        .max_width(560);
        if self.found_launchers.is_empty() {
            c = c.push(
                text("No Prism or MultiMC instances found.")
                    .size(design::TEXT_BASE)
                    .color(p.ink),
            );
        }
        for (i, f) in self.found_launchers.iter().enumerate() {
            c = c.push(
                row![
                    text(format!("{}: {} instances", f.launcher, f.instances.len()))
                        .size(design::TEXT_BASE)
                        .color(p.ink)
                        .width(Fill),
                    btn(p, "import all", Kind::Quiet, Some(Msg::SetupImport(i))),
                ]
                .align_y(iced::Center),
            );
        }
        c = c.push(btn(p, "finish", Kind::Primary, Some(Msg::SetupFinish)));
        c.into()
    }

    fn account_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        let mut c = column![heading(p, "account")].spacing(design::SPACE_3);
        match (&self.account, &self.login) {
            (_, Some(code)) => {
                c = c.push(label(p, "open this page and enter the code:"));
                c = c.push(
                    text(code.verification_uri.as_str())
                        .size(design::TEXT_BASE)
                        .color(p.accent),
                );
                c = c.push(
                    text(code.user_code.as_str())
                        .size(design::TEXT_DISPLAY)
                        .color(p.ink),
                );
                c = c.push(label(p, "waiting for you to finish in the browser"));
            }
            (Some(name), None) => {
                c = c.push(
                    text(format!("signed in as {name}"))
                        .size(design::TEXT_MD)
                        .color(p.ink),
                );
                c = c.push(btn(p, "sign out", Kind::Quiet, Some(Msg::SignOut)));
            }
            (None, None) => {
                c = c.push(label(
                    p,
                    "Microsoft sign-in is optional. Koko never stores a password.",
                ));
                c = c.push(btn(
                    p,
                    "sign in with Microsoft",
                    Kind::Primary,
                    Some(Msg::LoginStart),
                ));
            }
        }
        let accounts = Accounts::load(&self.layout.accounts_file()).unwrap_or_default();
        if !accounts.accounts.is_empty() {
            let mut list = Column::new().spacing(2);
            for r in &accounts.accounts {
                let kind = match r.kind {
                    koko_core::accounts::AccountKind::Microsoft => "microsoft",
                    koko_core::accounts::AccountKind::Offline => "offline",
                };
                let active = r.uuid == accounts.active;
                list = list.push(
                    row![
                        text(r.name.clone())
                            .size(design::TEXT_BASE)
                            .color(p.ink)
                            .width(Fill),
                        text(if active {
                            format!("{kind}, active")
                        } else {
                            kind.to_string()
                        })
                        .size(design::TEXT_SM)
                        .color(p.ink3),
                        if active {
                            btn(p, "use", Kind::Quiet, None)
                        } else {
                            btn(p, "use", Kind::Quiet, Some(Msg::UseAccount(r.uuid.clone())))
                        },
                        if r.kind == koko_core::accounts::AccountKind::Offline {
                            btn(
                                p,
                                "rename",
                                Kind::Quiet,
                                Some(Msg::RenameOffline(r.uuid.clone())),
                            )
                        } else {
                            btn(p, "rename", Kind::Quiet, None)
                        },
                        btn(
                            p,
                            "remove",
                            Kind::Quiet,
                            Some(Msg::RemoveAccount(r.uuid.clone()))
                        ),
                    ]
                    .spacing(design::SPACE_2)
                    .align_y(iced::Center),
                );
            }
            c = c.push(label(p, "accounts"));
            c = c.push(list);
        }
        c = c.push(label(p, "offline profile"));
        c = c.push(
            row![
                field(p, "player name", &self.offline_name, Msg::OfflineName),
                btn(p, "add", Kind::Quiet, Some(Msg::AddOffline)),
            ]
            .spacing(design::SPACE_2),
        );
        c = c.push(
            text("Works with no sign-in and no network. Online-mode servers and Realms need a Microsoft account. To rename a profile, type the new name above and press its rename button.")
                .size(design::TEXT_SM)
                .color(p.ink3),
        );
        c.into()
    }

    fn settings_view(&self, p: &'static Palette) -> Element<'_, Msg> {
        let mut checks = Column::new().spacing(2);
        for c in self.doctor.iter().flatten() {
            let (mark, col) = match c.level {
                koko_core::doctor::Level::Ok => ("ok", p.ink2),
                koko_core::doctor::Level::Warn => ("warn", p.ink),
                koko_core::doctor::Level::Fail => ("fail", p.ink),
            };
            checks = checks.push(
                text(format!("{mark}  {}  {}", c.name, c.detail))
                    .size(design::TEXT_SM)
                    .color(col),
            );
            if !c.fix.is_empty() {
                checks = checks.push(
                    text(format!("      {}", c.fix))
                        .size(design::TEXT_SM)
                        .color(p.ink3),
                );
            }
        }
        column![
            heading(p, "settings"),
            label(
                p,
                "Azure client id for Microsoft sign-in (see docs/microsoft-login.md)"
            ),
            field(p, "client id", &self.client_id, Msg::SetClientId),
            label(
                p,
                "CurseForge API key (optional, enables CurseForge in the CLI)"
            ),
            field(p, "api key", &self.cf_key, Msg::SetCfKey).secure(true),
            toggler(self.settings.discord_presence)
                .label("Discord game status while playing")
                .on_toggle(Msg::ToggleDiscord)
                .text_size(design::TEXT_BASE),
            label(
                p,
                "Discord application id (free at discord.com/developers; needed for the status)"
            ),
            field(p, "application id", &self.discord_id, Msg::SetDiscordId),
            btn(p, "save", Kind::Primary, Some(Msg::SaveSettings)),
            label(p, "doctor"),
            btn(p, "run checks", Kind::Quiet, Some(Msg::RunDoctor)),
            checks,
            label(p, "when a game starts"),
            row![
                btn(p, "keep open", if self.settings.on_game_launch == "keep" { Kind::Primary } else { Kind::Quiet }, Some(Msg::OnLaunch("keep"))),
                btn(p, "minimize", if self.settings.on_game_launch == "minimize" { Kind::Primary } else { Kind::Quiet }, Some(Msg::OnLaunch("minimize"))),
                btn(p, "close launcher", if self.settings.on_game_launch == "close" { Kind::Primary } else { Kind::Quiet }, Some(Msg::OnLaunch("close"))),
            ]
            .spacing(design::SPACE_2),
            text("Closing the launcher leaves the game running, but playtime for that session is not recorded.").size(design::TEXT_SM),
            label(p, "updates"),
            toggler(self.settings.auto_update_koko)
                .label("update Koko automatically (checksum verified, never during a launch)")
                .on_toggle(Msg::ToggleAutoKoko)
                .text_size(design::TEXT_BASE),
            toggler(self.settings.notifications)
                .label("desktop notification when a game crashes")
                .on_toggle(Msg::ToggleNotify)
                .text_size(design::TEXT_BASE),
            toggler(self.settings.auto_update_mcpelauncher)
                .label("keep mcpelauncher up to date for Bedrock")
                .on_toggle(Msg::ToggleAutoMcpe)
                .text_size(design::TEXT_BASE),
            btn(
                p,
                "check for updates",
                Kind::Quiet,
                Some(Msg::CheckAppUpdate)
            ),
            match &self.app_update {
                None => label(p, ""),
                Some(Ok(r)) if r.newer =>
                    label(p, format!("new release {} available: {}", r.tag, r.url)),
                Some(Ok(_)) => label(p, format!("up to date ({})", env!("CARGO_PKG_VERSION"))),
                Some(Err(e)) => label(p, e.clone()),
            },
            label(p, format!("data folder: {}", self.layout.root().display())),
            label(
                p,
                "Koko Launcher by 7amdi (https://7amdi.is-a.dev), inspired by Prism Launcher."
            ),
        ]
        .spacing(design::SPACE_2)
        .max_width(560)
        .into()
    }
}
