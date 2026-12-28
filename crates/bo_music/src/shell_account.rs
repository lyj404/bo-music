use super::*;
use gpui::{AnyElement, Div, FontWeight, Stateful};

impl MusicApp {
    pub(super) fn render_account_dropdown(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = appearance::palette(cx);
        let active = self.auth.account.as_ref().filter(|_| !self.adding_account);
        div()
            .id("account-overlay")
            .absolute()
            .top(px(72.))
            .right(px(24.))
            .w(px(364.))
            .max_h(gpui::relative(0.8))
            .occlude()
            .shadow_lg()
            .border_1()
            .border_color(colors.border)
            .rounded_xl()
            .bg(colors.surface)
            .text_color(colors.text)
            .overflow_y_scroll()
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_account_menu(cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(if active.is_some() {
                                "账号管理"
                            } else if self.adding_account {
                                "添加账号"
                            } else {
                                "登录波点账号"
                            }),
                    )
                    .child(
                        ui::icon_button_labeled("account-close", "close", "关闭", cx)
                            .on_click(cx.listener(|this, _, _, cx| this.close_account_menu(cx))),
                    ),
            )
            .child(if let Some(account) = active {
                self.render_active_account(account, cx).into_any_element()
            } else {
                self.render_account_login(cx).into_any_element()
            })
            .when(!self.adding_account, |panel| {
                let active_uid = active.map(|account| account.uid.as_str());
                let saved = self
                    .remembered_accounts
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| Some(entry.uid.as_str()) != active_uid);
                panel.when(saved.clone().next().is_some(), |panel| {
                    panel.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_xs().text_color(colors.muted).child("已保存账号"))
                            .children(saved.map(|(index, entry)| {
                                let name = account_name(entry.nickname.as_deref(), &entry.uid);
                                let switch_uid = entry.uid.clone();
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .py_1()
                                    .child(account_avatar(name, 28., cx))
                                    .child(
                                        div().flex_1().truncate().text_sm().child(name.to_owned()),
                                    )
                                    .when(entry.stale, |row| {
                                        row.child(
                                            div()
                                                .text_xs()
                                                .text_color(colors.muted)
                                                .child("已失效"),
                                        )
                                    })
                                    .when(!entry.stale, |row| {
                                        row.child(
                                            account_action(
                                                ("switch-account", index),
                                                "切换",
                                                !self.auth.busy,
                                                false,
                                                cx,
                                            )
                                            .on_click(
                                                cx.listener(move |this, _, _, _| {
                                                    if !this.auth.busy {
                                                        let _ = this.service.commands.send(
                                                            Command::SwitchAccount(
                                                                switch_uid.clone(),
                                                            ),
                                                        );
                                                    }
                                                }),
                                            ),
                                        )
                                    })
                                    .child(self.forget_account_button(index, &entry.uid, cx))
                            })),
                    )
                })
            })
            .when(self.account_cleanup_pending, |panel| {
                panel.child(
                    account_action(
                        "account-cleanup",
                        "重试清理待处理的凭据",
                        !self.auth.busy,
                        false,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, _| {
                        if !this.auth.busy {
                            let _ = this.service.commands.send(Command::RetryAccountCleanup);
                        }
                    })),
                )
            })
            .when(
                self.auth.busy
                    || !matches!(
                        self.auth.message.as_str(),
                        "" | "登录成功" | "未登录" | "已登录"
                    ),
                |panel| {
                    panel.child(
                        div()
                            .rounded_md()
                            .bg(colors.elevated)
                            .px_3()
                            .py_2()
                            .text_sm()
                            .text_color(colors.muted)
                            .child(self.auth.message.clone()),
                    )
                },
            )
            .into_any_element()
    }

    fn render_active_account(
        &self,
        account: &bo_music_app::auth::Account,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = appearance::palette(cx);
        let name = account_name(account.nickname.as_deref(), &account.uid);
        let saved = self
            .remembered_accounts
            .iter()
            .enumerate()
            .find(|(_, entry)| entry.uid == account.uid);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .bg(colors.elevated)
                    .p_3()
                    .child(account_avatar(name, 44., cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(name.to_owned()),
                            )
                            .child(div().text_xs().text_color(colors.muted).child("当前账号")),
                    )
                    .when_some(saved, |row, (index, entry)| {
                        row.child(self.forget_account_button(index, &entry.uid, cx))
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        account_action("account-add", "添加账号", !self.auth.busy, true, cx)
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !this.auth.busy {
                                    this.adding_account = true;
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        account_action("logout", "退出登录", !self.auth.busy, false, cx)
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, _| {
                                if !this.auth.busy {
                                    let _ = this.service.commands.send(Command::SignOut);
                                }
                            })),
                    ),
            )
    }

    fn forget_account_button(&self, index: usize, uid: &str, cx: &mut Context<Self>) -> AnyElement {
        let confirm = self.forget_pending.as_deref() == Some(uid);
        let uid = uid.to_owned();
        ui::icon_button_labeled(
            ("forget-account", index),
            "delete",
            if confirm {
                "再次点击确认移除账号"
            } else {
                "移除账号"
            },
            cx,
        )
        .when(confirm, |button| {
            button.bg(appearance::palette(cx).danger_hover)
        })
        .when(self.auth.busy, |button| {
            button.opacity(0.45).cursor_default()
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            if !this.auth.busy {
                if this.forget_pending.as_deref() == Some(uid.as_str()) {
                    let _ = this
                        .service
                        .commands
                        .send(Command::ForgetAccount(uid.clone()));
                    this.forget_pending = None;
                } else {
                    this.forget_pending = Some(uid.clone());
                }
                cx.notify();
            }
        }))
        .into_any_element()
    }

    fn render_account_login(&self, cx: &mut Context<Self>) -> Div {
        let colors = appearance::palette(cx);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .gap_1()
                    .p_1()
                    .rounded_lg()
                    .bg(colors.background)
                    .children(
                        [(false, "手机号登录"), (true, "扫码登录")].map(|(qr, label)| {
                            let selected = self.show_qr == qr;
                            div()
                                .id(("account-method", usize::from(qr)))
                                .flex_1()
                                .text_center()
                                .text_sm()
                                .rounded_md()
                                .py_2()
                                .text_color(if selected {
                                    colors.accent
                                } else {
                                    colors.muted
                                })
                                .when(selected, |tab| {
                                    tab.bg(colors.elevated).font_weight(FontWeight::SEMIBOLD)
                                })
                                .child(label)
                                .when(!selected && !self.auth.busy, |tab| {
                                    tab.cursor_pointer()
                                        .hover(|tab| tab.bg(colors.hover))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.show_qr = qr;
                                            let _ = this.service.commands.send(if qr {
                                                Command::StartQr
                                            } else {
                                                Command::CancelQr
                                            });
                                            cx.notify();
                                        }))
                                })
                        }),
                    ),
            )
            .child(if self.show_qr {
                self.render_qr_login(cx)
            } else {
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.phone_input.clone())
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(div().flex_1().min_w_0().child(self.code_input.clone()))
                            .child(
                                account_action(
                                    "send-sms",
                                    "发送验证码",
                                    !self.auth.busy,
                                    false,
                                    cx,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if !this.auth.busy {
                                            let mobile =
                                                this.phone_input.read(cx).text().to_owned();
                                            let _ = this
                                                .service
                                                .commands
                                                .send(Command::RequestSms(mobile));
                                        }
                                    },
                                )),
                            ),
                    )
                    .child(
                        account_action("phone-login", "登录", !self.auth.busy, true, cx)
                            .mt_1()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !this.auth.busy {
                                    let mobile = this.phone_input.read(cx).text().to_owned();
                                    let code = this.code_input.read(cx).text().to_owned();
                                    let _ = this
                                        .service
                                        .commands
                                        .send(Command::LoginPhone(mobile, code));
                                }
                            })),
                    )
            })
            .when(self.adding_account, |panel| {
                panel.child(
                    account_action(
                        "account-add-cancel",
                        "返回账号管理",
                        !self.auth.busy,
                        false,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if !this.auth.busy {
                            this.adding_account = false;
                            if this.show_qr {
                                this.show_qr = false;
                                let _ = this.service.commands.send(Command::CancelQr);
                            }
                            cx.notify();
                        }
                    })),
                )
            })
    }

    fn render_qr_login(&self, cx: &mut Context<Self>) -> Div {
        let colors = appearance::palette(cx);
        let qr = match &self.qr {
            QrDisplay::Ready { width, modules } => {
                let cell = (184 / *width).max(1) as f32;
                div()
                    .p(px(cell * 4.))
                    .rounded_md()
                    .bg(gpui::rgb(0xffffff))
                    .flex()
                    .flex_col()
                    .children(modules.chunks(*width).map(|row| {
                        div().flex().children(row.iter().map(|dark| {
                            div().size(px(cell)).bg(gpui::rgb(if *dark {
                                0x000000
                            } else {
                                0xffffff
                            }))
                        }))
                    }))
                    .into_any_element()
            }
            state => div()
                .size(px(180.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .bg(colors.elevated)
                .text_sm()
                .text_color(colors.muted)
                .child(match state {
                    QrDisplay::Loading => "正在获取二维码…",
                    QrDisplay::Expired => "二维码已过期",
                    QrDisplay::Failed => "二维码获取或登录失败",
                    _ => "请刷新二维码",
                })
                .into_any_element(),
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(qr)
            .child(
                div()
                    .text_sm()
                    .text_color(colors.muted)
                    .child("使用波点 App 扫码登录"),
            )
            .child(
                account_action("qr-refresh", "刷新二维码", !self.auth.busy, false, cx).on_click(
                    cx.listener(|this, _, _, _| {
                        if !this.auth.busy {
                            let _ = this.service.commands.send(Command::StartQr);
                        }
                    }),
                ),
            )
    }
}

fn account_name<'a>(nickname: Option<&'a str>, uid: &'a str) -> &'a str {
    nickname
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(uid)
}

fn account_avatar(name: &str, size: f32, cx: &App) -> Div {
    let colors = appearance::palette(cx);
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .bg(colors.accent_hover)
        .text_color(colors.accent)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(size * 0.42))
        .font_weight(FontWeight::SEMIBOLD)
        .child(
            name.chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string(),
        )
}

fn account_action(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    enabled: bool,
    primary: bool,
    cx: &App,
) -> Stateful<Div> {
    let colors = appearance::palette(cx);
    let rgb = appearance::paint(cx);
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .px_3()
        .py_2()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .bg(if primary {
            rgb(0x4d66e5)
        } else {
            colors.elevated
        })
        .text_color(if primary {
            gpui::rgb(0xffffff)
        } else {
            colors.text
        })
        .child(label)
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(move |button| button.bg(if primary { rgb(0x3854d5) } else { colors.hover }))
                .active(|button| button.opacity(0.82))
        })
        .when(!enabled, |button| button.opacity(0.5).cursor_default())
}
