#![windows_subsystem = "windows"]

use std::thread;
use std::time::{Duration, Instant};

use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    TrayIcon, TrayIconBuilder,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, SystemParametersInfoW, TranslateMessage,
    MSG, PM_REMOVE, SPI_GETMOUSE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WM_QUIT,
};

const POLL_INTERVAL: Duration = Duration::from_secs(3);
const SLEEP_TICK: Duration = Duration::from_millis(50);

fn check_epp() -> bool {
    let mut params = [0i32; 3];
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETMOUSE,
            0,
            Some(params.as_mut_ptr() as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    params[2] != 0
}

fn make_icon(epp_on: bool) -> tray_icon::Icon {
    const SIZE: u32 = 32;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];

    let cx = (SIZE as f32 - 1.0) / 2.0;
    let cy = (SIZE as f32 - 1.0) / 2.0;
    let outer = SIZE as f32 / 2.0 - 0.5;
    let inner = outer - 5.0;

    let (ro, go, bo): (u8, u8, u8) = if epp_on { (230, 60, 60) } else { (60, 210, 90) };

    let (ri, gi, bi): (u8, u8, u8) = if epp_on { (160, 30, 30) } else { (30, 150, 55) };

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();

            let alpha = ((outer + 0.8 - dist).clamp(0.0, 1.0) * 255.0) as u8;
            if alpha == 0 {
                continue;
            }

            let (r, g, b) = if dist <= inner { (ri, gi, bi) } else { (ro, go, bo) };
            let i = ((y * SIZE + x) * 4) as usize;
            rgba[i] = r;
            rgba[i + 1] = g;
            rgba[i + 2] = b;
            rgba[i + 3] = alpha;
        }
    }

    tray_icon::Icon::from_rgba(rgba, SIZE, SIZE).expect("Failed to create icon")
}

fn status_text(epp: bool) -> &'static str {
    if epp {
        "⚠  EPP: ON  — mouse acceleration active"
    } else {
        "✓  EPP: OFF — raw input"
    }
}

fn tooltip_text(epp: bool) -> &'static str {
    if epp { "EPP: ON ⚠" } else { "EPP: OFF ✓" }
}

fn apply_state(tray: &TrayIcon, status_item: &MenuItem, epp: bool) {
    status_item.set_text(status_text(epp));
    let _ = tray.set_icon(Some(make_icon(epp)));
    let _ = tray.set_tooltip(Some(tooltip_text(epp)));
}

fn main() {

    let status_item = MenuItem::new("Initialising…", false, None);
    let refresh_item = MenuItem::new("↻  Refresh now", true, None);
    let quit_item = MenuItem::new("✕  Quit", true, None);

    let refresh_id = refresh_item.id().clone();
    let quit_id = quit_item.id().clone();

    let menu = Menu::new();
    let _ = menu.append_items(&[
        &status_item,
        &PredefinedMenuItem::separator(),
        &refresh_item,
        &PredefinedMenuItem::separator(),
        &quit_item,
    ]);

    let epp = check_epp();

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(make_icon(epp))
        .with_tooltip(tooltip_text(epp))
        .build()
        .expect("Failed to create tray icon");

    apply_state(&tray, &status_item, epp);

    let mut last_epp = epp;
    let mut next_poll = Instant::now() + POLL_INTERVAL;


    loop {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    return;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }


        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == quit_id {
                return;
            } else if event.id == refresh_id {

                next_poll = Instant::now();
            }
        }

        if Instant::now() >= next_poll {
            let current = check_epp();
            if current != last_epp {
                last_epp = current;
                apply_state(&tray, &status_item, current);
            }
            next_poll = Instant::now() + POLL_INTERVAL;
        }

        thread::sleep(SLEEP_TICK);
    }
}