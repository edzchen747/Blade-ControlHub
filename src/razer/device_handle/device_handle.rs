pub enum DeviceCmd {
    InitializeDevice(bool),
    SleepDevice(mpsc::Sender<bool>),
    ReinitializeDevice(mpsc::Sender<AppResult<u16>>),
    AdjustKeyboardLight(bool),
    GetPID(mpsc::Sender<u16>),
    GetModelName(mpsc::Sender<String>),
    #[allow(dead_code)]
    GetPerfMode(mpsc::Sender<AppResult<PerfMode>>),
    GetPrimaryMultimediaKeys(mpsc::Sender<bool>),
    TogglePrimaryMultimediaKeys(mpsc::Sender<bool>),
    SetPrimaryMultimediaKeys(bool, mpsc::Sender<AppResult<()>>),
    SetAdvancedExperimentalFeatures(bool, mpsc::Sender<AppResult<()>>),
    SetStartWithAdmin(bool, mpsc::Sender<AppResult<()>>),
    SetStartWithWindows(bool),
    SetMuteIndicator(AudioType, bool),
    CycleBatteryLimit,
    SetBatteryLimit(BatteryLimit, mpsc::Sender<AppResult<()>>),
    SetThemeColor(ThemeColor, mpsc::Sender<AppResult<()>>),
    CycleRGBMode,
    SetRGBMode(PowerProfile, RGBEffect, mpsc::Sender<AppResult<()>>),
    CyclePerfMode,
    SetPerfMode(PowerProfile, PerfMode, mpsc::Sender<AppResult<()>>),
    SetCustomModeConfig(u8, u8, mpsc::Sender<AppResult<()>>),
    SetFanSpeed(PowerProfile, u8, mpsc::Sender<AppResult<()>>),
    SetWindowsPowerMode(
        PowerProfile,
        PerfMode,
        Option<WindowsPowerMode>,
        mpsc::Sender<AppResult<()>>,
    ),
    ToggleUnderGlow,
    SetUnderGlow(PowerProfile, bool, mpsc::Sender<AppResult<()>>),
    AdjustScreenBrightness(i8),
    CycleRefreshRate,
    SetRefreshRate(PowerProfile, u32, mpsc::Sender<AppResult<()>>),
    DisplayLayoutChanged,
    SetKeyboardBrightness(PowerProfile, u8, mpsc::Sender<AppResult<()>>),
    SetKeyboardColor(u8, u8, u8, u8),
    SetKeyRows(Vec<(u8, Vec<ThemeColor>)>, bool),
    #[allow(dead_code)]
    SetLidLogo(LidLogoMode),
    PlayCommandLabCommands(Vec<CapturedCommand>),
    SaveCommandLabCommands(String, Vec<CapturedCommand>),
    RemoveCommandLabCommand(String),
    ReplaySavedCapture(String),
    SetCustomToggles(Vec<CustomToggle>),
    SetCustomToggle(PowerProfile, String, bool),
    ToggleCustomControl(String),
    SetHiddenDashboardControls(HiddenDashboardControls),
    SetKeyBindings(KeyBindings),
    PersistConfig,
    GetConfig(mpsc::Sender<AppConfig>),
    GetSettingsState(mpsc::Sender<SettingsState>),
    Shutdown(mpsc::Sender<bool>),
}

#[derive(Debug, Clone)]
pub struct DeviceHandle {
    sender: Sender<DeviceCmd>,
    urgent_sender: Sender<DeviceCmd>,
}

impl DeviceHandle {

    pub fn get_pid(&self) -> AppResult<u16> {
        self.query(DeviceCmd::GetPID)
    }

    pub fn get_model_name(&self) -> AppResult<String> {
        self.query(DeviceCmd::GetModelName)
    }

    #[allow(dead_code)]
    pub fn get_perf_mode(&self) -> AppResult<PerfMode> {
        self.query_result(DeviceCmd::GetPerfMode)
    }

    #[allow(dead_code)]
    pub fn get_primary_multimedia_keys(&self) -> AppResult<bool> {
        self.query(DeviceCmd::GetPrimaryMultimediaKeys)
    }

    pub fn toggle_primary_multimedia_keys(&self) -> AppResult<bool> {
        self.query(DeviceCmd::TogglePrimaryMultimediaKeys)
    }

    pub fn set_primary_multimedia_keys(&self, enabled: bool) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetPrimaryMultimediaKeys(enabled, tx))
    }

    pub fn set_advanced_experimental_features(&self, enabled: bool) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetAdvancedExperimentalFeatures(enabled, tx))
    }

    pub fn set_start_with_admin(&self, enabled: bool) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetStartWithAdmin(enabled, tx))
    }

    pub fn set_start_with_windows(&self, enabled: bool) {
        self.send(DeviceCmd::SetStartWithWindows(enabled));
    }

    pub fn get_config(&self) -> AppResult<AppConfig> {
        self.query(DeviceCmd::GetConfig)
    }

    pub fn get_settings_state(&self) -> AppResult<SettingsState> {
        self.query(DeviceCmd::GetSettingsState)
    }

    pub fn shutdown(&self) -> AppResult<bool> {
        self.query(DeviceCmd::Shutdown)
    }

    pub fn sleep(&self) -> AppResult<bool> {
        self.query_urgent(DeviceCmd::SleepDevice)
    }

    pub fn reinitialize(&self) -> AppResult<u16> {
        self.query_urgent_result(DeviceCmd::ReinitializeDevice)
    }


    pub fn initialize(&self, notify_startup: bool) {
        self.send(DeviceCmd::InitializeDevice(notify_startup));
    }

    pub fn keyboard_light_up(&self) {
        self.send(DeviceCmd::AdjustKeyboardLight(true));
    }

    pub fn keyboard_light_down(&self) {
        self.send(DeviceCmd::AdjustKeyboardLight(false));
    }

    pub fn set_keyboard_color(&self, r: u8, g: u8, b: u8, brightness: u8) {
        self.send(DeviceCmd::SetKeyboardColor(r, g, b, brightness));
    }

    /// Fire-and-forget per-key paint of some rows, used by Audio Bloom.
    ///
    /// Each entry is a row index and one colour per addressable column, left to
    /// right. Only the rows that changed need to be sent.
    pub fn set_key_rows(&self, rows: Vec<(u8, Vec<ThemeColor>)>, reassert_brightness: bool) {
        self.send(DeviceCmd::SetKeyRows(rows, reassert_brightness));
    }

    pub fn set_keyboard_brightness(&self, profile: PowerProfile, brightness: u8) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetKeyboardBrightness(profile, brightness, tx))
    }

    #[allow(dead_code)]
    pub fn set_lid_logo(&self, mode: LidLogoMode) {
        self.send(DeviceCmd::SetLidLogo(mode));
    }

    pub fn set_speakers_mute_indicator(&self, muted: bool) {
        self.send(DeviceCmd::SetMuteIndicator(AudioType::Speakers, muted));
    }

    pub fn set_mic_mute_indicator(&self, muted: bool) {
        self.send(DeviceCmd::SetMuteIndicator(AudioType::Mic, muted));
    }

    pub fn cycle_rgb_mode(&self) {
        self.send(DeviceCmd::CycleRGBMode);
    }

    pub fn set_rgb_mode(&self, profile: PowerProfile, effect: RGBEffect) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetRGBMode(profile, effect, tx))
    }

    pub fn cycle_perf_mode(&self) {
        self.send(DeviceCmd::CyclePerfMode);
    }

    pub fn set_perf_mode(&self, profile: PowerProfile, mode: PerfMode) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetPerfMode(profile, mode, tx))
    }

    pub fn set_custom_mode_config(&self, cpu_level: u8, gpu_level: u8) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetCustomModeConfig(cpu_level, gpu_level, tx))
    }

    pub fn set_fan_speed(&self, profile: PowerProfile, speed: u8) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetFanSpeed(profile, speed, tx))
    }

    pub fn set_windows_power_mode(
        &self,
        profile: PowerProfile,
        perf_mode: PerfMode,
        mode: Option<WindowsPowerMode>,
    ) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetWindowsPowerMode(profile, perf_mode, mode, tx))
    }

    pub fn toggle_vc(&self) {
        self.send(DeviceCmd::ToggleUnderGlow);
    }

    pub fn set_under_glow(&self, profile: PowerProfile, enabled: bool) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetUnderGlow(profile, enabled, tx))
    }

    pub fn adjust_screen_brightness(&self, change: i8) {
        self.send(DeviceCmd::AdjustScreenBrightness(change));
    }

    pub fn cycle_refresh_rate(&self) {
        self.send(DeviceCmd::CycleRefreshRate);
    }

    pub fn set_refresh_rate(&self, profile: PowerProfile, refresh_rate: u32) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetRefreshRate(profile, refresh_rate, tx))
    }

    pub fn display_layout_changed(&self) {
        self.send(DeviceCmd::DisplayLayoutChanged);
    }

    pub fn cycle_battery_limit(&self) {
        self.send(DeviceCmd::CycleBatteryLimit);
    }

    pub fn set_battery_limit(&self, limit: BatteryLimit) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetBatteryLimit(limit, tx))
    }

    pub fn set_theme_color(&self, color: ThemeColor) -> AppResult<()> {
        self.query_result(|tx| DeviceCmd::SetThemeColor(color, tx))
    }

    pub fn persist_config(&self) {
        self.send(DeviceCmd::PersistConfig);
    }

    pub fn play_command_lab_commands(&self, commands: Vec<CapturedCommand>) {
        self.send(DeviceCmd::PlayCommandLabCommands(commands));
    }

    pub fn save_command_lab_commands(&self, name: String, commands: Vec<CapturedCommand>) {
        self.send(DeviceCmd::SaveCommandLabCommands(name, commands));
    }

    /// Replays a capture the user saved on the Command Lab page. The lookup
    /// happens on the device thread, which is the only owner of the config.
    pub fn replay_saved_capture(&self, name: String) {
        self.send(DeviceCmd::ReplaySavedCapture(name));
    }

    pub fn set_key_bindings(&self, bindings: KeyBindings) {
        self.send(DeviceCmd::SetKeyBindings(bindings));
    }

    pub fn remove_command_lab_command(&self, name: String) {
        self.send(DeviceCmd::RemoveCommandLabCommand(name));
    }

    /// Replaces the user's custom toggles, without replaying anything: editing
    /// a toggle's definition is not the same as flipping it.
    pub fn set_custom_toggles(&self, toggles: Vec<CustomToggle>) {
        self.send(DeviceCmd::SetCustomToggles(toggles));
    }

    /// Puts one custom toggle on a named side for one profile, replaying the
    /// capture for it when that profile is the one running.
    pub fn set_custom_toggle(&self, profile: PowerProfile, name: String, enabled: bool) {
        self.send(DeviceCmd::SetCustomToggle(profile, name, enabled));
    }

    /// Replaces what the Dashboard's Custom Controls section leaves out.
    pub fn set_hidden_dashboard_controls(&self, hidden: HiddenDashboardControls) {
        self.send(DeviceCmd::SetHiddenDashboardControls(hidden));
    }

    /// Flips one custom control to whichever side it is not on. A key binding
    /// names the control and the device thread, which owns the config, decides
    /// the side — the caller has no copy of the remembered state.
    pub fn toggle_custom_control(&self, name: String) {
        self.send(DeviceCmd::ToggleCustomControl(name));
    }


    fn send(&self, cmd: DeviceCmd) {
        if let Err(error) = self.sender.send(cmd) {
            warn!(?error, "Device worker is unavailable; dropping command");
        }
    }

    fn query<T, F>(&self, make_query: F) -> AppResult<T>
    where
        F: FnOnce(mpsc::Sender<T>) -> DeviceCmd,
    {
        let (resp_tx, resp_rx) = mpsc::channel::<T>();
        let cmd = make_query(resp_tx);

        if let Err(error) = self.sender.send(cmd) {
            warn!(
                ?error,
                "Device worker is unavailable; query cannot be delivered"
            );
            return Err(device_worker_unavailable());
        }

        match resp_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(value) => Ok(value),
            Err(RecvTimeoutError::Timeout) => Err(AppError::HardwareTimeout),
            Err(RecvTimeoutError::Disconnected) => Err(device_worker_unavailable()),
        }
    }

    fn query_urgent<T, F>(&self, make_query: F) -> AppResult<T>
    where
        F: FnOnce(mpsc::Sender<T>) -> DeviceCmd,
    {
        let (resp_tx, resp_rx) = mpsc::channel::<T>();
        let cmd = make_query(resp_tx);

        if let Err(error) = self.urgent_sender.send(cmd) {
            warn!(
                ?error,
                "Device worker is unavailable; urgent query cannot be delivered"
            );
            return Err(device_worker_unavailable());
        }

        match resp_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(value) => Ok(value),
            Err(RecvTimeoutError::Timeout) => Err(AppError::HardwareTimeout),
            Err(RecvTimeoutError::Disconnected) => Err(device_worker_unavailable()),
        }
    }

    fn query_urgent_result<T, F>(&self, make_query: F) -> AppResult<T>
    where
        F: FnOnce(mpsc::Sender<AppResult<T>>) -> DeviceCmd,
    {
        let (resp_tx, resp_rx) = mpsc::channel::<AppResult<T>>();
        let cmd = make_query(resp_tx);

        if let Err(error) = self.urgent_sender.send(cmd) {
            warn!(
                ?error,
                "Device worker is unavailable; urgent query cannot be delivered"
            );
            return Err(device_worker_unavailable());
        }

        match resp_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => Err(AppError::HardwareTimeout),
            Err(RecvTimeoutError::Disconnected) => Err(device_worker_unavailable()),
        }
    }

    fn query_result<T, F>(&self, make_query: F) -> AppResult<T>
    where
        F: FnOnce(mpsc::Sender<AppResult<T>>) -> DeviceCmd,
    {
        let (resp_tx, resp_rx) = mpsc::channel::<AppResult<T>>();
        let cmd = make_query(resp_tx);

        if let Err(error) = self.sender.send(cmd) {
            warn!(
                ?error,
                "Device worker is unavailable; query cannot be delivered"
            );
            return Err(device_worker_unavailable());
        }

        match resp_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => Err(AppError::HardwareTimeout),
            Err(RecvTimeoutError::Disconnected) => Err(device_worker_unavailable()),
        }
    }
}

