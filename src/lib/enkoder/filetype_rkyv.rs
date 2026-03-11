use crate::modele::WarstwaWektorowa;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn zapisz(warstwa: &WarstwaWektorowa, sciezka: &Path) -> Result<()> {
    // API rkyv 0.8.x
    let bytes = rkyv::to_bytes::<rancor::Error>(warstwa)
        .map_err(|e| anyhow::anyhow!("Błąd kompresji RKYV: {e}"))?;
    
    fs::write(sciezka, bytes)
        .with_context(|| format!("Błąd zapisu pliku RKYV: {}", sciezka.display()))?;
    Ok(())
}