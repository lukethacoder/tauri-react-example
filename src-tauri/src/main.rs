#![cfg_attr(
  all(not(debug_assertions), target_os = "windows"),
  windows_subsystem = "windows"
)]

mod cmd;

use serde::{Deserialize, Serialize};
use tauri::{
  menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder},
  Emitter, Listener, Manager, RunEvent, WindowEvent,
};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Clone, Serialize)]
struct Reply {
  data: String,
}

#[derive(Serialize, Deserialize)]
struct HttpPost {
  foo: String,
  bar: String,
}

#[derive(Serialize)]
struct HttpReply {
  msg: String,
  request: HttpPost,
}

#[tauri::command]
async fn menu_toggle(window: tauri::WebviewWindow) -> tauri::Result<()> {
  if window.is_menu_visible()? {
    window.hide_menu()?;
  } else {
    window.show_menu()?;
  }
  Ok(())
}

fn main() {
  #[allow(unused_mut)]
  let mut app = tauri::Builder::default()
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_global_shortcut::Builder::new().build())
    .setup(|app| {
      app.set_menu(get_menu(app.handle())?)?;
      app.on_menu_event(|_app, event| {
        println!("{:?}", event.id());
      });
      let window = app.get_webview_window("main").ok_or("main window not found")?;
      let reply_window = window.clone();
      window.listen("js-event", move |event| {
        println!("got js-event with message '{:?}'", event.payload());
        let reply = Reply {
          data: "something else".to_string(),
        };
        if let Err(error) = reply_window.emit("rust-event", Some(&reply)) {
          eprintln!("failed to emit rust-event: {error}");
        }
      });
      app
        .global_shortcut()
        .on_shortcut("CommandOrControl+1", |app, _, event| {
          if event.state() == ShortcutState::Pressed {
            if let Some(window) = app.get_webview_window("main") {
              window.set_title("New title!").unwrap();
            }
          }
        })?;
      Ok(())
    })
    .register_uri_scheme_protocol("customprotocol", move |_app_handle, request| {
      if request.method() == "POST" {
        let request: HttpPost = serde_json::from_slice(request.body()).unwrap();
        return tauri::http::Response::builder()
          .header("Content-Type", "application/json")
          .header("Access-Control-Allow-Origin", "*")
          .status(200)
          .body(
            serde_json::to_vec(&HttpReply {
              request,
              msg: "Hello from rust!".to_string(),
            })
            .unwrap(),
          )
          .unwrap();
      }

      tauri::http::Response::builder()
        .header("Content-Type", "text/html")
        .status(404)
        .body(Vec::new())
        .unwrap()
    })
    .invoke_handler(tauri::generate_handler![
      cmd::hello_world_test,
      cmd::ls_test,
      menu_toggle,
    ])
    .build(tauri::generate_context!())
    .expect("error while building tauri application");

  #[cfg(target_os = "macos")]
  app.set_activation_policy(tauri::ActivationPolicy::Regular);

  app.run(|app_handle, e| {
    // Triggered when a window is trying to close
    if let RunEvent::WindowEvent {
      label,
      event: WindowEvent::CloseRequested { api, .. },
      ..
    } = e {
      let app_handle = app_handle.clone();
      let Some(window) = app_handle.get_webview_window(&label) else {
        return;
      };
      // use the exposed close api, and prevent the event loop to close
      api.prevent_close();
      // ask the user if he wants to quit
      app_handle
        .dialog()
        .message("Are you sure that you want to close this window?")
        .title("Tauri API")
        .parent(&window)
        .buttons(MessageDialogButtons::YesNo)
        .show(move |answer| {
          if answer {
            // Destroy directly to avoid triggering another close confirmation.
            if let Err(error) = window.destroy() {
              eprintln!("failed to destroy window: {error}");
            }
          }
        });
    }
  })
}

pub fn get_menu(app: &tauri::AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
  let disable_item = MenuItemBuilder::with_id("disable-menu", "Disable menu")
    .accelerator("CmdOrControl+D")
    .build(app)?;
  let test_item = MenuItemBuilder::with_id("test", "Test")
    .accelerator("CmdOrControl+T")
    .build(app)?;
  let my_sub_menu = SubmenuBuilder::new(app, "Sub menu")
    .item(&disable_item)
    .build()?;
  let my_app_menu = SubmenuBuilder::new(app, "My app")
    .copy()
    .item(&my_sub_menu)
    .build()?;
  let test_menu = SubmenuBuilder::new(app, "Other menu")
    .text("selected/disabled", "Selected and disabled")
    .separator()
    .item(&test_item)
    .build()?;
  MenuBuilder::new(app)
    .items(&[&my_app_menu, &test_menu])
    .build()
}
