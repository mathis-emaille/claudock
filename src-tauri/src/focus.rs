//! Bring the terminal hosting a session to the foreground.
//! Windows Terminal: find the tab whose title matches the session's AI title
//! (Claude sets the tab title to it), select it via UI Automation, then focus
//! the window. Fallback: any top-level window (VS Code, other terminals) whose
//! title contains the session title, name or project folder.

#[cfg(windows)]
const SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$A = [Windows.Automation.AutomationElement]
$needles = @($env:CLAUDOCK_TITLE, $env:CLAUDOCK_NAME) | Where-Object { $_ -and $_.Trim().Length -gt 2 }
function Hit($text) { foreach ($n in $needles) { if ($text -and $text.Contains($n)) { return $true } }; return $false }
$root = $A::RootElement
$wtCond = New-Object Windows.Automation.PropertyCondition($A::ClassNameProperty, 'CASCADIA_HOSTING_WINDOW_CLASS')
$tabCond = New-Object Windows.Automation.PropertyCondition($A::ControlTypeProperty, [Windows.Automation.ControlType]::TabItem)
foreach ($w in $root.FindAll([Windows.Automation.TreeScope]::Children, $wtCond)) {
  foreach ($t in $w.FindAll([Windows.Automation.TreeScope]::Descendants, $tabCond)) {
    if (Hit $t.Current.Name) {
      $p = $null
      if ($t.TryGetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern, [ref]$p)) { $p.Select() }
      'HWND ' + $w.Current.NativeWindowHandle; exit
    }
  }
}
$all = $root.FindAll([Windows.Automation.TreeScope]::Children, [Windows.Automation.Condition]::TrueCondition)
foreach ($w in $all) { if (Hit $w.Current.Name) { 'HWND ' + $w.Current.NativeWindowHandle; exit } }
if ($env:CLAUDOCK_DIR) {
  foreach ($w in $all) {
    $n = $w.Current.Name
    if ($n -and $n.Contains($env:CLAUDOCK_DIR) -and ($n -match 'Visual Studio Code|Cursor|Terminal|Windsurf')) { 'HWND ' + $w.Current.NativeWindowHandle; exit }
  }
}
'NONE'
"#;

/// Returns `Ok(true)` if a window was brought to the foreground.
#[allow(unused_variables)]
pub fn focus(title: Option<&str>, name: &str, dir: &str) -> Result<bool, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let out = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                SCRIPT,
            ])
            .env("CLAUDOCK_TITLE", title.unwrap_or(""))
            .env("CLAUDOCK_NAME", name)
            .env("CLAUDOCK_DIR", dir)
            .creation_flags(0x0800_0000)
            .output()
            .map_err(|e| e.to_string())?;
        let s = String::from_utf8_lossy(&out.stdout);
        let Some(h) = s
            .lines()
            .find_map(|l| l.trim().strip_prefix("HWND ").map(|x| x.trim().to_string()))
        else {
            return Ok(false);
        };
        let hwnd: isize = h.parse().map_err(|_| "bad hwnd".to_string())?;
        unsafe {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                keybd_event, KEYEVENTF_KEYUP, VK_MENU,
            };
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE,
            };
            let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            // SAFETY: plain Win32 calls on a window handle returned by UI Automation.
            // Tapping Alt lets a background process take the foreground.
            keybd_event(VK_MENU as u8, 0, 0, 0);
            keybd_event(VK_MENU as u8, 0, KEYEVENTF_KEYUP, 0);
            SetForegroundWindow(hwnd);
        }
        Ok(true)
    }
    #[cfg(not(windows))]
    Ok(false)
}
