//! A one-line text field. shortcut: the cursor always stays at the end, add selection if names get long.

use gpui::{
    App, Bounds, Context, ElementInputHandler, EntityInputHandler, FocusHandle, KeyDownEvent, Pixels, Point, Role,
    UTF16Selection, Window, canvas, div, prelude::*, px, rgb,
};
use std::ops::Range;

pub struct TextField {
    pub text: String,
    label: &'static str,
    focus: FocusHandle,
    /// Text an input method is still composing, in UTF-16 units like every range here.
    marked: Option<Range<usize>>,
}

impl TextField {
    pub fn new(label: &'static str, text: String, cx: &mut App) -> Self {
        Self { text, label, focus: cx.focus_handle().tab_stop(true), marked: None }
    }

    fn end(&self) -> usize {
        self.text.encode_utf16().count()
    }

    /// Replaces the given range, else the composing text, else inserts at the end. Returns the start.
    fn insert(&mut self, range: Option<Range<usize>>, new: &str) -> usize {
        let range = range.or(self.marked.take()).unwrap_or(self.end()..self.end());
        let bytes = byte_index(&self.text, range.start)..byte_index(&self.text, range.end.max(range.start));
        self.text.replace_range(bytes, &new.replace(['\n', '\r'], " "));
        range.start.min(self.end())
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        match key.key.as_str() {
            "backspace" if key.modifiers.secondary(cx) => self.text.clear(),
            "backspace" => _ = self.text.pop(),
            "v" if key.modifiers.secondary(cx) => {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    self.replace_text_in_range(None, &text, window, cx);
                }
            }
            _ => return,
        }
        self.marked = None;
        cx.stop_propagation();
        cx.notify();
    }
}

fn byte_index(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (i, c) in text.char_indices() {
        if units >= utf16 {
            return i;
        }
        units += c.len_utf16();
    }
    text.len()
}

impl EntityInputHandler for TextField {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let start = byte_index(&self.text, range.start);
        let end = byte_index(&self.text, range.end);
        self.text.get(start..end).map(Into::into)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        Some(UTF16Selection { range: self.end()..self.end(), reversed: false })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone()
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.marked = None;
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.insert(range, text);
        self.marked = None;
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = self.insert(range, text);
        self.marked = (!text.is_empty()).then(|| start..start + text.encode_utf16().count());
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.end())
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        let (focus, entity) = (self.focus.clone(), cx.entity());
        div()
            .id("text-field")
            .role(Role::TextInput)
            .aria_label(self.label)
            .aria_value(self.text.clone())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .relative()
            .flex()
            .items_center()
            .h(px(30.))
            .px_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(if focused { 0x4c8dff } else { 0x555555 }))
            .bg(rgb(0x161616))
            .overflow_hidden()
            .child(self.text.clone())
            .when(focused, |d| d.child(div().w(px(1.)).h(px(16.)).bg(rgb(0xffffff))))
            .when(self.text.is_empty(), |d| d.child(div().text_color(rgb(0xa8a8a8)).child(self.label)))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        window.handle_input(&focus, ElementInputHandler::new(bounds, entity), cx)
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::byte_index;

    #[test]
    fn utf16_positions_map_to_bytes() {
        assert_eq!(["aệ😀b"; 5].iter().zip([0, 1, 2, 4, 9]).map(|(t, i)| byte_index(t, i)).collect::<Vec<_>>(), [0, 1, 4, 8, 9]);
    }
}
