//! Aplicações novas: guarda as apps já conhecidas e as instaladas desde então, para as sugerir
//! na primeira vez que o Searchlight abre depois da instalação.

use crate::apps::App;
use crate::config;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Default, Serialize, Deserialize)]
pub struct NewApps {
    known: Vec<String>,
    pending: Vec<String>,
}

fn file() -> PathBuf {
    config::data_dir().join("apps.json")
}

impl NewApps {
    /// Lê o estado gravado. Na primeira execução todas as apps atuais contam como conhecidas
    /// (senão seriam todas sugeridas).
    pub fn load(apps: &[App]) -> Self {
        match std::fs::read_to_string(file()).ok().and_then(|s| serde_json::from_str::<Self>(&s).ok()) {
            Some(mut st) => {
                st.update(apps);
                st
            }
            None => {
                let st = Self { known: apps.iter().map(|a| a.id.clone()).collect(), pending: Vec::new() };
                st.save();
                st
            }
        }
    }

    /// Compara com a lista atual: as apps que não eram conhecidas passam a pendentes
    /// (as mais recentes primeiro); as desinstaladas saem de ambas as listas.
    pub fn update(&mut self, apps: &[App]) {
        let current: HashSet<&str> = apps.iter().map(|a| a.id.as_str()).collect();
        let known: HashSet<&str> = self.known.iter().map(String::as_str).collect();
        let mut pending: Vec<String> = apps
            .iter()
            .filter(|a| !known.contains(a.id.as_str()) && !self.pending.contains(&a.id))
            .map(|a| a.id.clone())
            .collect();
        pending.extend(self.pending.iter().filter(|id| current.contains(id.as_str())).cloned());
        let mut new_known: Vec<String> = current.iter().map(|s| s.to_string()).collect();
        new_known.sort();
        if new_known != self.known || pending != self.pending {
            self.known = new_known;
            self.pending = pending;
            self.save();
        }
    }

    pub fn pending(&self) -> &[String] {
        &self.pending
    }

    pub fn clear_pending(&mut self) {
        if !self.pending.is_empty() {
            self.pending.clear();
            self.save();
        }
    }

    fn save(&self) {
        let path = file();
        let res = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(&path, serde_json::to_string(self).unwrap_or_default()));
        if let Err(e) = res {
            eprintln!("searchlight: não foi possível gravar {}: {e}", path.display());
        }
    }
}
