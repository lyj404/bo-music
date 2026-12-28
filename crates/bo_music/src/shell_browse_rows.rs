use super::*;

impl MusicApp {
    pub(super) fn render_browse_rows(
        &self,
        view: &BrowseView,
        selected: &[(usize, i64)],
        queue_stamp: Option<(u64, u64)>,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let rgb = appearance::paint(cx);
        let colors = appearance::palette(cx);
        let current = self.player.as_ref().filter(|player| {
            matches!(player.state, PlaybackState::Playing | PlaybackState::Paused)
        });
        let current_row = match (&view.content, current.and_then(|player| player.track_id)) {
            (BrowseContent::Tracks(tracks), Some(id)) => {
                tracks.iter().position(|track| track.id == id)
            }
            _ => None,
        };
        match &view.content {
            BrowseContent::Charts(sections) => sections
                .iter()
                .enumerate()
                .map(|(section_index, section)| {
                    let rows = section
                        .charts
                        .iter()
                        .enumerate()
                        .map(|(index, chart)| {
                            let chart = chart.clone();
                            let preview = chart
                                .preview_tracks
                                .iter()
                                .take(3)
                                .map(|track| track.title.as_str())
                                .collect::<Vec<_>>()
                                .join(" · ");
                            div()
                                .id(("chart", section_index * 10000 + index))
                                .w(px(180.))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .p_2()
                                .rounded_md()
                                .hover(|style| style.bg(rgb(0xe9edf5)).cursor_pointer())
                                .child(self.cover(chart.cover_url.as_deref(), 164.0, cx))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(div().child(chart.name.clone()))
                                        .child(
                                            div().text_sm().text_color(rgb(0x8a91a2)).child(
                                                format!("{}  {}", chart.update_text, preview),
                                            ),
                                        ),
                                )
                                .on_click(cx.listener(move |this, _, _, _| {
                                    let _ = this
                                        .service
                                        .commands
                                        .send(Command::OpenChart(chart.clone()));
                                }))
                        })
                        .collect::<Vec<_>>();
                    div()
                        .child(
                            div()
                                .p_3()
                                .font_weight(gpui::FontWeight::BOLD)
                                .child(section.title.clone()),
                        )
                        .child(div().flex().flex_wrap().children(rows))
                        .into_any_element()
                })
                .collect::<Vec<_>>(),
            BrowseContent::Playlists(items) => items
                .iter()
                .enumerate()
                .map(|(index, playlist)| {
                    let playlist = playlist.clone();
                    div()
                        .id(("playlist", index))
                        .w(px(156.))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_2()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|row| row.bg(rgb(0xe9edf5)))
                        .child(self.cover(playlist.cover_url.as_deref(), 140.0, cx))
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(playlist.name.clone()),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0x8a91a2))
                                .child(format!("{} 首", playlist.music_count)),
                        )
                        .on_click(cx.listener(move |this, _, _, _| {
                            let _ = this
                                .service
                                .commands
                                .send(Command::OpenPlaylist(playlist.clone()));
                        }))
                        .into_any_element()
                })
                .collect::<Vec<_>>(),
            BrowseContent::Albums(items) => items
                .iter()
                .enumerate()
                .map(|(index, album)| {
                    let album = album.clone();
                    div()
                        .id(("album", index))
                        .w(px(156.))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_2()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|row| row.bg(rgb(0xe9edf5)))
                        .child(self.cover(album.cover_url.as_deref(), 140.0, cx))
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(album.name.clone()),
                        )
                        .child(
                            div()
                                .w_full()
                                .text_sm()
                                .min_w_0()
                                .truncate()
                                .text_color(rgb(0x687083))
                                .child(album.artist_text.clone()),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0x8a91a2))
                                .child(format!("{} 首", album.music_count)),
                        )
                        .on_click(cx.listener(move |this, _, _, _| {
                            let _ = this
                                .service
                                .commands
                                .send(Command::OpenAlbum(album.clone()));
                            let _ = this.service.commands.send(Command::LoadDetails);
                        }))
                        .into_any_element()
                })
                .collect::<Vec<_>>(),
            BrowseContent::Artists(items) => items
                .iter()
                .enumerate()
                .map(|(index, artist)| {
                    let artist = artist.clone();
                    div()
                        .id(("artist", index))
                        .w(px(156.))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_2()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|row| row.bg(rgb(0xe9edf5)))
                        .child(self.cover(artist.cover_url.as_deref(), 140.0, cx))
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(artist.name.clone()),
                        )
                        .child(div().text_sm().text_color(rgb(0x8a91a2)).child(format!(
                            "{} 首 · {} 张专辑",
                            artist.song_count, artist.album_count
                        )))
                        .on_click(cx.listener(move |this, _, _, _| {
                            let _ = this
                                .service
                                .commands
                                .send(Command::OpenArtist(artist.clone()));
                            let _ = this.service.commands.send(Command::LoadDetails);
                        }))
                        .into_any_element()
                })
                .collect::<Vec<_>>(),
            BrowseContent::Tracks(tracks) => tracks
                .iter()
                .enumerate()
                .map(|(index, track)| {
                    let track_id = track.id;
                    let picker_track = track.clone();
                    let generation = view.generation;
                    let editable_playlist = view.editable_playlist;
                    let checked = selected.contains(&(index, track_id));
                    let source = BatchSource::Browse(generation);
                    let selecting = self.batch_generation == Some(source);
                    let show_actions = self.row_actions == Some((source, index, track_id));
                    let is_current = current_row == Some(index);
                    div()
                        .id(("playlist-track", index))
                        .group("browse-track-row")
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_3()
                        .p_3()
                        .rounded_md()
                        .cursor_pointer()
                        .when(checked && !is_current, |row| row.bg(colors.elevated))
                        .when(is_current, |row| row.bg(colors.accent_hover))
                        .hover(|row| {
                            row.bg(if is_current {
                                colors.accent_hover
                            } else {
                                colors.hover
                            })
                        })
                        .when(selecting && track_id <= 0, |row| {
                            row.child(div().w(px(24.)))
                        })
                        .when(selecting && track_id > 0, |row| {
                            row.child(
                                ui::track_checkbox(("batch-select-track", index), checked, cx)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.toggle_batch_track(source, index, track_id, cx);
                                    })),
                            )
                        })
                        .child(self.cover(track.cover_url.as_deref(), 40.0, cx))
                        .child(
                            div()
                                .w(px(36.))
                                .flex()
                                .items_center()
                                .text_color(colors.muted)
                                .child(if !is_current {
                                    div().child(format!("{:02}", index + 1)).into_any_element()
                                } else if current.is_some_and(|p| p.state == PlaybackState::Playing)
                                {
                                    ui::playing_bars(colors.accent).into_any_element()
                                } else {
                                    ui::icon("pause", colors.accent)
                                        .size(px(15.))
                                        .into_any_element()
                                }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .truncate()
                                        .when(is_current, |title| {
                                            title
                                                .text_color(colors.accent)
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                        })
                                        .child(track.title.clone()),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(rgb(0x788196))
                                        .child(track.artist_text.clone()),
                                ),
                        )
                        .when(!compact, |row| {
                            row.child(
                                div()
                                    .w(px(140.))
                                    .truncate()
                                    .text_sm()
                                    .text_color(rgb(0x788196))
                                    .child(track.album_name.clone().unwrap_or_default()),
                            )
                        })
                        .child(
                            div()
                                .w(px(40.))
                                .text_size(px(11.))
                                .text_color(rgb(0x788196))
                                .child(clock(track.duration_seconds.max(0) as u64)),
                        )
                        .child(
                            ui::icon_button(("browse-track-more", index), "more", cx).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.row_actions = if show_actions {
                                        None
                                    } else {
                                        Some((source, index, track_id))
                                    };
                                    cx.notify();
                                }),
                            ),
                        )
                        .when(show_actions, |row| {
                            row.child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_4()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(0xf5f7fb))
                                    .child(
                                        div()
                                            .id(("browse-track-add", index))
                                            .text_sm()
                                            .text_color(rgb(0x415de5))
                                            .child("加入歌单")
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                cx.stop_propagation();
                                                let _ = this.service.commands.send(
                                                    Command::OpenTrackPicker(picker_track.clone()),
                                                );
                                            })),
                                    )
                                    .when(queue_stamp.is_some() && track_id > 0, |row| {
                                        let (account, revision) =
                                            queue_stamp.expect("queue checked");
                                        row.child(
                                            div()
                                                .id(("browse-track-append", index))
                                                .text_sm()
                                                .text_color(rgb(0x415de5))
                                                .child("排队")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    let _ = this.service.commands.send(
                                                        Command::EditBrowseQueue(
                                                            account, revision, index, track_id,
                                                            generation, false,
                                                        ),
                                                    );
                                                })),
                                        )
                                        .child(
                                            div()
                                                .id(("browse-track-next", index))
                                                .text_sm()
                                                .text_color(rgb(0x415de5))
                                                .child("下一首")
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    let _ = this.service.commands.send(
                                                        Command::EditBrowseQueue(
                                                            account, revision, index, track_id,
                                                            generation, true,
                                                        ),
                                                    );
                                                })),
                                        )
                                    })
                                    .when(
                                        editable_playlist.is_some() && !self.playlist_editor.busy,
                                        |row| {
                                            let playlist_id =
                                                editable_playlist.expect("playlist checked");
                                            row.child(
                                                ui::icon_button_labeled(
                                                    ("browse-track-remove", index),
                                                    "delete",
                                                    "从歌单移除",
                                                    cx,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    let _ = this.service.commands.send(
                                                        Command::RemovePlaylistTrack(
                                                            playlist_id,
                                                            index,
                                                            track_id,
                                                            generation,
                                                        ),
                                                    );
                                                })),
                                            )
                                        },
                                    ),
                            )
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if selecting {
                                this.toggle_batch_track(source, index, track_id, cx);
                                return;
                            }
                            let _ = this
                                .service
                                .commands
                                .send(Command::PlayBrowse(index, track_id, generation));
                        }))
                        .into_any_element()
                })
                .collect::<Vec<_>>(),
        }
    }
}
