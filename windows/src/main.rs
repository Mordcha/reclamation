//! Windows shell. One window, the system WebView2 control, and the Rust core.
//!
//! Cross-build from Linux with cargo-xwin. The PC needs the free Evergreen
//! WebView2 runtime, which current Windows 11 already includes.

fn main() {
    #[cfg(windows)]
    if let Err(err) = shell::run() {
        eprintln!("reclamation: {err}");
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
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use reclamation_core::{Core, OpenOptions, SystemClock, MAX_SKEW_MS};
    use webview2_com::{
        CoTaskMemPWSTR, CreateCoreWebView2ControllerCompletedHandler,
        CreateCoreWebView2EnvironmentCompletedHandler, Microsoft::Web::WebView2::Win32::*,
        NavigationStartingEventHandler, WebMessageReceivedEventHandler,
    };
    use windows::{
        core::*,
        Win32::{
            Foundation::*,
            Graphics::Gdi,
            System::{Com::*, LibraryLoader},
            UI::{HiDpi, WindowsAndMessaging::*},
        },
    };

    struct Host {
        controller: ICoreWebView2Controller,
        webview: ICoreWebView2,
        core: Core,
    }

    pub fn run() -> Result<()> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let _ = HiDpi::SetProcessDpiAwareness(HiDpi::PROCESS_PER_MONITOR_DPI_AWARE);
        }

        let exe_dir = std::env::current_exe()?
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let data = prepare_data(&exe_dir)?;
        let core = Core::open_with(OpenOptions {
            dir: data.clone(),
            device_id: "windows-laptop".into(),
            clock: Arc::new(SystemClock),
            map_path: Some(data.join("map.mbtiles")),
            max_skew_ms: MAX_SKEW_MS,
        })
        .map_err(|err| Error::from(std::io::Error::other(err.to_string())))?;

        let hwnd = create_window()?;
        let (controller, webview) = create_webview(hwnd, &data)?;
        let host = Box::into_raw(Box::new(Host {
            controller,
            webview,
            core,
        }));
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, host as isize);
            wire_messages(host)?;
            resize(hwnd);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = Gdi::UpdateWindow(hwnd);
        }
        message_loop();
        Ok(())
    }

    fn prepare_data(exe_dir: &Path) -> std::io::Result<PathBuf> {
        let data = exe_dir.join("data");
        std::fs::create_dir_all(data.join("photos"))?;
        for name in ["index.html", "app.css", "app.js"] {
            let src = exe_dir.join("ui").join(name);
            if src.is_file() {
                std::fs::copy(&src, data.join(name))?;
            }
        }
        let map_src = exe_dir.join("map.mbtiles");
        let map_dst = data.join("map.mbtiles");
        if map_src.is_file() && !map_dst.is_file() {
            std::fs::copy(&map_src, &map_dst)?;
        }
        Ok(data)
    }

    fn create_window() -> Result<HWND> {
        unsafe {
            let class = w!("ReclamationSpike");
            let window_class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassW(&window_class);
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class,
                w!("Reclamation"),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                420,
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
        let host_name = CoTaskMemPWSTR::from("spike.local");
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
                            if !(text.starts_with("https://spike.local")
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
            let url = CoTaskMemPWSTR::from("https://spike.local/index.html");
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
                        let reply = (*host).core.handle_json(&text);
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

    fn resize(hwnd: HWND) {
        unsafe {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Host;
            if ptr.is_null() {
                return;
            }
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let _ = (*ptr).controller.SetBounds(rect);
            let _ = (*ptr).controller.SetIsVisible(true);
        }
    }

    extern "system" fn window_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_SIZE => {
                resize(hwnd);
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
}
