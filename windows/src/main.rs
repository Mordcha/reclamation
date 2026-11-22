//! Windows shell. One window, the system WebView2 control, and the Rust core.
//!
//! Release builds are a GUI program: no console window. Notes go to
//! `data/shell.log` next to the exe. Cross-build from Linux with cargo-xwin.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    if let Err(err) = shell::run() {
        shell::report_fatal(&err.to_string());
        std::process::exit(1);
    }
    #[cfg(not(windows))]
    {
        eprintln!(
            "reclamation is the Windows WebView2 shell. From Linux: cargo xwin build -p reclamation-windows --release --target x86_64-pc-windows-msvc"
        );
        std::process::exit(2);
    }
}

#[cfg(windows)]
mod shell {
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use reclamation_core::{Core, OpenOptions as CoreOpen, SystemClock, MAX_SKEW_MS};
    use serde_json::{json, Value};
    use webview2_com::{
        CoTaskMemPWSTR, CreateCoreWebView2ControllerCompletedHandler,
        CreateCoreWebView2EnvironmentCompletedHandler, Microsoft::Web::WebView2::Win32::*,
        NavigationStartingEventHandler, WebMessageReceivedEventHandler,
    };
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::{
        core::*,
        Win32::{
            Foundation::*,
            Graphics::Gdi,
            System::{Com::*, LibraryLoader},
            UI::{
                HiDpi::{
                    GetDpiForSystem, GetDpiForWindow, SetProcessDpiAwarenessContext,
                    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
                },
                Input::KeyboardAndMouse::SetFocus,
                WindowsAndMessaging::*,
            },
        },
    };

    struct Host {
        hwnd: HWND,
        controller: ICoreWebView2Controller,
        webview: ICoreWebView2,
        core: Core,
        pending_photo: Option<Vec<u8>>,
    }

    fn log_path() -> &'static Mutex<Option<PathBuf>> {
        static PATH: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();
        PATH.get_or_init(|| Mutex::new(None))
    }

    pub fn log_line(msg: &str) {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let line = format!("{millis} {msg}\n");
        let path = log_path().lock().ok().and_then(|guard| guard.clone());
        if let Some(path) = path {
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
                let _ = file.write_all(line.as_bytes());
            }
        }
    }

    pub fn report_fatal(msg: &str) {
        log_line(&format!("fatal: {msg}"));
        let wide: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let _ = MessageBoxW(
                None,
                PCWSTR(wide.as_ptr()),
                w!("Reclamation"),
                MB_OK | MB_ICONERROR,
            );
        }
    }

    pub fn run() -> Result<()> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            // Manifest asks for PerMonitorV2. This call covers a launch that
            // skipped the manifest. Failure means awareness is already set.
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }

        let exe_dir = std::env::current_exe()?
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let data = prepare_data(&exe_dir)?;
        if let Ok(mut guard) = log_path().lock() {
            *guard = Some(data.join("shell.log"));
        }
        log_line("start");

        let core = Core::open_with(CoreOpen {
            dir: data.clone(),
            device_id: "windows-laptop".into(),
            clock: std::sync::Arc::new(SystemClock),
            map_path: Some(data.join("map.mbtiles")),
            max_skew_ms: MAX_SKEW_MS,
        })
        .map_err(|err| Error::from(std::io::Error::other(err.to_string())))?;

        let hwnd = create_window()?;
        place_initial_window(hwnd);
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = Gdi::UpdateWindow(hwnd);
            let _ = SetForegroundWindow(hwnd);
            let _ = SetFocus(Some(hwnd));
        }
        log_window(hwnd, "shown");

        // Lets a Linux check screenshot the frame without the WebView2 runtime.
        if std::env::var("RECLAMATION_FRAME_ONLY").ok().as_deref() == Some("1") {
            log_window(hwnd, "frame-only");
            pump_for(Duration::from_secs(4));
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            return Ok(());
        }

        let (controller, webview) = create_webview(hwnd, &data)?;
        let host = Box::into_raw(Box::new(Host {
            hwnd,
            controller,
            webview,
            core,
            pending_photo: None,
        }));
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, host as isize);
            wire_messages(host)?;
            resize(hwnd);
        }
        log_line("webview ready");
        message_loop();
        Ok(())
    }

    fn prepare_data(exe_dir: &Path) -> std::io::Result<PathBuf> {
        let data = exe_dir.join("data");
        std::fs::create_dir_all(data.join("photos"))?;
        copy_tree(&exe_dir.join("ui"), &data)?;
        let map_src = exe_dir.join("map.mbtiles");
        let map_dst = data.join("map.mbtiles");
        if map_src.is_file() && !map_dst.is_file() {
            std::fs::copy(&map_src, &map_dst)?;
        }
        Ok(data)
    }

    fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
        if !src.is_dir() {
            return Ok(());
        }
        std::fs::create_dir_all(dst)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            let to = dst.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                copy_tree(&entry.path(), &to)?;
            } else {
                std::fs::copy(entry.path(), to)?;
            }
        }
        Ok(())
    }

    fn handle_ui_message(host: &mut Host, text: &str) -> String {
        let parsed = serde_json::from_str::<Value>(text).ok();
        let method = parsed
            .as_ref()
            .and_then(|v| v.get("method"))
            .and_then(|m| m.as_str())
            .unwrap_or("");
        match method {
            "pick_photo" => pick_photo(host, parsed.as_ref().unwrap()),
            "clear_photo" => clear_photo(host, parsed.as_ref().unwrap()),
            "save_pending_photo" => save_pending_photo(host, parsed.as_ref().unwrap()),
            "open_directions" => open_directions(host.hwnd, parsed.as_ref().unwrap()),
            _ => host.core.handle_json(text),
        }
    }

    fn reply_ok(id: &Value, result: Value) -> String {
        json!({"id": id, "ok": true, "result": result}).to_string()
    }

    fn reply_err(id: &Value, message: &str) -> String {
        json!({"id": id, "ok": false, "error": message}).to_string()
    }

    fn pick_photo(host: &mut Host, parsed: &Value) -> String {
        let id = parsed.get("id").cloned().unwrap_or(Value::Null);
        match choose_jpeg(host.hwnd) {
            Ok(Some((name, bytes))) => {
                let meta = reclamation_core::jpeg_meta(&bytes);
                let located = meta.lat.is_some() && meta.lon.is_some();
                let preview = host.core.photos_dir().join("_pending.jpg");
                if let Err(err) = std::fs::write(&preview, &bytes) {
                    return reply_err(&id, &err.to_string());
                }
                host.pending_photo = Some(bytes);
                reply_ok(
                    &id,
                    json!({"picked": true, "name": name, "located": located, "src": "photos/_pending.jpg"}),
                )
            }
            Ok(None) => reply_ok(&id, json!({"picked": false})),
            Err(err) => reply_err(&id, &err.to_string()),
        }
    }

    fn clear_photo(host: &mut Host, parsed: &Value) -> String {
        let id = parsed.get("id").cloned().unwrap_or(Value::Null);
        host.pending_photo = None;
        let _ = std::fs::remove_file(host.core.photos_dir().join("_pending.jpg"));
        reply_ok(&id, json!({"cleared": true}))
    }

    fn save_pending_photo(host: &mut Host, parsed: &Value) -> String {
        let id = parsed.get("id").cloned().unwrap_or(Value::Null);
        let Some(bytes) = host.pending_photo.take() else {
            return reply_err(&id, "Choose a photo first.");
        };
        let eid = parsed
            .pointer("/params/project_eid")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let tz = parsed
            .pointer("/params/tz_offset_min")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32;
        match host.core.save_photo_tz(eid, &bytes, None, None, tz) {
            Ok(saved) => {
                let _ = std::fs::remove_file(host.core.photos_dir().join("_pending.jpg"));
                reply_ok(
                    &id,
                    json!({"eid": saved.eid, "sha256": saved.sha256, "bytes": saved.bytes}),
                )
            }
            Err(err) => {
                host.pending_photo = Some(bytes);
                reply_err(&id, &err.to_string())
            }
        }
    }

    fn url_query(text: &str) -> String {
        let mut out = String::new();
        for b in text.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(b as char)
                }
                _ => out.push_str(&format!("%{b:02X}")),
            }
        }
        out
    }

    fn open_directions(hwnd: HWND, parsed: &Value) -> String {
        let id = parsed.get("id").cloned().unwrap_or(Value::Null);
        let lat = parsed.pointer("/params/lat").and_then(|v| v.as_f64());
        let lon = parsed.pointer("/params/lon").and_then(|v| v.as_f64());
        let address = parsed
            .pointer("/params/address")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let url = if let (Some(lat), Some(lon)) = (lat, lon) {
            if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
                return reply_err(&id, "That location is not on the map.");
            }
            format!("https://www.openstreetmap.org/directions?to={lat},{lon}")
        } else if !address.is_empty() {
            format!(
                "https://www.openstreetmap.org/search?query={}",
                url_query(address)
            )
        } else {
            return reply_err(&id, "Set a location first.");
        };
        let wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            ShellExecuteW(
                Some(hwnd),
                windows::core::w!("open"),
                windows::core::PCWSTR(wide.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            );
        }
        reply_ok(&id, json!({"opened": true}))
    }

    fn choose_jpeg(hwnd: HWND) -> std::io::Result<Option<(String, Vec<u8>)>> {
        let mut file = vec![0u16; 32768];
        let filter: Vec<u16> = "JPEG photos\0*.jpg;*.jpeg\0\0".encode_utf16().collect();
        let title: Vec<u16> = "Choose a photo\0".encode_utf16().collect();
        let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = hwnd;
        ofn.lpstrFilter = windows::core::PCWSTR(filter.as_ptr());
        ofn.lpstrFile = windows::core::PWSTR(file.as_mut_ptr());
        ofn.nMaxFile = file.len() as u32;
        ofn.lpstrTitle = windows::core::PCWSTR(title.as_ptr());
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST;
        let chosen = unsafe { GetOpenFileNameW(&mut ofn) };
        if chosen != windows::Win32::Foundation::TRUE {
            return Ok(None);
        }
        let end = file.iter().position(|c| *c == 0).unwrap_or(file.len());
        let path = String::from_utf16_lossy(&file[..end]);
        let name = std::path::Path::new(&path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Photo")
            .to_string();
        let bytes = std::fs::read(path)?;
        if bytes.len() > 40_000_000 {
            return Err(std::io::Error::other("That photo is too large."));
        }
        if bytes.len() < 3 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
            return Err(std::io::Error::other("Choose a JPEG photo."));
        }
        Ok(Some((name, bytes)))
    }

    fn create_window() -> Result<HWND> {
        unsafe {
            let class = w!("ReclamationWindow");
            let window_class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                lpszClassName: class,
                style: CS_HREDRAW | CS_VREDRAW,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                ..Default::default()
            };
            RegisterClassW(&window_class);
            // Real size is applied by place_initial_window. Create hidden so
            // the first paint is already the centered size.
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class,
                w!("Reclamation"),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                1280,
                800,
                None,
                None,
                LibraryLoader::GetModuleHandleW(None)
                    .ok()
                    .map(|handle| HINSTANCE(handle.0)),
                None,
            )
        }
    }

    /// 1280×800 at 96 DPI, scaled to this monitor, clamped to the work area,
    /// and centered. Sizes are physical pixels because the process is
    /// per-monitor DPI aware.
    fn place_initial_window(hwnd: HWND) {
        unsafe {
            let mut work = RECT::default();
            let have_work = SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some(&mut work as *mut RECT as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
            .is_ok();
            let dpi = GetDpiForSystem().max(96) as i32;
            let mut width = 1280 * dpi / 96;
            let mut height = 800 * dpi / 96;
            let (x, y) = if have_work && work.right > work.left && work.bottom > work.top {
                let work_w = work.right - work.left;
                let work_h = work.bottom - work.top;
                width = width.min(work_w);
                height = height.min(work_h);
                (
                    work.left + (work_w - width) / 2,
                    work.top + (work_h - height) / 2,
                )
            } else {
                (80, 80)
            };
            let _ = SetWindowPos(
                hwnd,
                None,
                x,
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            log_line(&format!("place dpi={dpi} at {x},{y} {width}x{height}"));
        }
    }

    fn create_webview(hwnd: HWND, data: &Path) -> Result<(ICoreWebView2Controller, ICoreWebView2)> {
        let environment = {
            let (tx, rx) = std::sync::mpsc::channel();
            CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
                Box::new(|handler| unsafe {
                    CreateCoreWebView2Environment(&handler)
                        .map_err(webview2_com::Error::WindowsError)
                }),
                Box::new(move |error_code, environment| {
                    error_code?;
                    let _ = tx.send(environment);
                    Ok(())
                }),
            )
            .map_err(|err| Error::from(std::io::Error::other(err.to_string())))?;
            rx.recv()
                .map_err(|err| Error::from(std::io::Error::other(err.to_string())))?
                .ok_or_else(|| Error::from(std::io::Error::other("webview environment missing")))?
        };

        let controller = {
            let (tx, rx) = std::sync::mpsc::channel();
            CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
                Box::new(move |handler| unsafe {
                    environment
                        .CreateCoreWebView2Controller(hwnd, &handler)
                        .map_err(webview2_com::Error::WindowsError)
                }),
                Box::new(move |error_code, controller| {
                    error_code?;
                    let _ = tx.send(controller);
                    Ok(())
                }),
            )
            .map_err(|err| Error::from(std::io::Error::other(err.to_string())))?;
            rx.recv()
                .map_err(|err| Error::from(std::io::Error::other(err.to_string())))?
                .ok_or_else(|| {
                    Error::from(std::io::Error::other(
                        "WebView2 runtime is missing. Install Microsoft's free Evergreen runtime.",
                    ))
                })?
        };

        let webview: ICoreWebView2 = unsafe { controller.CoreWebView2() }?;
        let folder = CoTaskMemPWSTR::from(data.to_string_lossy().as_ref());
        let host_name = CoTaskMemPWSTR::from("reclamation.local");
        unsafe {
            let webview3: ICoreWebView2_3 = Interface::cast(&webview)?;
            webview3.SetVirtualHostNameToFolderMapping(
                *host_name.as_ref().as_pcwstr(),
                *folder.as_ref().as_pcwstr(),
                COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW,
            )?;
            let mut token = 0;
            webview.add_NavigationStarting(
                &NavigationStartingEventHandler::create(Box::new(|_, args| {
                    if let Some(args) = args {
                        let mut uri = PWSTR::null();
                        if args.Uri(std::ptr::addr_of_mut!(uri)).is_ok() {
                            let text = CoTaskMemPWSTR::from(uri).to_string();
                            if !(text.starts_with("https://reclamation.local")
                                || text.starts_with("about:"))
                            {
                                let _ = args.SetCancel(true);
                            }
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            fit_controller(hwnd, &controller);
            let url = CoTaskMemPWSTR::from("https://reclamation.local/index.html");
            webview.Navigate(*url.as_ref().as_pcwstr())?;
        }
        Ok((controller, webview))
    }

    unsafe fn wire_messages(host: *mut Host) -> Result<()> {
        let webview = (*host).webview.clone();
        let mut token = 0;
        webview.add_WebMessageReceived(
            &WebMessageReceivedEventHandler::create(Box::new(move |_view, args| {
                if let Some(args) = args {
                    let mut message = PWSTR::null();
                    if args
                        .TryGetWebMessageAsString(std::ptr::addr_of_mut!(message))
                        .is_ok()
                    {
                        let text = CoTaskMemPWSTR::from(message).to_string();
                        let reply = handle_ui_message(&mut *host, &text);
                        let wide = CoTaskMemPWSTR::from(reply.as_str());
                        let _ = (*host)
                            .webview
                            .PostWebMessageAsString(*wide.as_ref().as_pcwstr());
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        Ok(())
    }

    fn fit_controller(hwnd: HWND, controller: &ICoreWebView2Controller) {
        unsafe {
            let mut rect = RECT::default();
            if GetClientRect(hwnd, &mut rect).is_ok() {
                let _ = controller.SetBounds(rect);
            }
            let _ = controller.SetIsVisible(true);
            let _ = controller.NotifyParentWindowPositionChanged();
        }
    }

    fn resize(hwnd: HWND) {
        unsafe {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Host;
            if ptr.is_null() {
                return;
            }
            fit_controller(hwnd, &(*ptr).controller);
        }
    }

    fn log_window(hwnd: HWND, label: &str) {
        unsafe {
            let mut outer = RECT::default();
            let mut inner = RECT::default();
            let _ = GetWindowRect(hwnd, &mut outer);
            let _ = GetClientRect(hwnd, &mut inner);
            let dpi = GetDpiForWindow(hwnd);
            log_line(&format!(
                "{label} dpi={dpi} outer={}x{} at {},{} client={}x{}",
                outer.right - outer.left,
                outer.bottom - outer.top,
                outer.left,
                outer.top,
                inner.right - inner.left,
                inner.bottom - inner.top
            ));
        }
    }

    extern "system" fn window_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_SIZE | WM_MOVE => {
                resize(hwnd);
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
            WM_DPICHANGED => {
                unsafe {
                    let suggested = lparam.0 as *const RECT;
                    if !suggested.is_null() {
                        let rect = *suggested;
                        let _ = SetWindowPos(
                            hwnd,
                            None,
                            rect.left,
                            rect.top,
                            rect.right - rect.left,
                            rect.bottom - rect.top,
                            SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                    }
                }
                resize(hwnd);
                log_window(hwnd, "dpi-changed");
                LRESULT(0)
            }
            WM_GETMINMAXINFO => {
                unsafe {
                    let info = lparam.0 as *mut MINMAXINFO;
                    if !info.is_null() {
                        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
                        (*info).ptMinTrackSize.x = 640 * dpi / 96;
                        (*info).ptMinTrackSize.y = 480 * dpi / 96;
                    }
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                unsafe {
                    let ptr = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut Host;
                    if !ptr.is_null() {
                        let host = Box::from_raw(ptr);
                        let _ = host.controller.Close();
                    }
                    PostQuitMessage(0);
                }
                LRESULT(0)
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    fn message_loop() {
        unsafe {
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    fn pump_for(limit: Duration) {
        let start = std::time::Instant::now();
        unsafe {
            let mut msg = MSG::default();
            while start.elapsed() < limit {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_QUIT {
                        return;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(Duration::from_millis(16));
            }
        }
    }
}
