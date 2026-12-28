//! The extensions page, laid out like the one of Zed.

use ui::{
    Chip, Headline, HeadlineSize, ToggleButtonGroup, ToggleButtonGroupSize, ToggleButtonGroupStyle,
    ToggleButtonSimple, prelude::*,
};

use crate::{
    app::{Filter, Viewer},
    models::extension::{Category, Extension},
};

impl Viewer {
    pub(crate) fn extensions_page(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let install = Button::new("install-dev-extension", "Install Dev Extension")
            .style(ButtonStyle::Outlined)
            .size(ButtonSize::Medium)
            .on_click(cx.listener(|viewer, _, window, cx| viewer.choose_dev_extension(window, cx)));
        let query = self.query.to_lowercase();
        let cards: Vec<_> = self
            .extensions
            .iter()
            .filter_map(|found| match found {
                Ok(extension) => (self.filter.shows(extension)
                    && self
                        .category
                        .is_none_or(|c| extension.category() == Some(c))
                    && extension.matches(&query))
                .then(|| self.card(extension, cx).into_any_element()),
                Err(reason) => Some(
                    Label::new(reason.clone())
                        .color(Color::Error)
                        .into_any_element(),
                ),
            })
            .collect();
        let empty = cards.is_empty().then(|| {
            Label::new(match self.filter {
                _ if !query.is_empty() => "No extensions that match your search.",
                Filter::All => "No extensions.",
                Filter::Installed => "No extensions installed.",
                Filter::NotInstalled => "Everything is installed.",
            })
            .color(Color::Muted)
        });
        let tab = |label, filter| {
            ToggleButtonSimple::new(
                label,
                cx.listener(move |viewer, _, _, cx| {
                    viewer.filter = filter;
                    cx.notify();
                }),
            )
        };
        let tabs = ToggleButtonGroup::single_row(
            "extension-tabs",
            [
                tab("All", Filter::All),
                tab("Installed", Filter::Installed),
                tab("Not Installed", Filter::NotInstalled),
            ],
        )
        .style(ToggleButtonGroupStyle::Outlined)
        .size(ToggleButtonGroupSize::Custom(rems_from_px(30_f32)))
        .label_size(LabelSize::Default)
        .auto_width()
        .selected_index(self.filter as usize);
        let tabs = div()
            .debug_selector(|| "extension-tabs".into())
            .flex_none()
            .child(tabs);
        // The kinds of extension, as Zed lists them under the search box.
        let kind = |category: Option<Category>| {
            let label = category.map_or("All", Category::name);
            let id = format!("kind-{}", label.to_lowercase());
            let button = Button::new(SharedString::from(id.clone()), label)
                // Red text marks the chosen one; a box shows only under the pointer.
                .when(self.category == category, |button| {
                    button.color(Color::Accent)
                })
                .on_click(cx.listener(move |viewer, _, _, cx| {
                    viewer.category = category;
                    cx.notify();
                }));
            div().debug_selector(move || id).child(button)
        };
        let kinds = h_flex()
            .flex_wrap()
            .gap_1()
            .child(kind(None))
            .children(Category::ALL.map(|category| kind(Some(category))));
        let colors = cx.theme().colors();
        let search = h_flex()
            .h_8()
            .flex_1()
            .min_w(px(220.))
            .px_2()
            .gap_2()
            .border_1()
            .border_color(colors.border)
            .rounded_md()
            .child(Icon::new(IconName::MagnifyingGlass).color(Color::Muted))
            .child(if self.query.is_empty() {
                Label::new("Search extensions...").color(Color::Placeholder)
            } else {
                Label::new(self.query.clone())
            });
        v_flex()
            .debug_selector(|| "extensions-page".into())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(
                v_flex()
                    .p_4()
                    .pb_2()
                    .gap_4()
                    .border_b_1()
                    .border_color(colors.border_variant)
                    .child(
                        h_flex()
                            .flex_wrap()
                            .gap_2()
                            .justify_between()
                            .child(Headline::new("Extensions").size(HeadlineSize::Large))
                            .child(install),
                    )
                    .child(h_flex().flex_wrap().gap_2().child(search).child(tabs))
                    .child(kinds)
                    .children(
                        self.problem
                            .clone()
                            .map(|reason| Label::new(reason).color(Color::Error)),
                    ),
            )
            .child(
                v_flex()
                    .id("extension-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .gap_2()
                    .children(cards)
                    .children(empty),
            )
    }

    pub(crate) fn card(
        &self,
        extension: &Extension,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let action = self.action(extension, cx);
        let category = extension.category().map(|c| Chip::new(c.name()));
        let colors = cx.theme().colors();
        let name = format!("card-{}", extension.name);
        v_flex()
            .debug_selector(|| name)
            .flex_none()
            .p_3()
            .gap_1()
            .rounded_md()
            .border_1()
            .border_color(colors.border_variant)
            .bg(colors.elevated_surface_background)
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Headline::new(extension.name.clone()).size(HeadlineSize::Small))
                            .child(
                                Label::new(format!("v{}", extension.version))
                                    .size(LabelSize::Small)
                                    .color(Color::Muted),
                            )
                            .children(category),
                    )
                    .children(action),
            )
            .child(Label::new(extension.description.clone()).size(LabelSize::Small))
            .child(
                Label::new(extension.authors.join(", "))
                    .size(LabelSize::Small)
                    .color(Color::Muted),
            )
    }

    /// Install for one of the catalog; Uninstall for one installed as a link.
    pub(crate) fn action(
        &self,
        extension: &Extension,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if extension.installed && !extension.linked {
            return None; // a folder of the user: not ours to remove
        }
        let (kind, label) = if extension.installed {
            ("uninstall", "Uninstall")
        } else {
            ("install", "Install")
        };
        let selector = format!("{kind}-{}", extension.name);
        let extension = extension.clone();
        let button = Button::new(SharedString::from(selector.clone()), label)
            .style(ButtonStyle::Outlined)
            .on_click(cx.listener(move |viewer, _, window, cx| {
                if extension.installed {
                    viewer.uninstall(&extension, window, cx);
                } else {
                    viewer.install(&extension.folder, window, cx);
                }
            }));
        Some(div().debug_selector(|| selector).child(button))
    }
}
