//! Device-specific actions. The serial and transport are revalidated before USB I/O.
use super::{Action, Event, Hub, Message};
use crate::app::{apk, feedback::Kind};
use android_hub_infrastructure::mirror::{Phone, emulator_screenshot};
use iced::Task;
use std::{io::Write, path::PathBuf};

#[derive(Debug, Clone)]
pub(in crate::app) enum Tool {
    Clipboard(u64),
    Screenshot(Phone),
    Emulator(String, u32),
    Install(Phone),
    Picked(u64, Phone, PathBuf),
    Confirmed(u64, Phone, apk::File),
    Installed(bool),
    Saved(bool),
    EmptyClipboard,
}
fn msg(tool: Tool) -> Message {
    Message::UsbTool(tool)
}

impl Hub {
    pub(in crate::app) fn usb_tool(&mut self, tool: Tool) -> Task<Message> {
        use Tool::*;
        let lang = self.language;
        let s = &mut self.mirror;
        match tool {
            Installed(ok) => {
                s.installing = false;
                if ok {
                    self.notify(Kind::Success, "Đã cài APK qua USB", None);
                } else {
                    self.notify(
                        Kind::Error,
                        "Không cài được APK. Kiểm tra kết nối và ứng dụng đã cài.",
                        None,
                    );
                }
            }
            Saved(ok) => {
                if ok {
                    self.notify(Kind::Success, "Đã lưu ảnh màn hình", None);
                } else {
                    self.notify(Kind::Error, "Không lưu được ảnh màn hình", None);
                }
            }
            _ if self.quit_requested => {}
            EmptyClipboard => self.notify(Kind::Error, "Clipboard trống hoặc quá dài", None),
            Clipboard(epoch) if s.input_epoch == epoch && s.size.is_some() => {
                return iced::clipboard::read().map(move |value: Option<String>| {
                    match value.filter(|text| (1..=131_058).contains(&text.len())) {
                        Some(text) => Message::Mirror(Event::Send(epoch, Action::Clipboard(text))),
                        None => msg(EmptyClipboard),
                    }
                });
            }
            Screenshot(p) if s.active.as_ref() == Some(&p) && s.size.is_some() => {
                return save_png(async move { p.screenshot().await.ok() });
            }
            Emulator(id, pid) => {
                if let Some(state) = &self.state
                    && state.runtime.get(&id).and_then(|r| r.pid) == Some(pid)
                    && let Some(p) = state.profiles.iter().find(|p| p.id == id)
                {
                    let port = p.port;
                    return save_png(async move { emulator_screenshot(port).await.ok() });
                }
            }
            Install(p) if !s.installing && s.active.as_ref() == Some(&p) => {
                let epoch = s.epoch;
                let file = rfd::AsyncFileDialog::new()
                    .set_title(lang.tr("Chọn một file APK"))
                    .add_filter("Android APK", &["apk"])
                    .pick_file();
                return Task::perform(
                    async move { file.await.map(|f| f.path().to_path_buf()) },
                    move |v| v.map(|path| msg(Picked(epoch, p.clone(), path))),
                )
                .and_then(Task::done);
            }
            Picked(epoch, p, path) if s.epoch == epoch && s.active.as_ref() == Some(&p) => {
                let Ok(file) = apk::inspect(path) else {
                    self.notify(Kind::Error, "APK không hợp lệ", None);
                    return Task::none();
                };
                let question = rfd::AsyncMessageDialog::new()
                    .set_title(lang.tr("Cài APK"))
                    .set_description(format!(
                        "{} · USB #{}\n{}\n{} bytes\n{}",
                        p.name(),
                        p.id,
                        file.path.display(),
                        file.bytes,
                        lang.tr("Không thay thế ứng dụng đã cài.")
                    ))
                    .set_buttons(rfd::MessageButtons::OkCancel)
                    .show();
                return Task::perform(question, move |answer| {
                    (answer == rfd::MessageDialogResult::Ok)
                        .then(|| msg(Confirmed(epoch, p.clone(), file.clone())))
                })
                .and_then(Task::done);
            }
            Confirmed(epoch, p, file)
                if !s.installing && s.epoch == epoch && s.active.as_ref() == Some(&p) =>
            {
                s.installing = true;
                self.notify(Kind::Info, "Đang cài APK…", None);
                return Task::perform(
                    async move {
                        apk::inspect(file.path.clone())
                            .is_ok_and(|v| v.path == file.path && v.bytes == file.bytes)
                            && p.install_apk(&file.path).await.is_ok()
                    },
                    |ok| msg(Installed(ok)),
                );
            }
            _ => {}
        }
        Task::none()
    }
}

fn save_png(
    capture: impl std::future::Future<Output = Option<Vec<u8>>> + Send + 'static,
) -> Task<Message> {
    let dest = rfd::AsyncFileDialog::new()
        .set_file_name("Android.png")
        .add_filter("PNG", &["png"])
        .save_file();
    Task::perform(
        async move {
            let bytes = capture.await;
            let path = dest.await?.path().to_path_buf();
            let saved = tokio::task::spawn_blocking(move || -> Option<()> {
                let bytes = bytes?;
                let mut temp = tempfile::NamedTempFile::new_in(path.parent()?).ok()?;
                temp.write_all(&bytes).ok()?;
                temp.persist(path).ok()?;
                Some(())
            })
            .await
            .ok()
            .flatten()
            .is_some();
            Some(msg(Tool::Saved(saved)))
        },
        |v| v,
    )
    .and_then(Task::done)
}
