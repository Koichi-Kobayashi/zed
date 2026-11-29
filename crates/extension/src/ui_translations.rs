use std::io::Read;
use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use collections::BTreeMap;
use fs::Fs;
use gpui::{App, Global, SharedString};
use sha2::{Digest, Sha256};

#[derive(Default, PartialEq, Eq, serde::Serialize)]
#[serde(transparent)]
pub struct UiTranslations(BTreeMap<String, SharedString>);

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

        let translations: BTreeMap<String, String> = serde_json::from_slice(&bytes)?;
        Ok(Self(
            translations
                .into_iter()
                .filter(|(_, value)| !value.trim().is_empty())
                .map(|(key, value)| (key, value.into()))
                .collect(),
        ))
    }

    pub fn digest(&self) -> Result<String> {
        // The ordered catalog gives equivalent packs the same identity despite JSON formatting.
        Ok(format!("{:x}", Sha256::digest(serde_json::to_vec(self)?)))
    }

    pub fn get(label: &str, cx: &App) -> Option<SharedString> {
        cx.try_global::<Self>()?.0.get(label).cloned()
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
        assert_ne!(original.digest()?, changed.digest()?);
        Ok(())
    }

    #[test]
    fn test_loads_nonempty_translations() -> anyhow::Result<()> {
        let catalog = r#"{"File":"ファイル","Edit":"","View":"  "}"#;
        let translations = UiTranslations::from_reader(catalog.as_bytes())?;

        assert_eq!(
            translations.0.get("File").map(|label| label.as_str()),
            Some("ファイル")
        );
        assert_eq!(translations.0.len(), 1);
        Ok(())
    }

    #[test]
    fn test_stores_imported_translations_as_a_catalog() -> anyhow::Result<()> {
        let translations = UiTranslations::from_reader(r#"{"File":"ファイル"}"#.as_bytes())?;
        let stored_catalog = serde_json::to_vec(&translations)?;
        let reloaded = UiTranslations::from_reader(stored_catalog.as_slice())?;

        assert_eq!(reloaded.0, translations.0);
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
