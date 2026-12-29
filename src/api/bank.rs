use std::collections::HashMap;

use vsferris::prelude::*;
use vsferris::storage;
use vsferris::system::Random;

const MANIFEST_PATH: &str = "config/msl-bank.json";

/// HashMap associating a category name with its available tracks.
type Manifest = HashMap<String, Vec<String>>;

pub struct Bank {
    categories: Manifest,
    random: Random,
    last_pick: Option<String>,
}

impl Bank {
    pub fn load(api: &ClientApi) -> Self {
        let mut categories = Manifest::new();

        for (filename, manifest) in storage::load_assets::<Manifest>(api, MANIFEST_PATH) {
            let message = format!(
                "[mstrmsound] loaded bank  \"{filename}\" containing {} categories",
                manifest.len()
            );
            api.logger().notification(&message);

            for (category, tracks) in manifest {
                categories.entry(category).or_default().extend(tracks);
            }
        }

        categories.retain(|_category, tracks| !tracks.is_empty());

        Self {
            categories,
            random: Random::new(),
            last_pick: None,
        }
    }

    pub fn has_category(&self, category: &str) -> bool {
        self.categories.contains_key(category)
    }

    pub fn random_from(&mut self, category: &str) -> Option<&str> {
        let tracks = self.categories.get(category)?;
        let mut index = self.random.next() as usize % tracks.len();

        if let Some(last_pick) = &self.last_pick {
            if *last_pick == tracks[index] {
                let skip = 1 + self.random.next() as usize % (tracks.len() - 1);
                index = (index + skip) % tracks.len();
            }
        }

        self.last_pick = Some(tracks[index].clone());
        Some(tracks[index].as_str())
    }
}
