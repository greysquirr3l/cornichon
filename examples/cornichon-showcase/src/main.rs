//! cornichon-showcase — the look-and-feel toolkit in one small app.
//!
//! Run with: `cargo run -p cornichon-showcase`
//!
//! A splash screen, then a two-pane chat: a list on the left, bubbles on
//! the right, an editor underneath, toasts, a key sheet, transitions and a
//! border that flows round whichever pane has focus.
//!
//! | Key | Does |
//! | --- | --- |
//! | `Tab` | switch pane |
//! | `↑` `↓` | pick a conversation |
//! | `Enter` / `i` | write; `Enter` sends, `Alt+Enter` adds a line |
//! | `T` | next palette |
//! | `E` | next motion level |
//! | `z` | cozy / compact |
//! | `?` | the key sheet |
//! | `q` / `Esc` | quit |

use std::io::{self, Stdout};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use cornichon::adapters::ratatui::bubble::{Bubble, BubbleRow, Side};
use cornichon::adapters::ratatui::editor::EditorView;
use cornichon::adapters::ratatui::keysheet::KeySheet;
use cornichon::adapters::ratatui::paint::{self, avatar, keycap, mode_pill};
use cornichon::adapters::ratatui::pane::Pane;
use cornichon::adapters::ratatui::rich::styled_rows;
use cornichon::adapters::ratatui::splash::Splash;
use cornichon::adapters::ratatui::toast::ToastView;
use cornichon::adapters::ratatui::transition::{EffectManager, Transition};
use cornichon::domain::rich::parse;
use cornichon::prelude::*;
use cornichon::{ColorDepth, ShortcutsGroup, ShortcutsItem};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::layout::{Constraint, Direction, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{Frame, Terminal, backend::CrosstermBackend};

type Term = Terminal<CrosstermBackend<Stdout>>;

/// A conversation: who, and what was said (`true` = you).
struct Conversation {
    name: &'static str,
    lines: Vec<(bool, String)>,
}

fn conversations() -> Vec<Conversation> {
    let say = |mine: bool, html: &str| (mine, html.to_string());
    vec![
        Conversation {
            name: "Ada Lovelace",
            lines: vec![
                say(
                    false,
                    "<p>The engine can do more than <b>arithmetic</b>.</p>",
                ),
                say(true, "<p>Such as?</p>"),
                say(
                    false,
                    "<p>Music, if you give it the rules. See <a href=\"https://example.com\">my notes</a>.</p>",
                ),
            ],
        },
        Conversation {
            name: "Grace Hopper",
            lines: vec![
                say(false, "<p>Found the bug. It was a <i>literal</i> moth.</p>"),
                say(true, "<p>Tape it in the log book 🐛</p>"),
            ],
        },
        Conversation {
            name: "Release Train",
            lines: vec![
                say(false, "<pre>cargo test --workspace\ntest result: ok</pre>"),
                say(
                    false,
                    "<ul><li>changelog</li><li>tag</li><li>publish</li></ul>",
                ),
            ],
        },
    ]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    List,
    Chat,
    Editor,
}

struct App {
    palette: Palette,
    motion: Motion,
    density: Density,
    depth: ColorDepth,
    clock: Instant,
    last_frame: Instant,
    splash: Option<Instant>,
    focus: Focus,
    selected: usize,
    chats: Vec<Conversation>,
    editor: TextEditor,
    toasts: ToastStack,
    effects: EffectManager<&'static str>,
    cues: Vec<Transition>,
    help: bool,
    quit: bool,
}

impl App {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            palette: VENOM,
            motion: Motion::Full,
            density: Density::Cozy,
            depth: ColorDepth::detect("auto"),
            clock: now,
            last_frame: now,
            splash: Some(now),
            focus: Focus::Chat,
            selected: 0,
            chats: conversations(),
            editor: TextEditor::default(),
            toasts: ToastStack::default(),
            effects: EffectManager::default(),
            cues: Vec::new(),
            help: false,
            quit: false,
        }
    }

    fn key(&mut self, key: KeyEvent) {
        if self.splash.take().is_some() {
            self.cues.push(Transition::Reveal);
            return;
        }
        if self.help {
            self.help = false;
            return;
        }
        if self.focus == Focus::Editor {
            match self.editor.update(key) {
                EditorAction::Submit(text) => {
                    if let Some(chat) = self.chats.get_mut(self.selected) {
                        chat.lines.push((true, format!("<p>{text}</p>")));
                    }
                    self.cues.push(Transition::Flash);
                    self.toasts
                        .push(ToastKind::Success, "Sent", text, Instant::now());
                }
                EditorAction::Cancel => self.focus = Focus::Chat,
                EditorAction::Changed | EditorAction::None => {}
            }
            return;
        }
        let now = Instant::now();
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Tab => {
                self.focus = match self.focus {
                    Focus::List => Focus::Chat,
                    Focus::Chat => Focus::Editor,
                    Focus::Editor => Focus::List,
                };
            }
            KeyCode::Up | KeyCode::Down => {
                let last = self.chats.len().saturating_sub(1);
                self.selected = if key.code == KeyCode::Up {
                    self.selected.saturating_sub(1)
                } else {
                    (self.selected + 1).min(last)
                };
                self.cues.push(Transition::Switch);
            }
            KeyCode::Enter | KeyCode::Char('i') => self.focus = Focus::Editor,
            KeyCode::Char('T') => {
                self.palette = self.palette.next_in(&PALETTES);
                self.cues.push(Transition::Repaint);
                self.toasts.push(
                    ToastKind::Info,
                    format!("Palette · {}", self.palette.name),
                    self.palette.tagline,
                    now,
                );
            }
            KeyCode::Char('E') => {
                self.motion = self.motion.next();
                self.toasts.push(
                    ToastKind::Info,
                    format!("Motion · {}", self.motion.name()),
                    "",
                    now,
                );
            }
            KeyCode::Char('z') => self.density = self.density.toggle(),
            KeyCode::Char('?') => {
                self.help = true;
                self.cues.push(Transition::Open);
            }
            _ => {}
        }
    }

    fn animating(&self) -> bool {
        self.splash.is_some()
            || self.effects.is_running()
            || !self.toasts.is_empty()
            || self.motion.ambient()
    }
}

fn main() -> Result<()> {
    let mut terminal = setup_terminal().context("setting up terminal")?;
    let result = run(&mut terminal);
    restore_terminal(&mut terminal).context("restoring terminal")?;
    result
}

fn run(terminal: &mut Term) -> Result<()> {
    let mut app = App::new();
    while !app.quit {
        terminal.draw(|frame| draw(frame, &mut app))?;
        if app
            .splash
            .is_some_and(|opened| opened.elapsed() > Duration::from_millis(2600))
        {
            app.splash = None;
            app.cues.push(Transition::Reveal);
        }
        let wait = if app.animating() {
            Duration::from_millis(33)
        } else {
            Duration::from_secs(1)
        };
        if event::poll(wait)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.key(key);
        }
    }
    Ok(())
}

fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    let now = Instant::now();
    let elapsed = now.saturating_duration_since(app.last_frame);
    app.last_frame = now;
    app.toasts.prune(now);
    let palette = app.palette;
    let t = app.clock.elapsed().as_secs_f32();

    frame.render_widget(
        Block::default().style(Style::default().bg(palette.bg)),
        area,
    );

    if let Some(opened) = app.splash {
        frame.render_widget(
            &Splash::new("cornichon", &palette)
                .tagline("a beautiful, flexible terminal toolkit")
                .status("warming up the gradients")
                .time(opened.elapsed().as_secs_f32())
                .motion(app.motion),
            area,
        );
    } else {
        draw_main(frame, app, area, t);
    }

    if app.effects.is_running() {
        app.effects
            .process_effects(elapsed.into(), frame.buffer_mut(), area);
    }
    paint::quantize(frame.buffer_mut(), area, app.depth);
}

/// Every region's rectangle.
struct Regions {
    body: Rect,
    list: Rect,
    chat: Rect,
    compose: Rect,
    status: Rect,
}

fn regions(app: &App, area: Rect) -> Option<Regions> {
    let editor_rows = EditorView::rows_needed(&app.editor, area.width.saturating_sub(4), 5);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(5),
            Constraint::Length(editor_rows + 2),
            Constraint::Length(1),
        ])
        .split(area);
    let (body, compose, status) = (*rows.first()?, *rows.get(1)?, *rows.get(2)?);
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(30), Constraint::Min(20)])
        .split(body);
    Some(Regions {
        body,
        list: *columns.first()?,
        chat: *columns.get(1)?,
        compose,
        status,
    })
}

fn draw_main(frame: &mut Frame, app: &mut App, area: Rect, t: f32) {
    let Some(r) = regions(app, area) else {
        return;
    };
    let phase = if app.motion.ambient() { t * 0.15 } else { 0.0 };
    draw_list(frame, app, r.list, phase);
    draw_chat(frame, app, r.chat, phase);
    draw_editor(frame, app, r.compose, phase);
    draw_status(frame, app, r.status, t);

    // The living border, toasts, the key sheet, then transitions.
    let palette = app.palette;
    let focused = match app.focus {
        Focus::List => r.list,
        Focus::Chat => r.chat,
        Focus::Editor => r.compose,
    };
    if app.motion.ambient() {
        paint::flow_border(frame.buffer_mut(), focused, &palette, t, 1.0);
    }
    frame.render_widget(
        ToastView::new(&app.toasts, &palette, Instant::now()).motion(app.motion),
        r.body,
    );
    let overlay = app.help.then(|| draw_help(frame, app, area));

    for cue in std::mem::take(&mut app.cues) {
        let region = match cue {
            Transition::Switch => r.chat,
            Transition::Open => overlay.unwrap_or(area),
            Transition::Flash => r.compose,
            Transition::Reveal | Transition::Repaint => area,
        };
        if app.motion.transitions() {
            cue.start(&mut app.effects, &palette, region);
        }
    }
}

fn draw_list(frame: &mut Frame, app: &App, area: Rect, phase: f32) {
    let palette = app.palette;
    let block = Pane::new(&palette, "Conversations")
        .focused(app.focus == Focus::List)
        .phase(phase)
        .block();
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines: Vec<Line> = app
        .chats
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let bg = if i == app.selected {
                palette.raised
            } else {
                palette.panel
            };
            let mut spans = vec![Span::styled(" ", Style::default().bg(bg))];
            spans.extend(avatar(c.name, palette.person(c.name), bg));
            spans.push(Span::styled(
                format!(" {}", c.name),
                Style::default().fg(palette.text).bg(bg),
            ));
            Line::from(spans)
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_chat(frame: &mut Frame, app: &App, area: Rect, phase: f32) {
    let palette = app.palette;
    let title = app.chats.get(app.selected).map_or("", |c| c.name);
    let block = Pane::new(&palette, title)
        .focused(app.focus == Focus::Chat)
        .phase(phase)
        .block();
    let inner = block.inner(area).inner(Margin {
        horizontal: 1,
        vertical: 0,
    });
    frame.render_widget(block, area);
    let width = usize::from(inner.width);
    let mut lines: Vec<Line> = Vec::new();
    if let Some(conversation) = app.chats.get(app.selected) {
        for (mine, html) in &conversation.lines {
            let (side, inset, color) = if *mine {
                (Side::Right, 0, palette.own)
            } else {
                (Side::Left, 2, palette.person(conversation.name))
            };
            let fill = palette.tint(color, if *mine { 0.22 } else { 0.13 });
            let content = Bubble::content_width(width, inset);
            let parsed = parse(html, true);
            let rows = parsed.iter().flat_map(|line| {
                styled_rows(line, content, &palette, palette.text, fill)
                    .into_iter()
                    .map(|row| BubbleRow::new(row.spans, fill))
                    .collect::<Vec<_>>()
            });
            lines.push(Line::default());
            lines.extend(
                Bubble::new(side, width, fill)
                    .inset(inset)
                    .density(app.density)
                    .rows(rows)
                    .lines(),
            );
        }
    }
    let skip = lines.len().saturating_sub(usize::from(inner.height));
    frame.render_widget(
        Paragraph::new(lines.into_iter().skip(skip).collect::<Vec<_>>()),
        inner,
    );
}

fn draw_editor(frame: &mut Frame, app: &App, area: Rect, phase: f32) {
    let palette = app.palette;
    let block = Pane::new(&palette, "Message")
        .focused(app.focus == Focus::Editor)
        .phase(phase)
        .block();
    let inner = block.inner(area).inner(Margin {
        horizontal: 1,
        vertical: 0,
    });
    frame.render_widget(block, area);
    let view = EditorView::new(&app.editor, &palette).placeholder("Enter to write · try :rocket:");
    frame.render_widget(view, inner);
    if app.focus == Focus::Editor
        && let Some(cursor) = view.cursor(inner)
    {
        frame.set_cursor_position(cursor);
    }
}

fn draw_status(frame: &mut Frame, app: &App, area: Rect, t: f32) {
    let palette = app.palette;
    let label = match app.focus {
        Focus::List => "LIST",
        Focus::Chat => "CHAT",
        Focus::Editor => "WRITE",
    };
    let color = if app.motion.ambient() {
        palette.cycle_at(t * 0.05)
    } else {
        palette.accent
    };
    let mut spans = mode_pill(label, color, palette.bg);
    for (key, what) in [
        ("Tab", "pane"),
        ("T", "palette"),
        ("E", "motion"),
        ("z", "density"),
        ("?", "keys"),
    ] {
        spans.extend(keycap(key, what, &palette));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(palette.bg)),
        area,
    );
}

/// The key sheet over a dimmed backdrop. Returns where it went.
fn draw_help(frame: &mut Frame, app: &App, area: Rect) -> Rect {
    let palette = app.palette;
    paint::dim_area(frame.buffer_mut(), area, palette.bg, 0.6);
    let groups = vec![
        ShortcutsGroup::new(
            "move",
            "Move",
            vec![
                ShortcutsItem::new("switch pane", "Tab"),
                ShortcutsItem::new("pick", "↑↓"),
            ],
        ),
        ShortcutsGroup::new(
            "look",
            "Look",
            vec![
                ShortcutsItem::new("palette", "T"),
                ShortcutsItem::new("motion", "E"),
                ShortcutsItem::new("density", "z"),
            ],
        ),
    ];
    let sheet = KeySheet::new(&groups, &palette)
        .title("showcase · keys")
        .footer(Line::from(Span::styled(
            "everything here is cornichon",
            Style::default()
                .fg(palette.faint)
                .add_modifier(Modifier::ITALIC),
        )));
    let height = sheet.height();
    let rect = Rect::new(
        area.x + area.width.saturating_sub(64) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        64.min(area.width),
        height.min(area.height),
    );
    frame.render_widget(&sheet, rect);
    rect
}

fn setup_terminal() -> Result<Term> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}

fn restore_terminal(terminal: &mut Term) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
