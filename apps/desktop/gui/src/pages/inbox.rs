use hytte_client::OccurrenceId;
use hytte_client::types::{EventInvite, MarkRead, News, ReceivedInvite};
use hytte_texts::fill;
use jiff::Timestamp;
use rune::{El, col, el, row, text};

use super::{OpenPage, section, soft};
use crate::answers;
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{self, PANEL_RADIUS, Palette, Tones, poster};
use crate::widgets::{DIALOG_WIDTH, Look, button, dialog, enabled, pressable};

const DOT: f32 = 8.0;

pub fn mark_read(s: &mut State) {
    let mut news = s.data.copy.inbox.news.iter();
    if let Some(News { id: until, .. }) = news.find(|news| !news.read) {
        let read = MarkRead { until: *until };
        s.run_once("mark-read", &[], async move |daemon| {
            daemon.api().mark_read(&read).await
        });
    }
}

pub fn columns(s: &State, p: &Palette, open: &OpenPage) -> [El; 2] {
    let texts = &s.phrases.texts.inbox;
    let inbox = &s.data.copy.inbox;
    let projects = inbox
        .project_invites
        .iter()
        .map(|invite| project_invite(s, p, invite));
    let events = inbox
        .event_invites
        .iter()
        .map(|invite| event_invite(s, p, invite));
    let invites: Vec<El> = projects.chain(events).collect();
    let no_invites = invites.is_empty().then(|| soft(p, texts.no_invites));
    let invites = col()
        .w_full()
        .gap(12.0)
        .children(no_invites)
        .children(invites);
    let no_news = inbox.news.is_empty().then(|| soft(p, texts.empty));
    let news = inbox
        .news
        .iter()
        .map(|news| news_row(s, p, news, !open.read_before.contains(&news.id)));
    let news = col().w_full().children(no_news).children(news);
    [
        col().child(section(p, texts.invites, None, invites)),
        col().child(section(p, texts.news, None, news)),
    ]
}

fn project_invite(s: &State, p: &Palette, invite: &ReceivedInvite) -> El {
    col()
        .key(format!("project-invite-{}", invite.id))
        .w_full()
        .gap(24.0)
        .padding(20.0)
        .radius(PANEL_RADIUS)
        .fill(p.raised)
        .child(
            text(invitation(s, invite))
                .font(poster(30.0))
                .color(p.ink)
                .wrap(),
        )
        .child(project_answers(s, p, invite))
}

pub fn prompt(scene: &Scene, height: f32) -> Option<El> {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let invite = s.asking_invite()?;
    Some(dialog(
        p,
        &invitation(s, invite),
        (DIALOG_WIDTH, height),
        |s| s.invites_postponed = true,
        project_answers(s, p, invite),
    ))
}

fn invitation(s: &State, invite: &ReceivedInvite) -> String {
    s.phrases
        .invitation(&invite.project_name, invite.invited_by.as_ref())
}

fn project_answers(s: &State, p: &Palette, invite: &ReceivedInvite) -> El {
    let id = invite.id;
    let texts = &s.phrases.texts.invites;
    let key = id.to_string();
    let is_free = !s.is_running(&key);
    let answer = |label: &'static str, look, accepts: bool| {
        let key = key.clone();
        let button = button(p, &format!("{label}-{id}"), label, look).grow(1.0);
        enabled(button, is_free).on_press(move |s: &mut State| {
            s.run_once(&key, &[], async move |daemon| {
                if accepts {
                    daemon.api().accept_project_invite(id).await
                } else {
                    daemon.api().decline_project_invite(id).await
                }
            });
        })
    };
    row()
        .w_full()
        .gap(12.0)
        .child(answer(texts.decline, Look::Quiet, false))
        .child(answer(texts.accept, Look::Primary, true))
}

fn event_invite(s: &State, p: &Palette, invite: &EventInvite) -> El {
    let texts = &s.phrases.texts.inbox;
    let source = s.data.copy.source(invite.event_id);
    let tones = source.map_or(
        Tones {
            slab: p.raised,
            ink: p.ink,
            soft: p.soft,
            bar: p.faint,
        },
        |source| Tones::new(p, &source.calendar),
    );
    let invited = invite.invited_by.as_ref().map_or_else(
        || texts.invited_plain.to_owned(),
        |name| fill(texts.invited, &[("name", name)]),
    );
    let small = |content: String| {
        text(content)
            .font(theme::SMALL_STRONG)
            .color(tones.soft)
            .wrap()
    };
    let next_date = || invite.schedule.next_occurrence(s.today()).date;
    let event = OccurrenceId {
        event: invite.event_id,
        date: invite.date.unwrap_or_else(next_date),
    };
    let title = pressable(
        el().key(format!("open-{event}")),
        "link",
        invite.title.as_str(),
    )
    .child(
        text(invite.title.as_str())
            .font(poster(36.0))
            .color(tones.ink)
            .wrap(),
    )
    .on_press(move |s: &mut State| s.show_event(event));
    let next = s.phrases.next_date(&invite.schedule, s.today(), &s.zone);
    let repeat = invite.schedule.repeat();
    col()
        .key(format!("invite-{event}"))
        .w_full()
        .items_start()
        .padding(20.0)
        .radius(PANEL_RADIUS)
        .fill(tones.slab)
        .child(small(invited))
        .child(title)
        .child(
            text(next)
                .font(theme::BODY_STRONG)
                .color(tones.ink)
                .wrap()
                .mt(4.0),
        )
        .children(repeat.map(|repeat| small(s.phrases.repeat(repeat))))
        .child(answers::buttons(
            s,
            p,
            &tones,
            invite.event_id,
            invite.date,
            None,
        ))
}

fn news_row(s: &State, p: &Palette, news: &News, is_new: bool) -> El {
    let described = s.phrases.news(news, s.today(), &s.zone);
    let created = Timestamp::from_second(news.created_at).unwrap_or_default();
    let day = s.phrases.dates.short_day(s.zone.local(created).date());
    let (dot, label) = if is_new {
        (p.accent, s.phrases.texts.inbox.unread)
    } else {
        (p.accent.alpha(0.0), "")
    };
    let mark = el()
        .size(DOT, DOT)
        .radius(DOT / 2.0)
        .fill(dot)
        .mt(DOT)
        .label(label);
    let detail = described
        .detail
        .as_deref()
        .map(|detail| text(detail).font(theme::SMALL).color(p.soft).wrap());
    let title = text(described.title.as_str())
        .font(theme::BODY_STRONG)
        .color(p.ink)
        .wrap();
    let content = row()
        .key(format!("news-{}", news.id))
        .w_full()
        .gap(12.0)
        .px(12.0)
        .py(10.0)
        .radius(16.0)
        .child(mark)
        .child(col().grow(1.0).w(0.0).child(title).children(detail))
        .child(text(day).font(theme::SMALL).color(p.faint));
    match described.occurrence {
        Some(id) => pressable(content, "link", described.title)
            .hover_fill(p.hover)
            .on_press(move |s: &mut State| s.show_event(id)),
        None => content,
    }
}
