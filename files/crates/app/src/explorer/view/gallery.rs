// SPDX-License-Identifier: AGPL-3.0-only

//! Drawing the Gallery (`explorer/gallery.rs`): square pictures side by side, each cut to its middle, with the month of those at the top
//! over them. A tile is the photo wall's (`photos.rs`), so it looks and answers as there; one of the phone has a small phone in its corner.

use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use arke_core::Entry;
use gpui::{AnyElement, Context, ObjectFit, Pixels, Styled as _, Window, div, prelude::*, px, svg};

use super::super::Explorer;
use super::super::gallery::taken;
use super::super::hover_info::Spot;
use super::super::photos::dates::{Day, Period};
use super::photos::{TileState, tile_icon};
use super::shells::{has_ring, item_list};
use crate::assets::Icon;
use crate::media::{ItemPicture, MediaKey, icon_source_px};
use crate::theme;

/// The smallest a tile gets; they fill the width.
fn tile_at_least() -> Pixels {
    theme::scaled_px(148.)
}

impl Explorer {
    /// The bar with the month, and the wall.
    pub(super) fn gallery_list(&mut self, focused: bool, cx: &mut Context<Self>) -> AnyElement {
        let count = self.search.results.as_ref().map_or(0, |r| r.hits.len());
        let laid_out = self.list_bounds.get().size.width;
        let width = if laid_out > px(0.) { laid_out } else { self.measured.pane_width };
        let (gap, side) = (theme::photo_gap(), theme::list_inset());
        // The scrollbar lies in the inset on the right.
        let room = (width - side * 2. - theme::s_8()).max(tile_at_least());
        let cols = (((room + gap) / (tile_at_least() + gap)).floor() as usize).max(1);
        let tile = (room - gap * (cols - 1) as f32) / cols as f32;
        let rows = count.div_ceil(cols);
        let Some(gallery) = &mut self.search.gallery else {
            return div().into_any_element();
        };
        (gallery.cols, gallery.tile) = (cols, tile);
        let month = gallery.shown_month.get();
        self.measured.laid_items = rows;
        let list = item_list(
            "gallery",
            rows,
            &self.search.scroll,
            cx.processor(move |this, range: Range<usize>, window, cx| this.gallery_rows(range, focused, window, cx)),
        )
        .pl(side);
        div()
            .debug_selector(|| "gallery".to_owned())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(
                div()
                    .flex_none()
                    .h(theme::h_photo_timeline())
                    .flex()
                    .items_center()
                    .px(side)
                    .text_size(theme::fs_14())
                    .font_weight(theme::FW_STRONG)
                    .children(month.map(|(year, month)| Period::Month { year, month }.label())),
            )
            .child(self.with_scrollbar(list, &self.search.scroll))
            .into_any_element()
    }

    fn gallery_rows(&mut self, range: Range<usize>, focused: bool, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (Some(results), Some(gallery)) = (self.search.results.clone(), &self.search.gallery) else {
            return Vec::new();
        };
        let (cols, tile) = (gallery.cols, gallery.tile);
        let first = range.start * cols;
        let last = (range.end * cols).min(results.hits.len());
        // The bar names the month at the top; scrolled into another, it is drawn again.
        let offset = super::super::groups::day_buckets(self.services.shell.as_ref()).offset;
        let month = results.hits.get(first).and_then(|h| taken(h)).and_then(|t| Day::of(t, offset)).and_then(|d| Period::Day(d).month());
        if gallery.shown_month.replace(month) != month {
            crate::redraw::after_this_frame(window);
        }
        let entries: Vec<Entry> = results.hits[first..last].iter().map(|hit| super::super::search_select::rel_entry(hit)).collect();
        let ahead: Vec<Entry> = results.hits[last..(last + entries.len()).min(results.hits.len())]
            .iter()
            .map(|hit| super::super::search_select::rel_entry(hit))
            .collect();
        let images = self.gallery_media(&entries, &ahead, tile, cx);
        let icon = tile_icon(f32::from(tile));
        let marks = self.hit_marks_with(&results.root, &entries, images, cx);
        let chosen = self.search_selected_count();
        let mut tiles = entries.iter().enumerate().map(|(k, entry)| {
            let (ix, hit) = (first + k, &results.hits[first + k]);
            let selected = self.hit_selected(ix, hit);
            let decor = self.decoration(k, entry, &marks);
            let decor = self.hover_info.watch(Spot::List(ix), decor);
            let state = TileState {
                selected,
                cursor: has_ring(self.search.cursor == Some(ix), selected, chosen),
                focused,
                exact: true,
                size: (f32::from(tile), f32::from(tile)),
                unread: false,
            };
            let rename = self
                .renaming
                .as_ref()
                .filter(|renaming| renaming.name == hit.rel)
                .map(|renaming| (renaming.input.clone(), renaming.problem));
            let on_phone = crate::suite_phone::is_on_it(Path::new(&*hit.rel));
            self.photo_tile(ix, entry, &decor, state, icon, rename, cx)
                .relative()
                .flex_none()
                .size(tile)
                .children(on_phone.then(phone_mark))
                .into_any_element()
        });
        let gap = theme::photo_gap();
        range
            .map(|_| {
                let row: Vec<AnyElement> = tiles.by_ref().take(cols).collect();
                div().h(tile + gap).flex().flex_none().gap(gap).children(row).into_any_element()
            })
            .collect()
    }

    /// The small pictures of `entries`, once loaded; those after them are asked for next.
    fn gallery_media(&mut self, entries: &[Entry], ahead: &[Entry], tile: Pixels, cx: &mut Context<Self>) -> Vec<Option<ItemPicture>> {
        let scale = self.measured.ui_scale;
        let px = self.display.show_thumbnails.then(|| arke_core::thumbs::source_size(f32::from(tile), scale));
        let icon_px = icon_source_px(f32::from(tile_icon(f32::from(tile))), scale);
        let mut allowed = std::collections::HashMap::new();
        let mut key = |entry: &Entry| {
            // The name is the whole path (`rel_entry`).
            let path = Path::new(&*entry.name);
            let dir = path.parent()?;
            let read = *allowed.entry(dir.to_path_buf()).or_insert_with(|| self.media_ok(dir, cx));
            let key = if read { MediaKey::at(path.to_path_buf(), entry, px) } else { MediaKey::unread(Path::new(""), entry, px.is_some()) };
            key.map(|k| k.with_icon_px(icon_px))
        };
        let keys: Vec<Option<MediaKey>> = entries.iter().map(&mut key).collect();
        let wanted: Vec<MediaKey> = keys.iter().flatten().cloned().chain(ahead.iter().filter_map(&mut key)).collect();
        let view = cx.entity_id();
        self.media.update(cx, |m, cx| m.want(view, wanted, cx));
        let media = self.media.read(cx);
        keys.iter().map(|k| k.as_ref().and_then(|k| media.picture(k))).collect()
    }

    /// Nothing in it: still looking, nothing that matches, or no pictures at all.
    pub(super) fn empty_gallery_state(&self, cx: &mut Context<Self>) -> AnyElement {
        if !self.nothing_to_search() {
            return self.no_match_state(t!("list.no_match").into_owned(), None, cx);
        }
        let icon = svg().path(Icon::ViewPhotos.path()).size(theme::icon_empty()).text_color(theme::text_subtle()).into_any_element();
        Self::empty_state(icon, t!("suite.gallery").into_owned(), Some(t!("suite.gallery_empty").into_owned()))
    }

    /// Above Pictures and Videos: the phone's folders with some, the newest first. A click goes to the folder on the phone.
    pub(super) fn phone_albums(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        use crate::shell::KnownFolder;
        if self.search.mode || self.columns_active() || self.is_filtering() || !self.display.show_thumbnails {
            return None;
        }
        let kind = self.known.kind_of(self.current_path()?).filter(|k| matches!(k, KnownFolder::Pictures | KnownFolder::Videos))?;
        let shots = crate::phone_files::shots()?;
        let albums = if kind == KnownFolder::Pictures { &shots.pictures } else { &shots.videos };
        if albums.is_empty() {
            return None;
        }
        let side = theme::scaled_px(104.);
        // As many as fit: the others are a click on the phone away.
        let fit = (((self.measured.pane_width - theme::list_inset() * 2.) / (side + theme::s_8())).floor() as usize).max(1);
        let albums: Vec<_> = albums.iter().take(fit).cloned().collect();
        let keys: Vec<Option<MediaKey>> = albums.iter().map(|a| MediaKey::unread(&a.path, &a.newest, true)).collect();
        // Not as this view, whose other column the preview pane has.
        let (view, id) = (self.path_bar.input.entity_id(), window.window_handle().window_id());
        self.media.update(cx, |m, cx| {
            m.drawing(id, view, cx);
            m.want_side(view, keys.iter().flatten().cloned().collect(), cx);
        });
        let pictures: Vec<_> = {
            let media = self.media.read(cx);
            keys.iter().map(|k| k.as_ref().and_then(|k| media.get(k))).collect()
        };
        let cards = albums.into_iter().zip(pictures).enumerate().map(|(ix, (album, picture))| {
            let label = album.name.clone();
            div()
                .id(("phone-album", ix))
                .debug_selector(move || format!("phone-album-{ix}"))
                .flex_none()
                .w(side)
                .flex()
                .flex_col()
                .gap(theme::s_4())
                .cursor_pointer()
                .child(
                    div()
                        .relative()
                        .size(side)
                        .rounded(theme::r_photo())
                        .overflow_hidden()
                        .bg(theme::wash())
                        .hover(|s| s.opacity(0.85))
                        .children(picture.map(|p| gpui::img(Arc::clone(&p)).size(side).rounded(theme::r_photo()).object_fit(ObjectFit::Cover)))
                        .child(phone_mark()),
                )
                .child(div().w_full().truncate().text_size(theme::fs_12()).child(label))
                .child(div().text_size(theme::fs_12()).text_color(theme::text_subtle()).child(arke_core::format::format_count(album.items)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.navigate(album.path.clone(), arke_core::NavKind::New, cx);
                }))
        });
        let cards: Vec<_> = cards.collect();
        Some(
            div()
                .debug_selector(|| "phone-albums".to_owned())
                .flex_none()
                .flex()
                .flex_col()
                .gap(theme::s_8())
                .px(theme::list_inset() + theme::s_4())
                .py(theme::s_8())
                .border_b_1()
                .border_color(theme::line())
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .font_weight(theme::FW_STRONG)
                        .text_color(theme::text_muted())
                        .child(t!("suite.on_phone").into_owned()),
                )
                .child(div().flex().gap(theme::s_8()).overflow_hidden().children(cards))
                .into_any_element(),
        )
    }
}

/// The corner of a picture that is on the phone.
fn phone_mark() -> gpui::Div {
    div()
        .absolute()
        .left(theme::s_6())
        .bottom(theme::s_6())
        .size(theme::s_20())
        .rounded(theme::R_FULL)
        .bg(theme::overlay())
        .flex()
        .items_center()
        .justify_center()
        .child(svg().path(Icon::Phone.path()).size(theme::s_12()).text_color(theme::text()))
}
