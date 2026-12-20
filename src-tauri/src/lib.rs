use log::{error, info};
use sea_orm::DatabaseConnection;
use tauri::Manager;

use crate::db::{connect_database, database_url};

pub mod command;
pub mod core;
pub mod db;
pub mod entity;
pub mod environment_vars;
pub mod error;
pub mod model;
pub mod service;

pub struct AppState {
	pub db_conn: DatabaseConnection,
}

fn setup_error(message: String) -> Box<dyn std::error::Error> {
	Box::new(std::io::Error::other(message))
}

#[cfg(desktop)]
pub fn run() {
	app_init::setup_plugins(tauri::Builder::default())
		.on_window_event(|window, event| {
			if let tauri::WindowEvent::CloseRequested { api, .. } = event {
				info!("窗口关闭...");
				if let Err(e) = window.hide() {
					error!("隐藏窗口失败: {e:?}");
				}
				api.prevent_close();
			}
		})
		.setup(|app| {
			info!("应用初始化...");
			if let Err(e) = app_init::setup_autostart(app) {
				error!("设置自启动失败: {:?}", e);
			}
			if let Err(e) = app_init::setup_window_state(app) {
				error!("设置窗口状态失败: {:?}", e);
			}
			if let Err(e) = app_init::setup_single_instance(app) {
				error!("设置单实例失败: {:?}", e);
			}
			if let Err(e) = core::tray::init_tray(app) {
				error!("初始化托盘失败: {:?}", e);
			}
			let settings = model::Settings::load_from_store(app.handle())
				.map_err(|e| setup_error(format!("加载设置失败: {e}")))?;
			let db_url = database_url(&settings.get_data_dir());
			info!("数据库地址: {db_url}");
			let db_conn = tauri::async_runtime::block_on(connect_database(&db_url))
				.map_err(|e| setup_error(format!("初始化数据库失败: {e}")))?;
			app.manage(AppState { db_conn });
			if let Some(main) = app.get_webview_window("main")
				&& let Ok(theme) = main.theme()
			{
				info!("主题: {}", theme);
			}
			info!("应用初始化完成");
			Ok(())
		})
		.invoke_handler(app_init::generate_handlers())
		.build(tauri::generate_context!())
		.expect("应用启动失败")
		.run(|app_handle, event| {
			#[cfg(target_os = "macos")]
			if let tauri::RunEvent::Reopen {
				has_visible_windows: false,
				..
			} = event
			{
				if let Some(window) = app_handle.get_webview_window("main") {
					let _ = window.unminimize();
					let _ = window.show();
					let _ = window.set_focus();
				}
			}
			#[cfg(not(target_os = "macos"))]
			let _ = (app_handle, event);
		});
}

mod app_init {
	use super::*;
	use tauri_plugin_notification::NotificationExt;

	pub fn setup_plugins(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
		let mut builder = builder
			.plugin(tauri_plugin_notification::init())
			.plugin(tauri_plugin_opener::init())
			.plugin(tauri_plugin_store::Builder::default().build())
			.plugin(tauri_plugin_clipboard_manager::init())
			.plugin(tauri_plugin_dialog::init())
			.plugin(tauri_plugin_process::init())
			.plugin(tauri_plugin_updater::Builder::new().build());
		// 日志插件与 devtools 插件冲突，二选一
		#[cfg(not(debug_assertions))]
		{
			use tauri_plugin_log::Target;
			builder = builder.plugin(
				tauri_plugin_log::Builder::default()
					.targets([
						Target::new(tauri_plugin_log::TargetKind::Stdout),
						Target::new(tauri_plugin_log::TargetKind::LogDir { file_name: None }),
						Target::new(tauri_plugin_log::TargetKind::Webview),
					])
					.level_for("tauri", log::LevelFilter::Error)
					.level_for("hyper", log::LevelFilter::Off)
					.level_for("tracing", log::LevelFilter::Info)
					.level_for("sea_orm", log::LevelFilter::Info)
					.level_for("sqlx", log::LevelFilter::Off)
					.level_for("tao", log::LevelFilter::Off)
					.build(),
			);
		}
		#[cfg(debug_assertions)]
		{
			// 日志插件仅在发布构建启用，这里引用类型避免依赖被判定为未使用。
			let _ = std::any::type_name::<tauri_plugin_log::TargetKind>();
			builder = builder.plugin(tauri_plugin_devtools::init());
		}
		builder
	}

	/// 初始化单实例插件
	pub fn setup_single_instance(app: &tauri::App) -> anyhow::Result<()> {
		#[cfg(desktop)]
		app.handle()
			.plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
				info!(
					"检测到第二个实例: {}, args={args:?}, cwd={cwd}",
					app.package_info().name
				);
				if let Some(window) = app.get_webview_window("main") {
					let _ = window.unminimize();
					let _ = window.show();
					let _ = window.set_focus();
				}
				if let Err(e) = app
					.notification()
					.builder()
					.title("DevEnvLite 已经在运行")
					.body(single_instance_body())
					.show()
				{
					error!("发送单实例通知失败: {e:?}");
				}
			}))?;
		Ok(())
	}

	fn single_instance_body() -> &'static str {
		#[cfg(target_os = "macos")]
		{
			"你可以在菜单栏图标中找到它。"
		}
		#[cfg(not(target_os = "macos"))]
		{
			"你可以在托盘图标中找到它。"
		}
	}

	/// 初始化自启动插件
	pub fn setup_autostart(app: &tauri::App) -> anyhow::Result<()> {
		#[cfg(target_os = "macos")]
		let auto_start_plugin_builder = tauri_plugin_autostart::Builder::new()
			.macos_launcher(tauri_plugin_autostart::MacosLauncher::LaunchAgent);
		#[cfg(not(target_os = "macos"))]
		let auto_start_plugin_builder = tauri_plugin_autostart::Builder::new();
		app.handle().plugin(auto_start_plugin_builder.build())?;
		Ok(())
	}

	/// 初始化窗口状态管理插件
	pub fn setup_window_state(app: &tauri::App) -> anyhow::Result<()> {
		info!("初始化窗口状态管理...");
		let window_state_plugin = tauri_plugin_window_state::Builder::new()
			.with_filename("window_state.json")
			.with_state_flags(tauri_plugin_window_state::StateFlags::default())
			.build();
		app.handle().plugin(window_state_plugin)?;
		Ok(())
	}

	/// 生成命令处理函数
	pub fn generate_handlers()
	-> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
		tauri::generate_handler![
			// platform
			command::platform::get_platform_capabilities,
			// os_environment_variable
			command::os_environment_variable::get_os_environment_variables,
			command::os_environment_variable::get_os_environment_variable_keys,
			command::os_environment_variable::collate_os_environment_variables,
			command::os_environment_variable::backup_os_environment_variables,
			command::os_environment_variable::recover_os_environment_variables,
			// settings
			command::settings::get_settings,
			command::settings::save_settings,
			// env_config
			command::env_config::list_env_configs,
			command::env_config::get_env_config,
			command::env_config::get_env_config_with_groups,
			command::env_config::create_env_config,
			command::env_config::create_env_config_transaction,
			command::env_config::update_env_config,
			command::env_config::delete_env_config,
			command::env_config::delete_env_config_transaction,
			command::env_config::check_config_name_exists,
			command::env_config::check_variable_key_exists_in_config,
			command::env_config::import_env_config_from_file,
			command::env_config::import_env_config_from_url,
			command::env_config::export_env_config,
			command::env_config::apply_env_config,
			// variable_groups
			command::variable_group::list_variable_groups,
			command::variable_group::list_variable_groups_with_variables,
			command::variable_group::get_variable_group,
			command::variable_group::get_variable_group_with_variables,
			command::variable_group::create_variable_group,
			command::variable_group::update_variable_group,
			command::variable_group::delete_variable_group,
			// environment_variables
			command::environment_variable::list_environment_variables,
			command::environment_variable::get_environment_variable,
			command::environment_variable::create_environment_variable,
			command::environment_variable::update_environment_variable,
			command::environment_variable::delete_environment_variable,
		]
	}
}
