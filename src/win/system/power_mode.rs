//! Windows' own power mode: Settings > System > Power > Power mode.
//!
//! Windows keeps one value for "Plugged in" and another for "On battery" and
//! switches between them itself, so each Razer profile writes only its own
//! side: the AC profile sets the plugged-in value, the battery profile the
//! on-battery one. Neither write disturbs the other side.
//!
//! The setters live in `powrprof.dll` from Windows 11 on and are resolved at
//! run time, so the app still starts on a build without them.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use tracing::{info, warn};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::core::GUID;

use crate::error::{AppError, AppResult};
use crate::razer::config::PowerProfile;

/// The three choices Windows offers, named as Settings names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowsPowerMode {
    BestPowerEfficiency,
    Balanced,
    BestPerformance,
}

impl WindowsPowerMode {
    /// The overlay GUIDs Settings writes for each choice. Balanced is the
    /// all-zero GUID: no overlay on top of the active plan.
    fn guid(self) -> GUID {
        match self {
            Self::BestPowerEfficiency => GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a),
            Self::Balanced => GUID::from_u128(0),
            Self::BestPerformance => GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238),
        }
    }
}

type SetPowerMode = unsafe extern "system" fn(*const GUID) -> u32;

struct Setters {
    ac: SetPowerMode,
    dc: SetPowerMode,
}

fn setters() -> Option<&'static Setters> {
    static SETTERS: OnceLock<Option<Setters>> = OnceLock::new();
    SETTERS
        .get_or_init(|| {
            let name: Vec<u16> = "powrprof.dll\0".encode_utf16().collect();
            // SAFETY: a NUL-terminated wide string, loaded from System32 only.
            let module = unsafe {
                LoadLibraryExW(name.as_ptr(), 0, LOAD_LIBRARY_SEARCH_SYSTEM32)
            };
            if module == 0 {
                warn!("powrprof.dll could not be loaded; Windows power mode is unavailable");
                return None;
            }
            // SAFETY: both exports take a `const GUID*` and return a DWORD
            // error code, matching `SetPowerMode`.
            let resolve = |symbol: &[u8]| unsafe {
                GetProcAddress(module, symbol.as_ptr())
                    .map(|f| std::mem::transmute::<_, SetPowerMode>(f))
            };
            let ac = resolve(b"PowerSetUserConfiguredACPowerMode\0");
            let dc = resolve(b"PowerSetUserConfiguredDCPowerMode\0");
            match (ac, dc) {
                (Some(ac), Some(dc)) => Some(Setters { ac, dc }),
                _ => {
                    warn!("This Windows build has no power mode setters; Windows power mode is unavailable");
                    None
                }
            }
        })
        .as_ref()
}

/// Writes `mode` as Windows' power mode for the side `profile` covers.
pub fn set(profile: PowerProfile, mode: WindowsPowerMode) -> AppResult<()> {
    let setters = setters().ok_or(AppError::Unsupported("Windows power mode"))?;
    let setter = match profile {
        PowerProfile::Ac => setters.ac,
        PowerProfile::Battery => setters.dc,
    };
    let guid = mode.guid();
    // SAFETY: `guid` outlives the call; the setter only reads it.
    let status = unsafe { setter(&guid) };
    if status != 0 {
        return Err(AppError::Internal(format!(
            "Windows rejected power mode {mode:?} for {profile:?} (error {status})"
        )));
    }
    info!(?profile, ?mode, "Set Windows power mode");
    Ok(())
}

/// Applies the power mode a profile asks for, if it asks for one.
///
/// `None` is the user's "No change": Windows keeps whatever it had. A failure
/// is logged rather than returned, because it must never stop the Razer
/// performance mode it rides along with from being applied.
pub fn apply(profile: PowerProfile, mode: Option<WindowsPowerMode>) {
    if let Some(mode) = mode
        && let Err(error) = set(profile, mode)
    {
        warn!(?profile, ?mode, %error, "Failed to set Windows power mode");
    }
}
