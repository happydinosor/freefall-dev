//! Ground only objectives with independently checkable parameters.
//! Unknown phrases are never turned into a nearest command.
use crate::workspace::{Op, Op::*, Style, Window, Workspace};
use serde::Serialize;
#[derive(Default, Debug, Serialize)]
pub struct Objective {
    pub goals: Vec<Op>,
    pub ambiguous: bool,
    pub draft_topic: Option<String>,
}
impl Objective {
    pub fn parse(request: &str) -> Self {
        let mut objective = Self::default();
        let mut s = request.trim();
        for prefix in [
            "freefall ",
            "ฟรีฟอล ",
            "please ",
            "ช่วย",
            "กรุณา",
            "เดี๋ยวก่อน ",
            "instead ",
        ] {
            if s.to_ascii_lowercase().starts_with(prefix) {
                s = s[prefix.len()..].trim_start()
            }
        }
        let lower = s.to_ascii_lowercase();
        let arg = |names: &[&str]| {
            names
                .iter()
                .find_map(|p| lower.strip_prefix(p).map(|_| s[p.len()..].trim()))
        };
        let mut goals = vec![];
        if let Some(topic) = arg(&[
            "เปิดโน้ตแล้วเขียนข้อความภาษาไทย 3 ย่อหน้า คั่นด้วยบรรทัดว่าง เรื่อง",
            "เขียนภาษาไทย 3 ย่อหน้า เรื่อง",
        ]) && !topic.is_empty()
            && topic.chars().count() <= 60
            && !topic.chars().any(char::is_control)
        {
            objective.draft_topic = Some(topic.into());
            objective.goals.push(Open {
                app: Window::Editor,
            });
            return objective;
        }
        for prefix in [
            "open notes and type ",
            "open editor and type ",
            "เปิดโน้ตแล้วพิมพ์",
        ] {
            if lower.starts_with(prefix) {
                let text = s[prefix.len()..].trim().to_string();
                let write = Write { text };
                if write.valid() {
                    objective.goals = vec![
                        Open {
                            app: Window::Editor,
                        },
                        write,
                    ]
                }
                return objective;
            }
        }
        let app = |x: &str| match x.to_ascii_lowercase().as_str() {
            "editor" | "a text editor" | "text editor" | "notes" | "โน้ต" | "โปรแกรมแก้ไขข้อความ" => {
                Some(Window::Editor)
            }
            "excel" | "spreadsheet" | "sheet" | "ตาราง" => Some(Window::Sheet),
            "files" | "ไฟล์" => Some(Window::Files),
            _ => None,
        };
        if let Some(x) = arg(&["open ", "เปิด", "switch to ", "focus ", "สลับไป", "ไปที่แอป"])
        {
            if let Some(app) = app(x) {
                goals.push(if lower.starts_with("open ") || s.starts_with("เปิด") {
                    Open { app }
                } else {
                    Focus { app }
                })
            }
        } else if let Some(x) = arg(&["type ", "write ", "enter ", "พิมพ์", "เขียนข้อความ"])
        {
            goals.push(Write { text: x.to_owned() })
        } else if let Some(x) = arg(&["edit paragraph ", "replace paragraph ", "แก้ย่อหน้า"])
        {
            if let Some((i, text)) = x.split_once(' ')
                && let Ok(paragraph) = i.parse()
            {
                goals.push(Edit {
                    paragraph,
                    text: text.trim().into(),
                })
            }
        } else if let Some(x) = arg(&["set cell ", "set ", "เปลี่ยนเซลล์"])
        {
            if let Some((cell, value)) = x.split_once(' ') {
                goals.push(Set {
                    cell: cell.to_ascii_uppercase(),
                    value: value.strip_prefix("to ").unwrap_or(value).trim().into(),
                })
            }
        } else if let Some(x) = arg(&[
            "rename sample.txt to ",
            "เปลี่ยนชื่อไฟล์นี้เป็น",
            "rename this file to ",
        ]) {
            goals.push(Rename {
                from: "sample.txt".into(),
                to: x.into(),
            })
        } else if let Some(x) = arg(&["navigate to ", "go to ", "ไปที่", "เข้าโฟลเดอร์"])
        {
            let folder = match x.to_ascii_lowercase().as_str() {
                "documents" | "เอกสาร" => "Documents",
                "reports" | "รายงาน" => "Reports",
                _ => "",
            };
            goals.push(Navigate {
                folder: folder.into(),
            })
        } else if let Some(x) = arg(&["scroll ", "เลื่อน "]) {
            if let Ok(lines) = x.parse() {
                goals.push(Scroll { lines })
            }
        } else if let Some(x) = arg(&["select ", "เลือก", "click ", "คลิก"]) {
            let element = x.to_ascii_lowercase();
            if s.starts_with("คลิก") || lower.starts_with("click ") {
                goals.push(Click { element })
            } else if matches!(element.as_str(), "title" | "body") {
                goals.push(Select { element })
            } else {
                goals.push(Range {
                    range: x.to_ascii_uppercase(),
                })
            }
        } else if let Some(x) = arg(&["format ", "make ", "จัด", "ทำ"]) {
            let x = x.to_ascii_lowercase();
            let (range, styles) = if let Some(tail) = x
                .strip_prefix("หัวตาราง excel")
                .or_else(|| x.strip_prefix("หัวตาราง"))
                .or_else(|| x.strip_prefix("spreadsheet header"))
                .or_else(|| x.strip_prefix("excel header"))
                .or_else(|| x.strip_prefix("header"))
            {
                ("A1:D1".to_string(), tail.trim())
            } else if let Some((range, styles)) = x.split_once(' ') {
                (range.to_ascii_uppercase(), styles)
            } else {
                (String::new(), "")
            };
            let mut desired = vec![];
            for style in styles
                .trim_start_matches("ให้เป็น")
                .replace("และใช้", " and ")
                .replace("และ", " and ")
                .split(" and ")
            {
                match style.trim() {
                    "bold" | "ตัวหนา" => desired.push(Style::Bold),
                    "blue" | "blue background" | "สีฟ้า" | "สีพื้นหลังสีฟ้า" => {
                        desired.push(Style::Blue)
                    }
                    _ => {
                        desired.clear();
                        break;
                    }
                }
            }
            for style in desired {
                goals.push(Format {
                    range: range.clone(),
                    style,
                })
            }
        } else if ["read document", "read the document", "อ่านเอกสาร"].contains(&lower.as_str())
        {
            goals.push(Read {})
        } else if let Some(x) = arg(&[
            "สร้างรายงานการประชุม",
            "ทำรายงานการประชุม",
            "create meeting report",
            "create a meeting report",
        ]) {
            // A blank report template, never invented meeting facts.
            let (title, body) = match x {
                "ภาษาไทย" | "ไทย" => ("รายงานการประชุม", "ผู้เข้าร่วม …  มติ …"),
                "" if s.contains("ประชุม") => ("รายงานการประชุม", "ผู้เข้าร่วม …  มติ …"),
                "" => ("Meeting report", "Attendees …  Decisions …"),
                _ => return objective,
            };
            goals.extend([
                Edit {
                    paragraph: 1,
                    text: title.into(),
                },
                Edit {
                    paragraph: 2,
                    text: body.into(),
                },
            ])
        }
        if goals.iter().all(Op::valid) {
            objective.goals = goals
        }
        objective.ambiguous = objective.goals.is_empty()
            && [
                "format",
                "edit",
                "change",
                "select",
                "open",
                "it",
                "จัด",
                "แก้",
                "เปลี่ยน",
                "เปิด",
                "เลือก",
            ]
            .iter()
            .any(|p| lower.starts_with(p));
        objective
    }
    pub fn done(&self, w: &Workspace) -> bool {
        (self.draft_topic.is_none() || self.goals.len() == 2)
            && !self.goals.is_empty()
            && self.goals.iter().all(|goal| w.satisfies(goal))
    }
    pub fn relevant(&self, w: &Workspace, op: &Op) -> bool {
        if self.goals.is_empty() {
            return false;
        }
        if w.dialog {
            return matches!(op, Dismiss {});
        }
        self.goals.iter().any(|goal| {
            if goal == op {
                return true;
            }
            if matches!(goal, Open { .. } | Focus { .. }) {
                return false;
            }
            match op {
                Open { app } | Focus { app } => {
                    goal.window() == *app && (w.focus != *app || !w.windows.contains(app))
                }
                Range { range } => {
                    matches!(goal,Format{range:r,..} if r==range) && w.range != *range
                }
                _ => false,
            }
        })
    }
}
