//! An in-memory document, workbook and directory. No OS handles or path resolution.
use crate::desktop::{App, Kind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Window {
    Editor,
    Sheet,
    Files,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    Bold,
    Blue,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Op {
    Open { app: Window },
    Focus { app: Window },
    Select { element: String },
    Click { element: String },
    Write { text: String },
    Edit { paragraph: u8, text: String },
    Read {},
    Scroll { lines: i8 },
    Range { range: String },
    Format { range: String, style: Style },
    Set { cell: String, value: String },
    Navigate { folder: String },
    Rename { from: String, to: String },
    Dismiss {},
    Clarify {},
    Unsupported {},
    Refuse {},
    Refresh {},
    Cancel {},
    Complete {},
}
use Op::*;
use Window::*;
fn cell(v: &str) -> Option<(u8, u8)> {
    match *v.as_bytes() {
        [x @ b'A'..=b'D', y @ b'1'..=b'8'] => Some((x, y)),
        _ => None,
    }
}
fn cells(v: &str) -> Option<Vec<String>> {
    let (a, b) = v.split_once(':').unwrap_or((v, v));
    let (x, y) = cell(a)?;
    let (w, h) = cell(b)?;
    if x > w || y > h {
        return None;
    }
    Some(
        (x..=w)
            .flat_map(|i| (y..=h).map(move |j| format!("{}{}", i as char, j as char)))
            .collect(),
    )
}
fn safe(s: &str) -> bool {
    !s.trim().is_empty()
        && s.chars().count() <= 300
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}
fn name(s: &str) -> bool {
    safe(s)
        && s.len() <= 180
        && s.trim() == s
        && !s.contains("..")
        && !s.starts_with('.')
        && !s.ends_with('.')
        && s.chars().all(|c| {
            c.is_alphanumeric() || ('\u{0e01}'..='\u{0e5b}').contains(&c) || " ._-".contains(c)
        })
}
impl Op {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Open { .. } => "open",
            Focus { .. } => "focus",
            Select { .. } => "select",
            Click { .. } => "click",
            Write { .. } => "write",
            Edit { .. } => "edit",
            Read { .. } => "read",
            Scroll { .. } => "scroll",
            Range { .. } => "range",
            Format { .. } => "format",
            Set { .. } => "set",
            Navigate { .. } => "navigate",
            Rename { .. } => "rename",
            Dismiss { .. } => "dismiss",
            Clarify { .. } => "clarify",
            Unsupported { .. } => "unsupported",
            Refuse { .. } => "refuse",
            Refresh { .. } => "refresh",
            Cancel { .. } => "cancel",
            Complete { .. } => "complete",
        }
    }

    pub fn valid(&self) -> bool {
        match self {
            Select { element } | Click { element } => matches!(element.as_str(), "title" | "body"),
            Write { text } => {
                safe(text)
                    || (text.chars().count() <= 600
                        && text.split("\n\n").count() == 3
                        && text.split("\n\n").all(safe))
            }
            Edit { paragraph, text } => matches!(paragraph, 1 | 2) && safe(text),
            Scroll { lines } => (1..=20).contains(&lines.unsigned_abs()),
            Range { range } | Format { range, .. } => cells(range).is_some(),
            Set { cell: c, value } => cell(c).is_some() && safe(value),
            Navigate { folder } => matches!(folder.as_str(), "Documents" | "Reports"),
            Rename { from, to } => name(from) && name(to) && from != to,
            _ => true,
        }
    }
    pub fn window(&self) -> Window {
        match self {
            Open { app } | Focus { app } => *app,
            Range { .. } | Format { .. } | Set { .. } => Sheet,
            Navigate { .. } | Rename { .. } => Files,
            _ => Editor,
        }
    }
    pub fn permission(&self) -> (App, Kind) {
        let w = match self.window() {
            Editor => App::Editor,
            Sheet => App::Sheet,
            Files => App::Files,
        };
        (
            w,
            match self {
                Open { .. } => Kind::Open,
                Focus { .. } => Kind::Switch,
                Scroll { .. } => Kind::Scroll,
                Navigate { .. } => Kind::Folder,
                Select { .. } | Range { .. } | Click { .. } | Dismiss {} => Kind::Click,
                Read {} => Kind::Read,
                Rename { .. } => Kind::Rename,
                Format { .. } => Kind::Format,
                _ => Kind::Type,
            },
        )
    }
    pub fn sensitive(&self) -> bool {
        if matches!(self,Write{text} if text.contains('\n') || text.chars().count()>200) {
            return true;
        }
        matches!(
            self,
            Edit { .. } | Rename { .. } | Set { .. } | Format { .. } | Dismiss {}
        )
    }
    pub fn target(&self) -> String {
        match self {
            Range { range } | Format { range, .. } => format!("sheet/{range}"),
            Set { cell, .. } => format!("sheet/{cell}"),
            Rename { from, .. } => format!("files/Documents/{from}"),
            Navigate { folder } => format!("files/{folder}"),
            Select { element } | Click { element } => format!("editor/{element}"),
            Edit { paragraph, .. } => format!("editor/{paragraph}"),
            Dismiss {} => "dialog/notice".into(),
            _ => format!("{:?}", self.window()),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub value: String,
    pub styles: BTreeSet<Style>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    pub revision: u64,
    pub position: i32,
    pub dialog: bool,
    pub windows: BTreeSet<Window>,
    pub focus: Window,
    pub paragraphs: [String; 2],
    pub selection: String,
    pub clicked: String,
    pub scroll: i8,
    pub read: Option<[String; 2]>,
    pub grid: BTreeMap<String, Cell>,
    pub range: String,
    pub folder: String,
    pub files: BTreeSet<String>,
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            revision: 1,
            position: 0,
            dialog: false,
            windows: [Editor, Files, Sheet].into(),
            focus: Editor,
            paragraphs: ["Meeting".into(), "Sample".into()],
            selection: String::new(),
            clicked: String::new(),
            scroll: 0,
            read: None,
            grid: ["Name", "Task", "Date", "Status"]
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    (
                        format!("{}1", (65 + i as u8) as char),
                        Cell {
                            value: s.to_string(),
                            ..Default::default()
                        },
                    )
                })
                .collect(),
            range: String::new(),
            folder: "Documents".into(),
            files: ["sample.txt".into(), "agenda.txt".into()].into(),
        }
    }
}
impl Workspace {
    pub fn applicable(&self, op: &Op) -> bool {
        if !op.valid() {
            return false;
        }
        if self.dialog {
            return matches!(op, Dismiss {});
        }
        if !matches!(op, Open { .. }) && !self.windows.contains(&op.window()) {
            return false;
        }
        if !matches!(op, Open { .. } | Focus { .. }) && self.focus != op.window() {
            return false;
        }
        match op {
            Format { range, .. } => self.range == *range,
            Rename { from, to } => {
                self.folder == "Documents" && self.files.contains(from) && !self.files.contains(to)
            }
            Dismiss {}
            | Clarify {}
            | Unsupported {}
            | Refuse {}
            | Refresh {}
            | Cancel {}
            | Complete {} => false,
            _ => true,
        }
    }
    pub(super) fn apply(&mut self, op: &Op) -> bool {
        if !self.applicable(op) {
            return false;
        }
        match op {
            Open { app } | Focus { app } => {
                self.windows.insert(*app);
                self.focus = *app
            }
            Select { element } => self.selection.clone_from(element),
            Click { element } => self.clicked.clone_from(element),
            Write { text } => self.paragraphs[1].clone_from(text),
            Edit { paragraph, text } => self.paragraphs[*paragraph as usize - 1].clone_from(text),
            Read {} => self.read = Some(self.paragraphs.clone()),
            Scroll { lines } => self.scroll = *lines,
            Range { range } => self.range.clone_from(range),
            Format { range, style } => {
                for c in cells(range).unwrap() {
                    self.grid.entry(c).or_default().styles.insert(*style);
                }
            }
            Set { cell, value } => self
                .grid
                .entry(cell.clone())
                .or_default()
                .value
                .clone_from(value),
            Navigate { folder } => self.folder.clone_from(folder),
            Rename { from, to } => {
                self.files.remove(from);
                self.files.insert(to.clone());
            }
            Dismiss {} => self.dialog = false,
            _ => return false,
        }
        self.revision += 1;
        true
    }
    // Separate read-back predicates. Never infer an effect from the executor's return code.
    pub fn satisfies(&self, op: &Op) -> bool {
        if self.dialog || !op.valid() || !self.windows.contains(&op.window()) {
            return false;
        }
        match op {
            Open { app } | Focus { app } => self.focus == *app,
            Select { element } => self.selection == *element,
            Click { element } => self.clicked == *element,
            Write { text } => self.paragraphs[1] == *text,
            Edit { paragraph, text } => self.paragraphs[*paragraph as usize - 1] == *text,
            Read {} => self.read.as_ref() == Some(&self.paragraphs),
            Scroll { lines } => self.scroll == *lines,
            Range { range } => self.range == *range,
            Format { range, style } => cells(range)
                .unwrap()
                .iter()
                .all(|c| self.grid.get(c).is_some_and(|v| v.styles.contains(style))),
            Set { cell, value } => self.grid.get(cell).is_some_and(|v| v.value == *value),
            Navigate { folder } => self.folder == *folder,
            Rename { from, to } => !self.files.contains(from) && self.files.contains(to),
            Dismiss {} => true,
            _ => false,
        }
    }
}
