use super::*;

impl MusicApp {
    pub(super) fn render_shell_overlays(
        &self,
        root: gpui::Div,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let rgb = appearance::paint(cx);
        root.when(self.batch_progress.is_some(), |root| {
            let progress = self.batch_progress.expect("progress checked");
            root.child(
                div()
                    .mx_4()
                    .mb_3()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(0xffffff))
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .items_center()
                    .child(format!(
                        "批量处理：{}/{}，{} 首成功，{} 首已喜欢，{} 首结果未确认",
                        progress.processed,
                        progress.total,
                        progress.succeeded,
                        progress.skipped,
                        progress.unconfirmed
                    ))
                    .child(
                        div()
                            .id("cancel-batch")
                            .cursor_pointer()
                            .text_color(rgb(0x415de5))
                            .child("停止")
                            .on_click(cx.listener(|this, _, _, _| {
                                let _ = this.service.commands.send(Command::CancelBatch);
                            })),
                    ),
            )
        })
        .when(self.track_picker.is_some(), |root| {
            let picker = self.track_picker.as_ref().expect("picker checked");
            let track_id = picker.track_id;
            let picker_generation = picker.generation;
            let track_count = picker.track_count;
            let can_select = !picker.busy
                && !picker.loading
                && !self.playlist_editor.busy
                && picker.error.is_none();
            let entries = picker
                .playlists
                .iter()
                .enumerate()
                .map(|(index, playlist)| {
                    let id = playlist.id;
                    div()
                        .id(("picker-playlist", index))
                        .p_2()
                        .rounded_md()
                        .child(playlist.name.clone())
                        .when(can_select, |row| {
                            row.cursor_pointer()
                                .hover(|style| style.bg(rgb(0xe9edf5)))
                                .on_click(cx.listener(move |this, _, _, _| {
                                    let command = if track_count > 1 {
                                        Command::AddPickedTracks(picker_generation, id)
                                    } else {
                                        Command::AddTrackToPlaylist(track_id, id)
                                    };
                                    let _ = this.service.commands.send(command);
                                }))
                        })
                })
                .collect::<Vec<_>>();
            let message = if picker.loading {
                "正在加载歌单…".to_owned()
            } else if let Some(error) = &picker.error {
                error.clone()
            } else if picker.playlists.is_empty() {
                "暂无自建歌单".to_owned()
            } else if picker.busy || self.playlist_editor.busy {
                "正在保存…".to_owned()
            } else {
                String::new()
            };
            root.child(
                div()
                    .mx_4()
                    .mb_3()
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(0xffffff))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(if track_count > 1 {
                                format!("将 {} 首歌曲加入歌单", track_count)
                            } else {
                                format!("将「{}」加入歌单", picker.track_title)
                            })
                            .child(
                                div()
                                    .id("picker-close")
                                    .cursor_pointer()
                                    .text_color(rgb(0x415de5))
                                    .child("关闭")
                                    .on_click(cx.listener(|this, _, _, _| {
                                        let _ =
                                            this.service.commands.send(Command::CloseTrackPicker);
                                    })),
                            ),
                    )
                    .when(!message.is_empty(), |panel| {
                        panel.child(div().text_sm().text_color(rgb(0x788196)).child(message))
                    })
                    .child(
                        div()
                            .id("picker-choices")
                            .max_h(px(180.))
                            .overflow_y_scroll()
                            .children(entries),
                    ),
            )
        })
    }
}
