//! 自動起動の登録・解除。
//! MSIX (Microsoft Store) 版は WinRT の StartupTask、MSI/EXE 版は tauri-plugin-autostart を使う。

use serde::Serialize;
use tauri::AppHandle;

/// フロントエンドへ返す自動起動の状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum AutostartState {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "disabledByUser")]
    DisabledByUser,
    #[serde(rename = "disabledByPolicy")]
    DisabledByPolicy,
}

/// 登録中かどうか(プラグイン側の bool)を状態に変換する。
fn state_from_bool(enabled: bool) -> AutostartState {
    if enabled {
        AutostartState::Enabled
    } else {
        AutostartState::Disabled
    }
}

#[cfg(windows)]
const STARTUP_TASK_ID: &str = "TomaFilerStartup";

#[cfg(windows)]
mod msix {
    use super::{AutostartState, STARTUP_TASK_ID};
    use windows::ApplicationModel::{StartupTask, StartupTaskState};
    use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
    use windows::core::HSTRING;

    /// パッケージ (MSIX) 版として起動しているか。
    pub fn is_packaged() -> bool {
        let mut len: u32 = 0;
        // SAFETY: バッファ長の問い合わせのみ。バッファは渡さない。
        let rc = unsafe { GetCurrentPackageFullName(&mut len, None) };
        // パッケージ版ならバッファ不足 (122) が返る。非パッケージ版は
        // APPMODEL_ERROR_NO_PACKAGE (15700)。それ以外の想定外の値も非パッケージ扱いにする
        rc == ERROR_INSUFFICIENT_BUFFER
    }

    pub fn map_state(s: StartupTaskState) -> AutostartState {
        match s {
            StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy => {
                AutostartState::Enabled
            }
            StartupTaskState::DisabledByUser => AutostartState::DisabledByUser,
            StartupTaskState::DisabledByPolicy => AutostartState::DisabledByPolicy,
            _ => AutostartState::Disabled,
        }
    }

    fn task() -> windows::core::Result<StartupTask> {
        StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK_ID))?.get()
    }

    pub fn get_state() -> windows::core::Result<AutostartState> {
        Ok(map_state(task()?.State()?))
    }

    pub fn enable() -> windows::core::Result<AutostartState> {
        let t = task()?;
        let state = t.RequestEnableAsync()?.get()?;
        Ok(map_state(state))
    }

    pub fn disable() -> windows::core::Result<AutostartState> {
        let t = task()?;
        t.Disable()?;
        Ok(map_state(t.State()?))
    }

    /// StartupTask 経由で起動されたか。失敗時は false (通常起動扱い)。
    pub fn launched_by_startup_task() -> bool {
        use windows::ApplicationModel::Activation::ActivationKind;
        use windows::ApplicationModel::AppInstance;
        let result = (|| -> windows::core::Result<bool> {
            let args = AppInstance::GetActivatedEventArgs()?;
            Ok(args.Kind()? == ActivationKind::StartupTask)
        })();
        match result {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[autostart] GetActivatedEventArgs failed: {e}");
                false
            }
        }
    }
}

/// StartupTask から起動されたか(MSIX 版のみ true になり得る)。
pub fn launched_by_startup_task() -> bool {
    #[cfg(windows)]
    {
        msix::is_packaged() && msix::launched_by_startup_task()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[derive(Clone, Copy)]
enum Op {
    Get,
    Enable,
    Disable,
}

fn run(app: &AppHandle, op: Op) -> Result<AutostartState, String> {
    #[cfg(windows)]
    if msix::is_packaged() {
        let r = match op {
            Op::Get => msix::get_state(),
            Op::Enable => msix::enable(),
            Op::Disable => msix::disable(),
        };
        return r.map_err(|e| {
            eprintln!("[autostart] StartupTask error: {e}");
            e.to_string()
        });
    }

    use tauri_plugin_autostart::ManagerExt;
    let mgr = app.autolaunch();
    let result = match op {
        Op::Get => mgr.is_enabled(),
        Op::Enable => mgr.enable().and_then(|_| mgr.is_enabled()),
        Op::Disable => mgr.disable().and_then(|_| mgr.is_enabled()),
    };
    result.map(state_from_bool).map_err(|e| {
        eprintln!("[autostart] plugin error: {e}");
        e.to_string()
    })
}

async fn run_blocking(app: AppHandle, op: Op) -> Result<AutostartState, String> {
    tauri::async_runtime::spawn_blocking(move || run(&app, op))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn autostart_get_state(app: AppHandle) -> Result<AutostartState, String> {
    run_blocking(app, Op::Get).await
}

#[tauri::command]
pub async fn autostart_enable(app: AppHandle) -> Result<AutostartState, String> {
    run_blocking(app, Op::Enable).await
}

#[tauri::command]
pub async fn autostart_disable(app: AppHandle) -> Result<AutostartState, String> {
    run_blocking(app, Op::Disable).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_maps_to_state() {
        assert_eq!(state_from_bool(true), AutostartState::Enabled);
        assert_eq!(state_from_bool(false), AutostartState::Disabled);
    }

    #[test]
    fn serializes_to_camel_case_strings() {
        let s = |v| serde_json::to_string(&v).unwrap();
        assert_eq!(s(AutostartState::Enabled), "\"enabled\"");
        assert_eq!(s(AutostartState::Disabled), "\"disabled\"");
        assert_eq!(s(AutostartState::DisabledByUser), "\"disabledByUser\"");
        assert_eq!(s(AutostartState::DisabledByPolicy), "\"disabledByPolicy\"");
    }

    #[cfg(windows)]
    #[test]
    fn startup_task_state_mapping() {
        use windows::ApplicationModel::StartupTaskState as S;
        assert_eq!(msix::map_state(S::Enabled), AutostartState::Enabled);
        assert_eq!(msix::map_state(S::EnabledByPolicy), AutostartState::Enabled);
        assert_eq!(msix::map_state(S::Disabled), AutostartState::Disabled);
        assert_eq!(msix::map_state(S::DisabledByUser), AutostartState::DisabledByUser);
        assert_eq!(msix::map_state(S::DisabledByPolicy), AutostartState::DisabledByPolicy);
    }
}
