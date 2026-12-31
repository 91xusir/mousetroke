//! 系统通知：管理员窗口在前台、手势无法使用时的提示（通知中心的"提醒"类通知，带"以管理员身份重启"按钮）。
//! 未打包的程序需要先在注册表登记应用身份（AUMID）才能发通知；失败时由调用方回退到托盘气泡。
use mousetroke_core::i18n::{keys, t};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use windows::core::{Interface, HSTRING};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    ToastActivatedEventArgs, ToastDismissalReason, ToastDismissedEventArgs, ToastNotification, ToastNotificationManager,
};
use windows::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};

const AUMID: &str = "io.github.eiaao.mousetroke";
/// 通知中心副本等待用户处理的检查间隔。
const KEEP_ALIVE_POLL: Duration = Duration::from_secs(5);

fn register() -> windows::core::Result<()> {
    let key = HSTRING::from(format!("Software\\Classes\\AppUserModelId\\{AUMID}"));
    let name: Vec<u16> = "Mousetroke".encode_utf16().chain([0]).collect();
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &key,
            &HSTRING::from("DisplayName"),
            REG_SZ.0,
            Some(name.as_ptr().cast()),
            (name.len() * 2) as u32,
        )
        .ok()
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// 管理员窗口在前台、手势无法使用时的通知；点按钮调用 `on_restart`（通知线程）。
/// 普通通知几秒后转入通知中心；持有对象直到用户处理，从通知中心点击仍能回调。
pub fn show_elevated(on_restart: impl Fn() + Send + Sync + 'static) -> windows::core::Result<()> {
    register()?;
    let xml = format!(
        r#"<toast><visual><binding template="ToastGeneric"><text>Mousetroke</text><text>{body}</text></binding></visual><actions><action content="{restart}" arguments="restart" activationType="foreground"/></actions></toast>"#,
        body = escape(t(keys::OVERLAY_ELEVATED_TARGET)),
        restart = escape(t(keys::TOAST_RESTART_AS_ADMIN)),
    );
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(xml))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    let handled = Arc::new(AtomicBool::new(false));
    let done = handled.clone();
    toast.Activated(&TypedEventHandler::<ToastNotification, windows::core::IInspectable>::new(move |_, args| {
        done.store(true, Ordering::Release);
        let arguments = args.as_ref().and_then(|a| a.cast::<ToastActivatedEventArgs>().ok()).and_then(|a| a.Arguments().ok());
        if arguments.is_some_and(|a| a == "restart") {
            on_restart();
        }
        Ok(())
    }))?;
    let done = handled.clone();
    toast.Dismissed(&TypedEventHandler::<ToastNotification, ToastDismissedEventArgs>::new(move |_, args| {
        if args.as_ref().and_then(|a| a.Reason().ok()) == Some(ToastDismissalReason::UserCanceled) {
            done.store(true, Ordering::Release);
        }
        Ok(())
    }))?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))?.Show(&toast)?;
    std::thread::spawn(move || {
        let _toast = toast;
        while !handled.load(Ordering::Acquire) {
            std::thread::sleep(KEEP_ALIVE_POLL);
        }
    });
    Ok(())
}
