use log::info;
use tauri::{
	Manager,
	menu::{Menu, MenuItem},
	tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

pub fn init_tray(app: &tauri::App) -> anyhow::Result<()> {
	let show_i = MenuItem::with_id(app, "show_main", "显示主窗口", true, None::<&str>)?;
	let quit_i = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
	let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

	TrayIconBuilder::new()
		.tooltip(app.package_info().name.as_str())
		.icon(
			app.default_window_icon()
				.cloned()
				.ok_or_else(|| anyhow::anyhow!("缺少默认应用图标"))?,
		)
		.menu(&menu)
		.show_menu_on_left_click(cfg!(target_os = "macos"))
		.on_menu_event(|app, event| match event.id.as_ref() {
			"quit" => {
				info!("退出菜单项目被点击");
				app.exit(0);
			}
			"show_main" => {
				info!("显示主窗口菜单项目被点击");
				if let Some(window) = app.get_webview_window("main") {
					let _ = window.unminimize();
					let _ = window.show();
					let _ = window.set_focus();
				}
			}
			_ => {
				info!("菜单项目 {:?} 未处理", event.id);
			}
		})
		.on_tray_icon_event(|tray, event| match event {
			TrayIconEvent::Click {
				button: MouseButton::Left,
				button_state: MouseButtonState::Up,
				..
			} => {
				#[cfg(target_os = "macos")]
				{
					// macOS 左键点击直接显示菜单，通过“显示主窗口”打开窗口。
					let _ = tray;
				}
				#[cfg(not(target_os = "macos"))]
				{
					info!("托盘图标被点击");
					let app = tray.app_handle();
					if let Some(window) = app.get_webview_window("main") {
						let _ = window.unminimize();
						let _ = window.show();
						let _ = window.set_focus();
					}
				}
			}
			_ => {
				info!("未处理的托盘图标事件 {event:?}");
			}
		})
		.build(app)?;
	Ok(())
}
