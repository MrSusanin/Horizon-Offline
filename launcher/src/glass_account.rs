//! Settings' Account card for the offline profile: the nickname that plays, and the skin and
//! cape PNGs the launcher keeps for it (`horizon_launcher::skins`). There is no Microsoft
//! sign-in in Horizon Offline: nothing here talks to the network.
use super::*;
use crate::glass_ui::{self as ui, white};
use gpui::RenderImage;
use horizon_launcher::skins::{self, Model};
use horizon_theme::glass::{ink, radius};
use std::path::PathBuf;
use std::sync::Arc;

/// Points per skin texel in the preview.
const TEXEL: f32 = 5.;

impl Launcher {
    /// Applies the nickname typed in the field: validates it, saves the profile and its look.
    pub(super) fn save_profile_name(&mut self) {
        let typed = self.name_input.text().trim().to_owned();
        let mut accounts = Accounts::load();
        let result = match accounts.rename(&typed) {
            Ok(()) => match accounts.save() {
                Ok(()) => {
                    self.accounts = accounts;
                    self.skin_seen = None;
                    self.name_input.set(self.accounts.name());
                    self.load_profile_heads();
                    Ok(tr("Name saved.").to_string())
                }
                Err(e) => Err(e),
            },
            Err(e) => Err(e),
        };
        self.profile_note = Some(result);
    }

    fn choose_profile_file(&mut self, cape: bool, cx: &mut Context<Self>) {
        let title = if cape { "Choose cape PNG" } else { "Choose skin PNG" };
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr(title).into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = paths.await else {
                return;
            };
            let Some(path) = paths.pop() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.take_profile_file(path, cape);
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn take_profile_file(&mut self, path: PathBuf, cape: bool) {
        let mut accounts = Accounts::load();
        let name = accounts.name();
        let dir = skins::dir();
        let done = skins::keep(&dir, &name, &path, cape).and_then(|()| {
            let mut look = accounts.look(&name);
            if cape {
                look.cape = true;
            } else {
                look.skin = true;
            }
            accounts.set_look(&name, look);
            accounts.save()
        });
        self.profile_note = Some(match done {
            Ok(()) => {
                self.accounts = accounts;
                self.skin_seen = None;
                Ok(tr(if cape { "Cape saved." } else { "Skin saved." }).to_string())
            }
            Err(e) => Err(e),
        });
    }

    /// Turns the profile's skin (or cape) on or off; the PNG stays on disk for later.
    fn set_profile_part(&mut self, cape: bool, on: bool) {
        let mut accounts = Accounts::load();
        let name = accounts.name();
        let mut look = accounts.look(&name);
        if cape {
            look.cape = on;
        } else {
            look.skin = on;
        }
        accounts.set_look(&name, look);
        match accounts.save() {
            Ok(()) => {
                self.accounts = accounts;
                self.skin_seen = None;
                self.profile_note = None;
            }
            Err(e) => self.profile_note = Some(Err(e)),
        }
    }

    fn set_profile_model(&mut self, model: Model) {
        let mut accounts = Accounts::load();
        let name = accounts.name();
        let mut look = accounts.look(&name);
        look.model = model;
        accounts.set_look(&name, look);
        match accounts.save() {
            Ok(()) => {
                self.accounts = accounts;
                self.skin_seen = None;
                self.profile_note = None;
            }
            Err(e) => self.profile_note = Some(Err(e)),
        }
    }

    /// The baked previews of the profile's skin (front, 16x32 texels) and cape (10x16), when
    /// the look has them. Re-baked when the window's scale changed or a file changed.
    fn profile_previews(&mut self) -> (Option<Arc<RenderImage>>, Option<Arc<RenderImage>>) {
        let scale = self.scale;
        let name = self.accounts.name();
        if let Some((seen_name, seen_scale, skin, cape)) = &self.skin_seen {
            if *seen_name == name && *seen_scale == scale {
                return (skin.clone(), cape.clone());
            }
        }
        let look = self.accounts.look(&name);
        let (skin_file, cape_file) = skins::files(&skins::dir(), &name);
        let read = |f: &PathBuf| std::fs::read(f).ok();
        let skin = read(&skin_file)
            .filter(|_| look.skin)
            .and_then(|b| skins::read_skin(&b).ok())
            .map(|png| art::bake(&skins::front(&png, look.model), 16, 32, TEXEL, scale));
        let cape = read(&cape_file)
            .filter(|_| look.cape)
            .and_then(|b| skins::read_cape(&b).ok())
            .map(|png| art::bake(&skins::cape_front(&png), 10, 16, TEXEL, scale));
        self.skin_seen = Some((name, scale, skin.clone(), cape.clone()));
        (skin, cape)
    }

    /// The nickname field: Enter saves, Escape leaves the field, every edit is kept in the
    /// field until Save is pressed (the profile's name changes only on save).
    fn profile_name_field(&self, cx: &mut Context<Self>, width: f32) -> Stateful<Div> {
        let t = self.theme;
        let focused = self.name_focused;
        let field = div()
            .id("profile-name")
            .track_focus(&self.name_focus)
            .child(crate::pad_nav::field(&self.name_focus))
            .flex()
            .items_center()
            .w(px(width))
            .h(px(40.))
            .px(px(12.))
            .overflow_hidden()
            .rounded(px(10.))
            .border_1()
            .border_color(if focused { t.accent } else { t.outline })
            .bg(t.well)
            .font_family(horizon_theme::glass::FONT)
            .text_size(px(15.))
            .cursor_text()
            .child(line_edit::content(
                &self.name_input,
                &t,
                focused,
                false,
                false,
                tr("3 to 16 letters, digits or _"),
            ))
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                window.focus(&this.name_focus, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                match line_edit::handle(&mut this.name_input, ev, cx) {
                    line_edit::Key::Pass => return,
                    line_edit::Key::Escape => window.blur(cx),
                    line_edit::Key::Enter => this.save_profile_name(),
                    _ => {}
                }
                cx.stop_propagation();
                cx.notify();
            }));
        line_edit::mouse(field, cx, |this| &mut this.name_input)
    }

    /// A small glass button of the profile card.
    fn glass_profile_button(
        &self,
        id: &'static str,
        label: String,
        t: &Theme,
    ) -> Stateful<Div> {
        keyboard(
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_center()
                .h(px(38.))
                .px(px(16.))
                .rounded(px(radius::ROW))
                .bg(white(0.10))
                .hover(|s| s.bg(white(0.16)))
                .cursor_pointer()
                .font_family(horizon_theme::glass::FONT)
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(white(ink::FULL))
                .child(label),
            t,
        )
    }

    /// Settings' Account card in the glass look: the profile, its nickname and its look.
    pub(super) fn glass_account(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let name = self.accounts.name();
        let look = self.accounts.look(&name);
        let (skin_preview, cape_preview) = self.profile_previews();
        let (has_skin_file, has_cape_file) = {
            let (s, c) = skins::files(&skins::dir(), &name);
            (s.is_file(), c.is_file())
        };
        let note = match &self.profile_note {
            Some(Ok(said)) => ui::text(13., FontWeight::NORMAL, 0.75)
                .text_color(white(0.75))
                .child(said.clone()),
            Some(Err(why)) => ui::text(13., FontWeight::NORMAL, 0.75)
                .text_color(gpui::rgb(0xf87171))
                .child(why.clone()),
            None => ui::text(13., FontWeight::NORMAL, 0.5).child(tr(
                "The offline profile: your nickname in single player and on servers that \
                 accept players without an account.",
            )),
        };

        let name_row = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(self.profile_name_field(cx, 240.))
            .child(
                self.glass_profile_button("profile-save", tr("Save").to_string(), &t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.save_profile_name();
                        cx.notify();
                    })),
            );

        let preview = div()
            .flex()
            .items_end()
            .gap(px(12.))
            .min_h(px(160.))
            .when_some(skin_preview.clone(), |d, image| {
                d.child(
                    gpui::img(image)
                        .w(px(16. * TEXEL))
                        .h(px(32. * TEXEL)),
                )
            })
            .when_some(cape_preview.clone(), |d, image| {
                d.child(gpui::img(image).w(px(10. * TEXEL)).h(px(16. * TEXEL)))
            })
            .when(skin_preview.is_none() && cape_preview.is_none(), |d| {
                d.child(ui::text(14., FontWeight::NORMAL, 0.55).child(tr(
                    "No skin of your own yet: the game draws the default one.",
                )))
            });

        let skin_buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                self.glass_profile_button(
                    "profile-skin",
                    tr(if has_skin_file { "Choose another skin PNG…" } else { "Choose skin PNG…" })
                        .to_string(),
                    &t,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.choose_profile_file(false, cx);
                    cx.notify();
                })),
            )
            .when(look.skin, |d| {
                d.child(
                    self.glass_profile_button("profile-skin-off", tr("Remove skin").to_string(), &t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.set_profile_part(false, false);
                            cx.notify();
                        })),
                )
            })
            .child(
                self.glass_profile_button(
                    "profile-cape",
                    tr(if has_cape_file { "Choose another cape PNG…" } else { "Choose cape PNG…" })
                        .to_string(),
                    &t,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.choose_profile_file(true, cx);
                    cx.notify();
                })),
            )
            .when(look.cape, |d| {
                d.child(
                    self.glass_profile_button("profile-cape-off", tr("Remove cape").to_string(), &t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.set_profile_part(true, false);
                            cx.notify();
                        })),
                )
            });

        let model_buttons = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(ui::text(14., FontWeight::NORMAL, 0.65).child(tr("Arms:")))
            .child(
                self.glass_profile_button("profile-classic", tr("Classic").to_string(), &t)
                    .when(look.model == Model::Classic, |d| d.bg(white(0.24)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.set_profile_model(Model::Classic);
                        cx.notify();
                    })),
            )
            .child(
                self.glass_profile_button("profile-slim", tr("Slim").to_string(), &t)
                    .when(look.model == Model::Slim, |d| d.bg(white(0.24)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.set_profile_model(Model::Slim);
                        cx.notify();
                    })),
            );

        div()
            .flex()
            .flex_col()
            .rounded(px(16.))
            .bg(white(0.045))
            .border_1()
            .border_color(white(ui::edge::REST))
            .p(px(24.))
            .gap(px(14.))
            .child(
                div()
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(22.))
                    .line_height(px(28.))
                    .text_color(white(ink::FULL))
                    .child(tr("Profile")),
            )
            .child(note)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex_none()
                            .size(px(48.))
                            .rounded(px(12.))
                            .overflow_hidden()
                            .child(self.profile_heads.draw(
                                Some(name.as_str()),
                                48.,
                                self.scale,
                                &t,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(
                                div()
                                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(18.))
                                    .text_color(white(ink::FULL))
                                    .child(name.clone()),
                            )
                            .child(
                                ui::text(13., FontWeight::NORMAL, 0.55).child(format!(
                                    "Offline profile · UUID {}",
                                    self.accounts
                                        .selected()
                                        .map(|a| a.uuid.clone())
                                        .unwrap_or_default()
                                )),
                            ),
                    ),
            )
            .child(name_row)
            .child(preview)
            .child(skin_buttons)
            .child(model_buttons)
            .child(
                ui::text(12., FontWeight::NORMAL, 0.45).child(tr(
                    "A 64×64 (or 64×32) skin PNG and a 64×32 cape PNG. You see the skin on \
                     yourself in single player and where the server sends no skin of its own; \
                     capes aren't drawn by the game yet.",
                )),
            )
    }

    /// Settings' Account rows in the blocky look: the same offline profile, as numbered rows;
    /// returns them and how many there are.
    pub(crate) fn account_rows(&mut self, cx: &mut Context<Self>) -> (Div, usize) {
        let t = self.theme;
        let name = self.accounts.name();
        let look = self.accounts.look(&name);
        let (has_skin_file, has_cape_file) = {
            let (s, c) = skins::files(&skins::dir(), &name);
            (s.is_file(), c.is_file())
        };
        let note: AnyElement = match &self.profile_note {
            Some(Ok(said)) => div()
                .text_color(t.success)
                .child(said.clone())
                .into_any_element(),
            Some(Err(why)) => div()
                .text_color(t.danger)
                .child(why.clone())
                .into_any_element(),
            None => div()
                .child(tr(
                    "The offline profile: no Microsoft account, just this nickname.",
                ))
                .into_any_element(),
        };
        let name_actions = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(self.profile_name_field(cx, 220.))
            .child(
                button("profile-save", "Save", Kind::Secondary, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.save_profile_name();
                        cx.notify();
                    },
                )),
            );
        let skin_detail = trf(
            "Model: {model}. A 64×64 (or 64×32) skin PNG. You see it on yourself in single player and where the server sends no skin of its own.",
            &[(
                "model",
                if look.model == Model::Slim {
                    "slim (3-pixel arms)"
                } else {
                    "classic (4-pixel arms)"
                },
            )],
        );
        let mut skin_actions = div().flex().items_center().gap(px(4.));
        skin_actions = skin_actions
            .child(
                button(
                    "profile-skin",
                    if has_skin_file {
                        "Choose another PNG…"
                    } else {
                        "Choose PNG…"
                    },
                    Kind::Ghost,
                    &t,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.choose_profile_file(false, cx);
                    cx.notify();
                })),
            )
            .child(
                button("profile-classic", "Classic", Kind::Ghost, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.set_profile_model(Model::Classic);
                        cx.notify();
                    },
                )),
            )
            .child(
                button("profile-slim", "Slim", Kind::Ghost, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.set_profile_model(Model::Slim);
                        cx.notify();
                    },
                )),
            );
        if look.skin {
            skin_actions = skin_actions.child(
                button("profile-skin-off", "Remove", Kind::Ghost, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.set_profile_part(false, false);
                        cx.notify();
                    },
                )),
            );
        }
        let mut cape_actions = div().flex().items_center().gap(px(4.)).child(
            button(
                "profile-cape",
                if has_cape_file {
                    "Choose another PNG…"
                } else {
                    "Choose PNG…"
                },
                Kind::Ghost,
                &t,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.choose_profile_file(true, cx);
                cx.notify();
            })),
        );
        if look.cape {
            cape_actions = cape_actions.child(
                button("profile-cape-off", "Remove", Kind::Ghost, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.set_profile_part(true, false);
                        cx.notify();
                    },
                )),
            );
        }
        let rows = div()
            .flex()
            .flex_col()
            .child(index_row(
                1,
                tr("Player name"),
                Some(note),
                Some(name_actions.into_any_element()),
                &t,
            ))
            .child(index_row(
                2,
                tr("Skin"),
                Some(div().child(skin_detail).into_any_element()),
                Some(skin_actions.into_any_element()),
                &t,
            ))
            .child(index_row(
                3,
                tr("Cape"),
                Some(
                    div()
                        .child(tr(
                            "A 64×32 cape PNG, kept by the launcher and handed to the game. The game doesn't draw capes yet.",
                        ))
                        .into_any_element(),
                ),
                Some(cape_actions.into_any_element()),
                &t,
            ));
        (rows, 3)
    }
}
