use super::{
    App,
    brain::{Profile, SERVICES},
    screen::Options,
};
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    version: u8,
    #[serde(default)]
    tuning: Option<super::performance::Tuning>,
    #[serde(default)]
    pacing: Option<[u32; 2]>,
    thai: bool,
    light: bool,
    ask_all: bool,
    profiles: [Profile; 3],
    limit: u32,
    cap: f64,
    screen: Options,
    voice: [bool; 3],
}
fn parse(raw: &[u8]) -> Option<Settings> {
    if raw.len() > 65536 {
        return None;
    }
    let mut v: serde_json::Value = serde_json::from_slice(raw).ok()?;
    if v["version"] == 1 {
        // Legacy two-role schema had no capture preferences.
        if v["profiles"].as_array()?.len() != 2 {
            return None;
        }
        v["profiles"].as_array_mut()?.push(serde_json::json!({}));
        v["screen"] = serde_json::json!(Options::default());
        v["version"] = 2.into();
    }
    let cfg: Settings = serde_json::from_value(v).ok()?;
    ((cfg.version == 2 && cfg.tuning.is_none() && cfg.pacing.is_none()
        || cfg.version == 3
            && cfg
                .pacing
                .is_some_and(|[limit, ms]| limit <= 16 && (100..=5000).contains(&ms))
            && cfg.tuning.is_some_and(|v| v.valid(&cfg.screen)))
        && cfg.screen.valid()
        && cfg.limit <= 100000
        && (0.0..=100000.).contains(&cfg.cap)
        && cfg.profiles.iter().all(|p| {
            p.safe_settings()
                && p.service < SERVICES.len()
                && !p.url.contains(['?', '#', '@'])
                && p.url.len() < 512
        }))
    .then_some(cfg)
}
pub(super) fn write(path: &Path, data: &[u8]) -> std::io::Result<()> {
    write_checked(path, data, || Ok(()))
}
fn write_checked(
    path: &Path,
    data: &[u8],
    before_replace: impl FnOnce() -> std::io::Result<()>,
) -> std::io::Result<()> {
    let dir = path.parent().unwrap();
    std::fs::create_dir_all(dir)?;
    let mut f = tempfile::NamedTempFile::new_in(dir)?;
    f.write_all(data)?;
    f.as_file().sync_all()?;
    before_replace()?;
    f.persist(path)?;
    Ok(())
}
fn path() -> PathBuf {
    freefall_demo::link::data_root().join("settings.json")
}
impl App {
    pub fn restore(mut self) -> Self {
        let file = path();
        self.wizard = if file.with_file_name("welcome-v1.done").is_file() {
            0
        } else {
            1
        };
        if file.exists() {
            if file.metadata().is_ok_and(|m| m.len() <= 65536)
                && let Some(cfg) = std::fs::read(&file).ok().and_then(|raw| parse(&raw))
            {
                self.light = cfg.light;
                self.thai = cfg.thai;
                self.session.ask_all = cfg.ask_all;
                self.brain.profiles = cfg.profiles;
                self.brain.limit = cfg.limit;
                self.brain.cap = cfg.cap;
                self.screen.options = cfg.screen;
                if let Some([limit, ms]) = cfg.pacing {
                    self.brain.request_limit = limit;
                    self.brain.interval_ms = ms;
                }
                if let Some(tuning) = cfg.tuning {
                    self.perf.restore(tuning, &mut self.brain)
                }
                [
                    self.session.silent,
                    self.session.thai_voice,
                    self.session.skip_screen,
                ] = cfg.voice;
            } else {
                self.blocked = true;
            }
        }
        self
    }
    pub fn persist(&mut self) {
        if self.blocked {
            return;
        }
        let v = serde_json::json!({"version":3,"pacing":[self.brain.request_limit,self.brain.interval_ms],"tuning":self.perf.current(&self.brain,&self.screen),"thai":self.thai,"light":self.light,"ask_all":self.session.ask_all,"profiles":self.brain.profiles,"limit":self.brain.limit,"cap":self.brain.cap,"screen":self.screen.options,"voice":[self.session.silent,self.session.thai_voice,self.session.skip_screen]});
        let data = v.to_string().into_bytes();
        if data == self.saved {
            self.save_error = false;
            return;
        }
        self.save_error = parse(&data).is_none() || write(&path(), &data).is_err();
        if !self.save_error {
            self.saved = data
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn v3_only_restores_bounded_tuning() {
        let mut data = serde_json::json!({"version":3,"pacing":[5,400],"profiles":[{},{},{}],"limit":30,"cap":0,"ask_all":true,"screen":Options::default(),"thai":false,"light":true,"voice":[false,false,false],"tuning":{"fps":2,"edge":960,"partial":0.6,"capacity":25,"context":8000,"idle":500,"serial":false}});
        assert_eq!(
            parse(data.to_string().as_bytes()).unwrap().pacing,
            Some([5, 400])
        );
        for extra in ["voice_auto", "cloud", "mic", "capture", "approved", "key"] {
            data[extra] = true.into();
            assert!(parse(data.to_string().as_bytes()).is_none());
            data.as_object_mut().unwrap().remove(extra);
        }
        data["pacing"] = serde_json::json!([17, 0]);
        assert!(parse(data.to_string().as_bytes()).is_none());
        data["pacing"] = serde_json::json!([3, 500]);
        data["tuning"]["capacity"] = 70.into();
        assert!(parse(data.to_string().as_bytes()).is_none());
    }
    #[test]
    fn migrate_and_replace() {
        let mut v = serde_json::json!({"version":1,"profiles":[{},{}],"limit":5,"cap":0,"ask_all":true,"thai":true,"light":false,"voice":[false,false,false]});
        let cfg = parse(v.to_string().as_bytes()).unwrap();
        assert_eq!(cfg.version, 2);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config");
        write(&path, b"old").unwrap();
        assert!(
            write_checked(&path, b"incomplete", || Err(
                std::io::ErrorKind::StorageFull.into()
            ))
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        write(&path, &serde_json::to_vec(&cfg).unwrap()).unwrap();
        assert!(parse(&std::fs::read(path).unwrap()).unwrap().thai);
        for bad in [
            serde_json::json!({"url":"https://user@invalid"}),
            serde_json::json!({"model":"sk-fixture"}),
            serde_json::json!({"input":-1}),
            serde_json::json!({"service":99}),
        ] {
            v["profiles"][0] = bad;
            assert!(parse(v.to_string().as_bytes()).is_none());
        }
        assert!(parse(b"{").is_none());
        assert!(parse(&[b' '; 65537]).is_none());
        v["profiles"][0] = serde_json::json!({});
        v["version"] = 99.into();
        assert!(parse(v.to_string().as_bytes()).is_none());
    }
}
