use hytte_client::Occurrence;
use hytte_client::types::{Answer, Call, CallKind, Extras, Member};
use hytte_texts::fill;
use rune::{El, ScrollSpec, Span, Tx, col, el, rich, row, text};

use crate::delete;
use crate::editor::start_changing;
use crate::icons::Icon;
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{self, PANEL_RADIUS, Palette, Tones, poster};
use crate::widgets::{Look, backdrop, button, icon_row, pressable, round_button, shadow};

pub const DOCKED: f32 = 368.0;
const COVERING: f32 = 400.0;
const MARGIN: f32 = 12.0;
const COVERING_RADIUS: f32 = 20.0;
const FADE: f32 = 480.0;
const AVATAR: f32 = 32.0;

pub fn view(scene: &Scene, opened: &Occurrence, height: f32) -> El {
    sheet(scene, opened, DOCKED, height).clip_rounded(PANEL_RADIUS)
}

pub fn covering(scene: &Scene, opened: &Occurrence, height: f32) -> El {
    let sheet = sheet(scene, opened, COVERING, height - MARGIN * 2.0);
    backdrop(&scene.palette).key("sheet-backdrop").child(
        el().pin(None, Some(MARGIN), Some(MARGIN), None)
            .radius(COVERING_RADIUS)
            .box_shadow(shadow())
            .modal(true, |s: &mut State| s.close_event())
            .child(sheet.clip_rounded(COVERING_RADIUS)),
    )
}

fn sheet(scene: &Scene, opened: &Occurrence, width: f32, height: f32) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let tones = Tones::new(p, &opened.source.calendar);
    let texts = s.phrases.texts;
    let title = s.phrases.title(opened);
    let action = |key, icon, label| round_button(p, key, icon, label, p.panel.alpha(0.45));
    let close = action("close-event", Icon::Close, texts.common.close)
        .on_press(|s: &mut State| s.close_event());
    let change = opened.source.is_editable().then(|| {
        row()
            .gap(8.0)
            .child(action("edit", Icon::Edit, texts.event.edit).on_press(start_changing))
            .child(action("delete", Icon::Trash, texts.event.delete).on_press(delete::ask))
    });
    let when = text(s.phrases.when(opened))
        .font(theme::tabular(theme::BODY_STRONG))
        .color(p.ink)
        .wrap();
    let details = col()
        .w_full()
        .px(24.0)
        .pt(24.0)
        .pb(40.0)
        .child(
            text(title)
                .role("heading")
                .font(poster(60.0))
                .color(p.ink)
                .wrap(),
        )
        .child(when.mt(12.0))
        .children(opened.extras().and_then(|extras| join(s, p, extras)))
        .children(answers(s, p, &tones, opened))
        .children(guests(s, p, &tones, opened))
        .child(rows(s, p, opened).key("rows").mt(28.0));
    el().role("dialog")
        .label(title)
        .size(width, height)
        .fill(p.panel)
        .child(
            el().absolute(0.0, 0.0)
                .size(width, FADE)
                .gradient(tones.slab, p.panel),
        )
        .child(
            col()
                .key(format!("event-{}", opened.id()))
                .size(width, height)
                .scroll(ScrollSpec::default())
                .child(
                    row()
                        .w_full()
                        .padding(14.0)
                        .justify_between()
                        .child(close)
                        .children(change),
                )
                .child(details),
        )
}

fn join(s: &State, p: &Palette, extras: &Extras) -> Option<El> {
    let call = extras
        .calls
        .iter()
        .find(|call| call.kind == CallKind::Video)?;
    let url = call.url.clone();
    let join = button(p, "join", s.phrases.texts.event.join, Look::Primary)
        .on_press(move |s: &mut State, tx: &mut Tx| open_link(s, &url, tx));
    Some(
        col()
            .key("call")
            .w_full()
            .mt(24.0)
            .gap(4.0)
            .child(join)
            .children(code(s, p, call)),
    )
}

fn code(s: &State, p: &Palette, call: &Call) -> Option<El> {
    let code = call.code.as_deref()?;
    let label = fill(s.phrases.texts.event.code, &[("code", code)]);
    Some(text(label).font(theme::SMALL).color(p.soft))
}

fn open_link(s: &mut State, url: &str, tx: &mut Tx) {
    if tx.open_url(url).is_err() {
        s.toast(s.phrases.texts.errors.unexpected.to_owned(), tx);
    }
}

fn members_of<'a>(s: &'a State, opened: &Occurrence) -> &'a [Member] {
    let members = s.members.get(&opened.source.project.id());
    members.map_or(&[], Vec::as_slice)
}

fn answers(s: &State, p: &Palette, tones: &Tones, opened: &Occurrence) -> Option<El> {
    let user = s.data.user()?.id;
    let asked = opened.asked_members(members_of(s, opened));
    if !asked.iter().any(|member| member.id == user) {
        return None;
    }
    let current = opened.answer_of(user);
    let texts = &s.phrases.texts.event.answers;
    let choices = [
        (Answer::Yes, texts.yes),
        (Answer::Maybe, texts.maybe),
        (Answer::No, texts.no),
    ];
    let buttons = choices.map(|(answer, label)| {
        let is_given = current == Some(answer);
        let (fill, hover, ink) = if is_given {
            (tones.ink, tones.ink, tones.slab)
        } else {
            (p.panel.alpha(0.55), p.panel.alpha(0.75), p.ink)
        };
        pressable(el().key(format!("answer-{answer}")), "radio", label)
            .checked(is_given)
            .h(44.0)
            .grow(1.0)
            .center()
            .radius(22.0)
            .fill(fill)
            .hover_fill(hover)
            .press_scale(0.97)
            .child(text(label).font(theme::BODY_BOLD).color(ink))
            .on_press(move |s: &mut State| give(s, answer))
    });
    Some(
        row()
            .key("answers")
            .w_full()
            .mt(24.0)
            .gap(8.0)
            .children(buttons),
    )
}

fn give(s: &mut State, answer: Answer) {
    let Some(opened) = &s.opened else {
        return;
    };
    let (event, date) = (opened.id().event, opened.answered_date());
    s.link().run(
        async move |daemon| daemon.api().answer(event, date, answer).await,
        |s, answered, tx| {
            if let Err(error) = answered {
                s.report(&error, &[], tx);
            }
        },
    );
}

struct Person<'a> {
    name: &'a str,
    answer: Option<Answer>,
    notes: Vec<String>,
}

fn people<'a>(s: &'a State, opened: &'a Occurrence) -> Vec<Person<'a>> {
    let texts = &s.phrases.texts.event;
    let members = members_of(s, opened);
    let asked = if members.len() > 1 {
        opened.asked_members(members)
    } else {
        Vec::new()
    };
    let members = asked.into_iter().map(|member| Person {
        name: &member.name,
        answer: opened.answer_of(member.id),
        notes: Vec::new(),
    });
    let guests = opened.extras().map_or(&[][..], |extras| &extras.guests);
    let guests = guests.iter().map(|guest| {
        let companions = (guest.companions > 0).then(|| {
            fill(
                texts.companions,
                &[("count", &guest.companions.to_string())],
            )
        });
        let notes = [
            guest.optional.then(|| texts.optional.to_owned()),
            companions,
            Some(guest.comment.clone()).filter(|comment| !comment.is_empty()),
        ];
        Person {
            name: guest.name.as_deref().unwrap_or(&guest.email),
            answer: guest.answer,
            notes: notes.into_iter().flatten().collect(),
        }
    });
    members.chain(guests).collect()
}

fn guests(s: &State, p: &Palette, tones: &Tones, opened: &Occurrence) -> Option<El> {
    let people = people(s, opened);
    if people.is_empty() {
        return None;
    }
    let texts = &s.phrases.texts.event;
    let rows = people.iter().map(|person| {
        let answered = match person.answer {
            Some(Answer::Yes) => texts.answered.yes,
            Some(Answer::Maybe) => texts.answered.maybe,
            Some(Answer::No) => texts.answered.no,
            None => texts.answered.none,
        };
        let initial: String = person.name.chars().take(1).collect();
        let notes = (!person.notes.is_empty()).then(|| {
            text(person.notes.join(" · "))
                .font(theme::SMALL)
                .color(p.soft)
                .wrap()
        });
        row()
            .w_full()
            .gap(12.0)
            .items_center()
            .child(
                el().size(AVATAR, AVATAR)
                    .center()
                    .radius(AVATAR / 2.0)
                    .fill(tones.slab)
                    .child(
                        text(initial.to_uppercase())
                            .font(poster(18.0))
                            .color(tones.ink),
                    ),
            )
            .child(
                col()
                    .grow(1.0)
                    .w(0.0)
                    .child(
                        text(person.name)
                            .font(theme::BODY_STRONG)
                            .color(p.ink)
                            .truncate(),
                    )
                    .children(notes),
            )
            .child(text(answered).font(theme::SMALL_STRONG).color(p.soft))
    });
    Some(
        col()
            .key("guests")
            .w_full()
            .mt(28.0)
            .gap(10.0)
            .child(text(texts.guests).font(theme::SMALL_BOLD).color(p.soft))
            .children(rows),
    )
}

fn rows(s: &State, p: &Palette, opened: &Occurrence) -> El {
    let plain = |content: &str| {
        text(content.to_owned())
            .font(theme::BODY)
            .color(p.ink)
            .wrap()
    };
    let repeat = opened.source.event.data.schedule.repeat();
    let calendar = col().child(plain(&opened.source.calendar.name)).child(
        text(s.phrases.project_name(&opened.source.project))
            .font(theme::SMALL)
            .color(p.soft),
    );
    let written = |icon, content: &str| {
        (!content.is_empty()).then(|| icon_row(p, icon, linked_text(p, content)))
    };
    let wording = &opened.wording;
    let mut rows: Vec<El> = Vec::new();
    rows.extend(written(Icon::Place, &wording.location));
    rows.extend(repeat.map(|repeat| icon_row(p, Icon::Repeat, plain(&s.phrases.repeat(repeat)))));
    rows.push(icon_row(p, Icon::Calendar, calendar));
    rows.extend(written(Icon::Text, &wording.description));
    if let Some(extras) = opened.extras() {
        rows.extend(extra_rows(s, p, extras));
    }
    col().w_full().gap(16.0).children(rows)
}

fn extra_rows(s: &State, p: &Palette, extras: &Extras) -> Vec<El> {
    let texts = &s.phrases.texts.event;
    let plain = |icon, content: String| {
        let content = text(content).font(theme::BODY).color(p.ink).wrap();
        icon_row(p, icon, content)
    };
    let named = |template, name: &Option<String>| {
        let name = name.as_deref()?;
        Some(plain(Icon::Person, fill(template, &[("name", name)])))
    };
    let mut rows = Vec::new();
    if extras.call_requested {
        rows.push(plain(Icon::Video, texts.call_requested.to_owned()));
    }
    if !extras.rooms.is_empty() {
        rows.push(plain(Icon::Room, extras.rooms.join("\n")));
    }
    for call in &extras.calls {
        let label = match call.kind {
            CallKind::Video => continue,
            CallKind::More => texts.more_calls,
            CallKind::Phone => call.label.as_deref().unwrap_or(&call.url),
        };
        let content = col()
            .child(link(p, label, &call.url))
            .children(code(s, p, call));
        rows.push(icon_row(p, Icon::Phone, content));
    }
    for attachment in &extras.attachments {
        let label = match attachment.title.as_str() {
            "" => attachment.url.as_str(),
            title => title,
        };
        rows.push(icon_row(
            p,
            Icon::Attachment,
            link(p, label, &attachment.url),
        ));
    }
    rows.extend(named(texts.organizer, &extras.organizer));
    rows.extend(named(texts.creator, &extras.creator));
    if extras.private {
        rows.push(plain(Icon::Lock, texts.private.to_owned()));
    }
    if extras.free {
        rows.push(plain(Icon::Free, texts.free.to_owned()));
    }
    if let Some(url) = &extras.url {
        rows.push(icon_row(p, Icon::Link, link(p, texts.open_in_google, url)));
    }
    rows
}

fn link(p: &Palette, label: &str, url: &str) -> El {
    linked(p, label, vec![(0..label.len(), url.to_owned())])
}

fn linked_text(p: &Palette, content: &str) -> El {
    linked(p, content, links_in(content))
}

fn linked(p: &Palette, content: &str, links: Vec<(std::ops::Range<usize>, String)>) -> El {
    let spans = links
        .iter()
        .map(|(range, _)| Span::new(range.start, range.end).underline(p.ink))
        .collect();
    links
        .into_iter()
        .fold(rich(content.to_owned(), spans), |content, (range, url)| {
            content.link(rune::Link::new(range, url))
        })
        .font(theme::BODY)
        .color(p.ink)
        .on_link(open_link)
}

fn links_in(content: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let is_end = |letter: char| letter.is_whitespace() || "<>()\"".contains(letter);
    let mut links = Vec::new();
    let mut from = 0;
    while let Some(rest) = content.get(from..)
        && let Some(found) = ["https://", "http://"]
            .iter()
            .filter_map(|scheme| rest.find(scheme))
            .min()
    {
        let start = from + found;
        let word = content.get(start..).unwrap_or_default();
        let word = word.split(is_end).next().unwrap_or_default();
        let url = word.trim_end_matches(['.', ',', ';', ':', '!', '?']);
        links.push((start..start + url.len(), url.to_owned()));
        from = start + word.len();
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_end_before_the_punctuation() {
        let notes = "Menu: https://example.org/menu. Map (http://example.org/map), bring cake";
        let links: Vec<_> = links_in(notes)
            .into_iter()
            .map(|(range, url)| {
                assert_eq!(&notes[range], url);
                url
            })
            .collect();

        assert_eq!(
            links,
            ["https://example.org/menu", "http://example.org/map"]
        );
    }
}
