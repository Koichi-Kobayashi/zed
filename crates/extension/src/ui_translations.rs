use std::io::Read;
use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use collections::BTreeMap;
use fs::Fs;
use gpui::{App, Global, SharedString};
use sha2::{Digest, Sha256};

#[derive(Default, PartialEq, Eq, serde::Serialize)]
pub struct UiTranslations {
    menu: BTreeMap<String, SharedString>,
    settings: BTreeMap<String, SharedString>,
}

impl Global for UiTranslations {}

impl UiTranslations {
    pub const FILE_NAME: &str = "ui-translations.json";
    const MAX_BYTES: u64 = 1024 * 1024;

    pub async fn load(fs: &dyn Fs, path: &Path) -> Result<Self> {
        let metadata = fs
            .metadata(path)
            .await?
            .context("translation file is missing")?;
        ensure!(
            !metadata.is_dir && !metadata.is_symlink && !metadata.is_fifo,
            "expected a regular translation file"
        );

        Self::from_reader(fs.open_sync(path).await?)
    }

    fn from_reader(reader: impl Read) -> Result<Self> {
        let mut bytes = Vec::new();
        // Bound the read itself because the file can change after the metadata check.
        reader.take(Self::MAX_BYTES + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() as u64 <= Self::MAX_BYTES,
            "translation file exceeds 1 MiB"
        );

        type Labels = BTreeMap<String, String>;

        #[derive(Default, serde::Deserialize)]
        #[serde(default, deny_unknown_fields)]
        struct Sections {
            menu: Labels,
            settings: Labels,
        }

        #[derive(serde::Deserialize)]
        #[serde(untagged)]
        enum Catalog {
            Sectioned(Sections),
            Legacy(Labels),
        }

        fn nonempty(labels: Labels) -> BTreeMap<String, SharedString> {
            labels
                .into_iter()
                .filter(|(_, value)| !value.trim().is_empty())
                .map(|(key, value)| (key, value.into()))
                .collect()
        }

        let Sections { menu, settings } = match serde_json::from_slice(&bytes)? {
            Catalog::Sectioned(sections) => sections,
            Catalog::Legacy(menu) => Sections {
                menu,
                ..Sections::default()
            },
        };
        Ok(Self {
            menu: nonempty(menu),
            settings: nonempty(settings),
        })
    }

    pub fn digest(&self) -> Result<String> {
        // Keep existing menu-only packs recognizable by their original digest.
        let catalog = if self.settings.is_empty() {
            serde_json::to_vec(&self.menu)?
        } else {
            serde_json::to_vec(self)?
        };
        Ok(format!("{:x}", Sha256::digest(catalog)))
    }

    pub fn get(label: &str, cx: &App) -> Option<SharedString> {
        cx.try_global::<Self>()?.menu.get(label).cloned()
    }

    pub fn get_setting(label: &str, cx: &App) -> Option<SharedString> {
        cx.try_global::<Self>()?.settings.get(label).cloned()
    }

    pub fn settings_text(label: impl Into<SharedString>, cx: &App) -> SharedString {
        let label = label.into();
        Self::get_setting(&label, cx).unwrap_or(label)
    }
}

#[cfg(test)]
mod tests {
    use super::UiTranslations;

    #[test]
    fn test_identifies_equivalent_catalogs() -> anyhow::Result<()> {
        let original =
            UiTranslations::from_reader(r#"{"File":"ファイル","Edit":"編集"}"#.as_bytes())?;
        let reordered = UiTranslations::from_reader(
            r#"{ "Edit": "編集", "File": "ファイル", "View": "" }"#.as_bytes(),
        )?;
        let changed =
            UiTranslations::from_reader(r#"{"File":"ファイル","Edit":"変更"}"#.as_bytes())?;

        assert_eq!(original.digest()?, reordered.digest()?);
        let sectioned = UiTranslations::from_reader(
            r#"{"menu":{"Edit":"編集","File":"ファイル"}}"#.as_bytes(),
        )?;
        assert_eq!(original.digest()?, sectioned.digest()?);
        assert_ne!(original.digest()?, changed.digest()?);
        Ok(())
    }

    #[test]
    fn test_loads_nonempty_translations() -> anyhow::Result<()> {
        let catalog = r#"{"File":"ファイル","Edit":"","View":"  "}"#;
        let translations = UiTranslations::from_reader(catalog.as_bytes())?;

        assert_eq!(
            translations.menu.get("File").map(|label| label.as_str()),
            Some("ファイル")
        );
        assert_eq!(translations.menu.len(), 1);
        Ok(())
    }

    #[test]
    fn test_stores_imported_translations_as_a_catalog() -> anyhow::Result<()> {
        let translations = UiTranslations::from_reader(
            r#"{"menu":{"General":"全般メニュー"},"settings":{"General":"全般","Edit":"  "}}"#
                .as_bytes(),
        )?;
        let stored_catalog = serde_json::to_vec(&translations)?;
        let reloaded = UiTranslations::from_reader(stored_catalog.as_slice())?;

        assert_eq!(reloaded.menu, translations.menu);
        assert_eq!(reloaded.settings, translations.settings);
        assert_eq!(
            reloaded.menu.get("General").map(|label| label.as_str()),
            Some("全般メニュー")
        );
        assert_eq!(
            reloaded.settings.get("General").map(|label| label.as_str()),
            Some("全般")
        );
        assert!(!reloaded.settings.contains_key("Edit"));
        assert_ne!(
            reloaded.digest()?,
            UiTranslations::from_reader(r#"{"General":"全般メニュー"}"#.as_bytes())?.digest()?
        );
        Ok(())
    }

    #[test]
    fn test_rejects_invalid_translation_catalogs() {
        assert!(UiTranslations::from_reader(&b"{\"File\":"[..]).is_err());
        assert!(UiTranslations::from_reader(&br#"{"File":42}"#[..]).is_err());
    }

    #[test]
    fn test_rejects_oversized_translation_catalogs() -> anyhow::Result<()> {
        use std::io::{Read, repeat};

        let reader = (&b"{}"[..]).chain(repeat(b' ').take(UiTranslations::MAX_BYTES));
        let Err(error) = UiTranslations::from_reader(reader) else {
            anyhow::bail!("oversized catalog was accepted");
        };
        assert_eq!(error.to_string(), "translation file exceeds 1 MiB");
        Ok(())
    }
}
