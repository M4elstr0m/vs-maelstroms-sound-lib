use vsferris::api::client::MusicTrack;
use vsferris::prelude::*;

use super::bank::Bank;
use super::requests::{Request, RequestQueue};

const ENGINE_PRIORITY: f32 = 100.0;
const FADE_SECONDS: f32 = 3.0;

struct Playing {
    category: String,
    track: MusicTrack,
    fading: bool,
}

impl Playing {
    fn has_ended(&self) -> bool {
        match self.track.sound() {
            Some(sound) => sound.has_stopped(),
            None => !self.track.loading(),
        }
    }
}

pub struct Player {
    api: ClientApi,
    bank: Bank,
    queue: RequestQueue,
    playing: Option<Playing>,
}

impl Player {
    pub fn new(api: ClientApi, bank: Bank) -> Self {
        Self {
            api,
            bank,
            queue: RequestQueue::default(),
            playing: None,
        }
    }

    pub fn request(&mut self, request: Request) {
        if !self.bank.has_category(&request.category) {
            let message = format!("[mstrmsound] unknown category: {}", request.category);
            self.api.logger().warning_by_message(&message);
            return;
        }

        self.queue.add(request);
    }

    pub fn release(&mut self, owner: &str) {
        self.queue.remove(owner);
    }

    pub fn has_category(&self, category: &str) -> bool {
        self.bank.has_category(category)
    }

    pub fn update(&mut self) {
        let wanted = self.queue.top().map(|request| request.category.clone());

        if let Some(playing) = &mut self.playing {
            if !playing.has_ended() {
                let outdated = wanted.as_deref() != Some(playing.category.as_str());

                if outdated && !playing.fading && playing.track.sound().is_some() {
                    playing.track.fade_out(FADE_SECONDS);
                    playing.fading = true;
                }

                return;
            }
        }

        self.playing = wanted.and_then(|category| self.play(&category));
    }

    fn play(&mut self, category: &str) -> Option<Playing> {
        let location = self.bank.random_from(category)?;
        let track = self
            .api
            .play_track(location, ENGINE_PRIORITY, SoundType::Music)?;

        Some(Playing {
            category: category.to_owned(),
            track,
            fading: false,
        })
    }
}
