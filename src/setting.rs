//! Settings (Options > Mods > <mod> > Config) with one default rule: each setting is one const
//! holding its key and default, used both to register it and to read it, so the two never part.
//! A value never set, or one that isn't this setting's (another kind, out of range), reads as
//! the default (`SettingSpec::read`). Labels are `<mod>.config.<key>`.
use mod_api::{ClientHost, Host, SettingSpec, SettingValue};

/// An on/off setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toggle {
    pub key: &'static str,
    pub default: bool,
    /// The label's translation key when it isn't `<mod>.config.<key>` (a shared one).
    pub label: Option<&'static str>,
}

impl Toggle {
    /// On unless switched off.
    pub const fn on(key: &'static str) -> Self {
        Toggle { key, default: true, label: None }
    }

    /// Off unless switched on.
    pub const fn off(key: &'static str) -> Self {
        Toggle { key, default: false, label: None }
    }

    /// What `mod_id` registers.
    pub fn spec(&self, mod_id: &str) -> SettingSpec {
        let label = self.label.map_or_else(|| format!("{mod_id}.config.{}", self.key), str::to_owned);
        SettingSpec::toggle(self.key, label, self.default)
    }

    /// The value as kept (`stored`), or the default.
    pub fn of(&self, stored: Option<&str>) -> bool {
        matches!(self.spec("kit").read(stored), SettingValue::Toggle(true))
    }

    /// Whether it is on for `mod_id`, through any host (server or client).
    pub fn read(&self, host: &dyn Host, mod_id: &str) -> bool {
        self.of(host.setting(mod_id, self.key).as_deref())
    }

    /// Whether it is on, as the calling mod's client sees it.
    pub fn read_client(&self, host: &dyn ClientHost) -> bool {
        host.setting_bool(self.key).unwrap_or(self.default)
    }
}

/// A number from `min` to `max` in steps of `step`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Number {
    pub key: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub default: f64,
}

impl Number {
    /// What `mod_id` registers.
    pub fn spec(&self, mod_id: &str) -> SettingSpec {
        SettingSpec::range(self.key, format!("{mod_id}.config.{}", self.key), self.min, self.max, self.step, self.default)
    }

    /// The value as kept (`stored`), or the default.
    pub fn of(&self, stored: Option<&str>) -> f64 {
        match self.spec("kit").read(stored) {
            SettingValue::Range(v) => v,
            _ => self.default,
        }
    }

    /// The value for `mod_id`, through any host (server or client).
    pub fn read(&self, host: &dyn Host, mod_id: &str) -> f64 {
        self.of(host.setting(mod_id, self.key).as_deref())
    }

    /// The value as the calling mod's client sees it, within its bounds.
    pub fn read_client(&self, host: &dyn ClientHost) -> f64 {
        host.setting_f64(self.key).unwrap_or(self.default).clamp(self.min, self.max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_toggle_reads_its_default_unless_kept() {
        let on = Toggle::on("x");
        let off = Toggle::off("y");
        assert!(on.of(None) && !off.of(None));
        assert!(!on.of(Some("false")) && off.of(Some(" true ")));
        assert!(on.of(Some("maybe")) && !off.of(Some("1")), "not a toggle's value: the default");
        assert_eq!(on.spec("hits").label, "hits.config.x");
        let shared = Toggle { label: Some("kit.config.y"), ..off };
        assert_eq!(shared.spec("hits").label, "kit.config.y");
        assert!(on.spec("hits").check().is_ok());
    }

    #[test]
    fn a_number_reads_its_default_unless_kept_in_range() {
        let n = Number { key: "radius", min: 0.0, max: 128.0, step: 1.0, default: 32.0 };
        assert_eq!(n.of(None), 32.0);
        assert_eq!(n.of(Some("16")), 16.0);
        assert_eq!(n.of(Some("999")), 32.0, "out of range: the default");
        assert_eq!(n.of(Some("x")), 32.0);
        assert!(n.spec("skills").check().is_ok());
        assert_eq!(n.spec("skills").label, "skills.config.radius");
    }
}
