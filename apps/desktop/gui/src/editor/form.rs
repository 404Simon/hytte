use hytte_client::core::{Date, Repeat, RepeatEnd, Rule};
use hytte_client::types::{Audience, Calendar, Member, ProjectKind, UserId};
use hytte_client::{Project, Scope};
use hytte_texts::fill;
use rune::{El, TextEdit, col, el, row, text, text_input};

use super::time_input::TimeInput;
use super::{
    Editor, EndKind, TITLE, add_guest, change, choose_calendar, current, end_of, save, submit,
};
use crate::icons::Icon;
use crate::popup::{Choice, Popup};
use crate::shell::Scene;
use crate::state::State;
use crate::theme::{self, CONTROL, Palette, Tones, poster};
use crate::widgets::{
    DIALOG_PADDING, Look, button, choice, dialog, enabled, error_text, field, labelled, notes,
    pressable, round_button, select, toggle,
};

const NARROW: f32 = 448.0;
const WIDE: f32 = 896.0;
const COLUMN_GAP: f32 = 40.0;
const GAP: f32 = 20.0;
const TWO_COLUMNS_FROM: f32 = 1000.0;
const TIME: f32 = 84.0;
const MOST_SUGGESTIONS: usize = 4;
const RULES: [&str; 5] = [
    "FREQ=DAILY",
    "FREQ=WEEKLY",
    "FREQ=WEEKLY;INTERVAL=2",
    "FREQ=MONTHLY",
    "FREQ=YEARLY",
];

pub fn view(scene: &Scene, editor: &Editor, (window, height): (f32, f32)) -> El {
    let Scene {
        state: s,
        palette: p,
        ..
    } = scene;
    let texts = &s.phrases.texts.editor;
    let title = if editor.before.is_some() {
        texts.change
    } else {
        texts.create
    };
    let is_wide = window >= TWO_COLUMNS_FROM && !editor.choosing;
    let width = if is_wide { WIDE } else { NARROW };
    let content = if editor.choosing {
        scopes(s, p, editor)
    } else {
        form(s, p, editor, is_wide)
    };
    dialog(p, title, (width, height), |s| s.dialog = None, content)
}

fn form(s: &State, p: &Palette, editor: &Editor, is_wide: bool) -> El {
    let texts = s.phrases.texts;
    let project = editor.project(s);
    let what = col()
        .gap(GAP)
        .child(calendars(s, p, editor))
        .child(times(s, p, editor))
        .child(repeats(s, p, editor));
    let shared = project
        .as_ref()
        .filter(|project| project.details.kind != ProjectKind::Personal);
    let invites = project
        .as_ref()
        .is_some_and(|project| editor.invites_by_email(project));
    let details = col()
        .gap(GAP)
        .child(labelled(
            p,
            texts.editor.location,
            field(p, &editor.location, "location", texts.editor.location)
                .on_edit_opt(|s| Some(&mut current(s)?.location))
                .on_submit(submit),
        ))
        .child(labelled(
            p,
            texts.editor.description,
            notes(
                p,
                &editor.description,
                "description",
                texts.editor.description,
                |s| Some(&mut current(s)?.description),
            ),
        ))
        .children(shared.and_then(|project| audience(s, p, editor, project)))
        .children(invites.then(|| guests(s, p, editor)));
    let fields = if is_wide {
        let column = (WIDE - DIALOG_PADDING * 2.0 - COLUMN_GAP) / 2.0;
        row()
            .gap(COLUMN_GAP)
            .child(what.w(column))
            .child(details.w(column))
    } else {
        col()
            .w_full()
            .gap(GAP)
            .child(what.w_full())
            .child(details.w_full())
    };
    let confirm = if editor.before.is_some() {
        texts.common.save
    } else {
        texts.editor.add
    };
    let buttons = row()
        .w_full()
        .gap(12.0)
        .child(
            button(p, "cancel", texts.common.cancel, Look::Quiet)
                .grow(1.0)
                .on_press(|s: &mut State| s.dialog = None),
        )
        .child(
            enabled(
                button(p, "save", confirm, Look::Primary).grow(1.0),
                !editor.action.is_running(),
            )
            .on_press(submit),
        );
    let error = editor.action.error.as_deref();
    col()
        .w_full()
        .gap(GAP)
        .child(title(s, p, editor))
        .child(fields)
        .children(error.map(|error| error_text(p, error).key("error")))
        .child(
            buttons
                .key("buttons")
                .fill(p.popup)
                .pt(8.0)
                .pb(DIALOG_PADDING)
                .mb(-DIALOG_PADDING)
                .sticky_bottom(0.0),
        )
}

fn title(s: &State, p: &Palette, editor: &Editor) -> El {
    let texts = &s.phrases.texts.editor;
    let lens: for<'a> fn(&'a mut State) -> Option<&'a mut TextEdit> =
        |s| Some(&mut current(s)?.title);
    if editor.before.is_some() {
        let input = field(p, &editor.title, TITLE, texts.title)
            .on_edit_opt(lens)
            .on_submit(submit);
        return labelled(p, texts.title, input);
    }
    let draft = &editor.draft;
    let hint = if editor.when.is_some() {
        let day = s.phrases.dates.long_day(draft.start.date());
        let time = (!draft.all_day).then(|| s.phrases.dates.time(draft.start));
        let parts = [Some(draft.title.clone()), Some(day), time];
        let parts: Vec<_> = parts.into_iter().flatten().collect();
        parts.join(" · ")
    } else {
        texts.hint.to_owned()
    };
    let input = text_input(&editor.title, poster(36.0))
        .key(TITLE)
        .label(texts.title)
        .placeholder(texts.example, p.faint)
        .color(p.ink)
        .caret(p.ink, p.accent.alpha(0.35))
        .single_line()
        .w_full()
        .h(44.0)
        .on_edit_opt(lens)
        .on_submit(submit);
    col()
        .w_full()
        .gap(4.0)
        .child(input)
        .child(text(hint).font(theme::BODY).color(p.soft))
}

fn calendars(s: &State, p: &Palette, editor: &Editor) -> El {
    let label = s.phrases.texts.editor.calendar;
    let projects = editor.projects(s);
    let options = projects.iter().flat_map(|project| {
        let name = s.phrases.project_name(project);
        let calendars = project.calendars.iter();
        calendars.map(move |calendar| calendar_option(p, editor, calendar).help(name))
    });
    let options = row().w_full().gap(8.0).flex_wrap().children(options);
    labelled(p, label, options.role("radiogroup").label(label))
}

fn calendar_option(p: &Palette, editor: &Editor, calendar: &Calendar) -> El {
    let id = calendar.id;
    let tones = Tones::new(p, calendar);
    let is_chosen = editor.draft.calendar == id;
    let (fill, hover, ink) = if is_chosen {
        (tones.slab, tones.slab, tones.ink)
    } else {
        (p.hover, p.lifted, p.ink)
    };
    pressable(
        row().key(format!("in-{id}")),
        "radio",
        calendar.name.as_str(),
    )
    .checked(is_chosen)
    .h(CONTROL)
    .max_w_frac(1.0)
    .px(16.0)
    .gap(8.0)
    .items_center()
    .radius(CONTROL / 2.0)
    .fill(fill)
    .hover_fill(hover)
    .child(el().size(12.0, 12.0).radius(4.0).fill(tones.bar))
    .child(
        text(calendar.name.as_str())
            .font(theme::BODY_STRONG)
            .color(ink)
            .truncate(),
    )
    .on_press(move |s: &mut State| choose_calendar(s, id))
}

fn line(p: &Palette, label: &str, control: El) -> El {
    row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(12.0)
        .child(text(label).font(theme::BODY_STRONG).color(p.ink))
        .child(control)
}

fn times(s: &State, p: &Palette, editor: &Editor) -> El {
    let texts = s.phrases.texts;
    let draft = &editor.draft;
    let all_day = draft.all_day;
    let starts = day_button(s, p, "start-day", texts.editor.starts, draft.start.date()).on_press(
        |s: &mut State| {
            let Some(day) = current(s).map(|editor| editor.draft.start.date()) else {
                return;
            };
            s.popup = Some(Popup::days("start-day", day, |s, day| {
                change(s, |draft| {
                    draft.move_to(day.to_datetime(draft.start.time()));
                });
            }));
        },
    );
    let ends = day_button(s, p, "end-day", texts.editor.ends, draft.end.date()).on_press(
        |s: &mut State| {
            let Some(day) = current(s).map(|editor| editor.draft.end.date()) else {
                return;
            };
            s.popup = Some(Popup::days("end-day", day, |s, day| {
                change(s, |draft| draft.end = day.to_datetime(draft.end.time()));
            }));
        },
    );
    let time = |key, label, input: &TimeInput, lens: fn(&mut Editor) -> &mut TimeInput| {
        (!all_day).then(|| {
            field(p, &input.edit, key, label)
                .w(TIME)
                .h(theme::FIELD)
                .font(theme::tabular(theme::BODY_STRONG))
                .on_edit_opt(move |s: &mut State| Some(&mut lens(current(s)?).edit))
                .select_all_on_focus(true)
                .on_focus_change(|s: &mut State, focused, _| {
                    if !focused {
                        tidy_times(s);
                    }
                })
                .on_submit(submit)
        })
    };
    let start_time = time(
        "start-time",
        texts.editor.start_time,
        &editor.starts,
        |editor| &mut editor.starts,
    );
    let end_time = time("end-time", texts.editor.end_time, &editor.ends, |editor| {
        &mut editor.ends
    });
    let moment = |day: El, time: Option<El>| row().gap(8.0).child(day).children(time);
    col()
        .w_full()
        .gap(8.0)
        .child(
            toggle(p, "all-day-event", texts.calendar.all_day, all_day)
                .on_press(|s: &mut State| change(s, |draft| draft.all_day = !draft.all_day)),
        )
        .child(line(p, texts.editor.starts, moment(starts, start_time)))
        .child(line(p, texts.editor.ends, moment(ends, end_time)))
}

fn tidy_times(s: &mut State) {
    let phrases = s.phrases;
    if let Some(editor) = current(s)
        && editor.starts.is_valid()
        && editor.ends.is_valid()
    {
        editor.show_times(&phrases);
    }
}

fn day_button(s: &State, p: &Palette, key: &str, label: &str, day: Date) -> El {
    let shown = s.phrases.dates.short_day(day);
    select(p, key, &format!("{label}: {shown}"), &shown)
}

fn repeats(s: &State, p: &Palette, editor: &Editor) -> El {
    let texts = &s.phrases.texts.editor;
    let repeat = editor.draft.repeat.as_ref();
    let shown = rule_text(s, repeat.map(|repeat| &repeat.rule));
    let rule = select(p, "repeats", &format!("{}: {shown}", texts.repeats), &shown)
        .on_press(|s: &mut State| s.popup = Some(Popup::choices("repeats", rule_choices(s))));
    col()
        .w_full()
        .gap(8.0)
        .child(line(p, texts.repeats, rule))
        .children(repeat.map(|repeat| repeat_end(s, p, editor, repeat.end)))
}

fn rule_text(s: &State, rule: Option<&Rule>) -> String {
    rule.map_or_else(
        || s.phrases.texts.editor.repeats_never.to_owned(),
        |rule| {
            s.phrases.repeat(&Repeat {
                rule: rule.clone(),
                end: RepeatEnd::Never,
            })
        },
    )
}

fn rule_choices(s: &mut State) -> Vec<Choice> {
    let chosen = current(s).and_then(|editor| Some(editor.draft.repeat.as_ref()?.rule.clone()));
    let mut rules: Vec<Rule> = RULES.iter().filter_map(|rule| rule.parse().ok()).collect();
    if let Some(rule) = &chosen
        && !rules.contains(rule)
    {
        rules.push(rule.clone());
    }
    let rules = std::iter::once(None).chain(rules.into_iter().map(Some));
    rules
        .map(|rule| {
            let label = rule_text(s, rule.as_ref());
            Choice::new(label, rule == chosen, move |s| {
                let rule = rule.clone();
                change(s, |draft| {
                    let end = draft.repeat.as_ref().map(|repeat| repeat.end);
                    let end = end.unwrap_or(RepeatEnd::Never);
                    draft.repeat = rule.map(|rule| Repeat { rule, end });
                });
            })
        })
        .collect()
}

fn repeat_end(s: &State, p: &Palette, editor: &Editor, end: RepeatEnd) -> El {
    let texts = &s.phrases.texts.editor;
    let kinds = [
        (EndKind::Never, texts.repeat_end.never),
        (EndKind::Until, texts.repeat_end.until),
        (EndKind::Count, texts.repeat_end.count),
    ];
    let chosen = EndKind::from(end);
    let shown = kinds.iter().find(|(kind, _)| *kind == chosen);
    let shown = shown.map_or("", |(_, label)| label);
    let kind = select(
        p,
        "repeat-end",
        &format!("{}: {shown}", texts.repeat_ends),
        shown,
    )
    .on_press(move |s: &mut State| {
        let choices = kinds.map(|(kind, label)| {
            Choice::new(label, kind == chosen, move |s| {
                change(s, |draft| set_end(draft, |first| end_of(kind, first)));
            })
        });
        s.popup = Some(Popup::choices("repeat-end", choices.into()));
    });
    let detail = match end {
        RepeatEnd::Never => None,
        RepeatEnd::Until { date } => {
            let day = day_button(s, p, "last-day", texts.last_day, date).on_press(
                move |s: &mut State| {
                    s.popup = Some(Popup::days("last-day", date, |s, date| {
                        change(s, |draft| set_end(draft, |_| RepeatEnd::Until { date }));
                    }));
                },
            );
            Some(line(p, texts.last_day, day))
        }
        RepeatEnd::Count { .. } => {
            let count = field(p, &editor.count, "count", texts.how_often)
                .w(TIME)
                .h(theme::FIELD)
                .on_edit_opt(|s| Some(&mut current(s)?.count))
                .on_submit(submit);
            Some(line(p, texts.how_often, count))
        }
    };
    col()
        .w_full()
        .gap(8.0)
        .child(line(p, texts.repeat_ends, kind))
        .children(detail)
}

fn set_end(draft: &mut hytte_client::Draft, end: impl FnOnce(Date) -> RepeatEnd) {
    let first = draft.start.date();
    if let Some(repeat) = &mut draft.repeat {
        repeat.end = end(first);
    }
}

fn audience(s: &State, p: &Palette, editor: &Editor, project: &Project) -> Option<El> {
    let texts = &s.phrases.texts.editor;
    let members = s.members.get(&project.id())?;
    if members.len() < 2 {
        return None;
    }
    let chosen = match &editor.draft.audience {
        Audience::Everyone => None,
        Audience::Chosen(chosen) => Some(chosen),
    };
    let everyone: Vec<UserId> = members.iter().map(|member| member.id).collect();
    let kinds = choice(
        p,
        "audience",
        texts.audience,
        &[
            (texts.audiences.everyone, chosen.is_none()),
            (texts.audiences.chosen, chosen.is_some()),
        ],
        move |s, index| {
            let audience = match index {
                0 => Audience::Everyone,
                _ => Audience::Chosen(everyone.clone()),
            };
            change(s, |draft| draft.audience = audience);
        },
    );
    let people = chosen.map(|chosen| {
        let people = members.iter().map(|member| invited(p, member, chosen));
        col().w_full().children(people)
    });
    let content = col().w_full().gap(8.0).child(kinds).children(people);
    Some(labelled(p, texts.audience, content).key("audience"))
}

fn invited(p: &Palette, member: &Member, chosen: &[UserId]) -> El {
    let id = member.id;
    let is_invited = chosen.contains(&id);
    toggle(p, &format!("invite-{id}"), &member.name, is_invited).on_press(move |s: &mut State| {
        change(s, |draft| {
            if let Audience::Chosen(chosen) = &mut draft.audience {
                if is_invited {
                    chosen.retain(|other| *other != id);
                } else {
                    chosen.push(id);
                }
            }
        });
    })
}

fn guests(s: &State, p: &Palette, editor: &Editor) -> El {
    let texts = &s.phrases.texts.editor;
    let draft = &editor.draft;
    let input = field(p, &editor.guest, "guest", texts.guests)
        .placeholder(texts.guest_example, p.faint)
        .grow(1.0)
        .w(0.0)
        .on_edit_opt(|s| Some(&mut current(s)?.guest))
        .on_submit(|s: &mut State, _| add_guest(s));
    let add =
        round_button(p, "add-guest", Icon::Plus, texts.add_guest, p.hover).on_press(add_guest);
    let typed = editor.guest.text.trim().to_lowercase();
    let known = s.data.copy.known_guests();
    let suggestions = known
        .iter()
        .map(|email| email.as_str())
        .filter(|email| !typed.is_empty() && email.contains(&typed))
        .filter(|email| !draft.guests.iter().any(|guest| guest == email))
        .take(MOST_SUGGESTIONS)
        .map(|email| suggestion(p, email));
    let invited = draft.guests.iter().map(|email| {
        let label = fill(texts.remove_guest, &[("email", email)]);
        let removed = email.clone();
        let clear = p.popup.alpha(0.0);
        let remove = round_button(p, &format!("remove-{email}"), Icon::Close, &label, clear)
            .on_press(move |s: &mut State| {
                let removed = removed.clone();
                change(s, |draft| draft.guests.retain(|guest| *guest != removed));
            });
        line(p, email, remove).key(format!("guest-{email}"))
    });
    let content = col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .items_center()
                .child(input)
                .child(add),
        )
        .children(suggestions)
        .children(invited)
        .child(
            text(texts.guest_hint)
                .font(theme::SMALL)
                .color(p.soft)
                .wrap()
                .key("guest-hint"),
        )
        .child(
            toggle(p, "video-call", texts.video_call, draft.video_call)
                .on_press(|s: &mut State| change(s, |draft| draft.video_call = !draft.video_call)),
        );
    labelled(p, texts.guests, content).key("guests")
}

fn suggestion(p: &Palette, email: &str) -> El {
    let known = email.to_owned();
    pressable(el().key(format!("known-{email}")), "option", email)
        .w_full()
        .h(CONTROL)
        .px(16.0)
        .justify_center()
        .radius(12.0)
        .fill(p.raised)
        .hover_fill(p.hover)
        .child(text(email).font(theme::BODY).color(p.ink).truncate())
        .on_press(move |s: &mut State| {
            if let Some(editor) = current(s) {
                editor.guest = TextEdit::new(known.as_str());
            }
            add_guest(s);
        })
}

fn scopes(s: &State, p: &Palette, editor: &Editor) -> El {
    let texts = s.phrases.texts;
    let scopes = super::finished(s).zip(editor.before.as_ref());
    let scopes = scopes.map_or_else(Vec::new, |(draft, occurrence)| {
        occurrence.scopes_for(&editor.initial, &draft)
    });
    let error = editor.action.error.as_deref();
    col()
        .w_full()
        .gap(16.0)
        .child(
            text(texts.editor.which_ones)
                .font(theme::BODY)
                .color(p.soft)
                .wrap(),
        )
        .child(scope_buttons(
            s,
            p,
            &scopes,
            !editor.action.is_running(),
            save,
        ))
        .children(error.map(|error| error_text(p, error)))
        .child(
            button(p, "form-back", texts.common.back, Look::Quiet).on_press(|s: &mut State| {
                if let Some(editor) = current(s) {
                    editor.choosing = false;
                }
            }),
        )
}

pub fn scope_buttons(
    s: &State,
    p: &Palette,
    scopes: &[Scope],
    is_enabled: bool,
    choose: fn(&mut State, Scope),
) -> El {
    let texts = &s.phrases.texts.event.scopes;
    let buttons = scopes.iter().map(|scope| {
        let scope = *scope;
        let label = match scope {
            Scope::This => texts.this,
            Scope::Following => texts.following,
            Scope::All => texts.all,
        };
        enabled(
            button(p, &format!("scope-{scope:?}"), label, Look::Quiet),
            is_enabled,
        )
        .on_press(move |s: &mut State| choose(s, scope))
    });
    col().w_full().gap(8.0).children(buttons)
}
