use std::collections::HashMap;

use bevy::prelude::*;

use crate::state::GameSession;

/// Loaded 512x512 hero portrait textures (`assets/portraits/<unit_id>.png`).
#[derive(Resource, Default)]
pub struct PortraitAssets {
    pub by_unit_id: HashMap<String, Handle<Image>>,
}

impl PortraitAssets {
    pub fn get(&self, unit_def_id: &str) -> Option<Handle<Image>> {
        self.by_unit_id.get(unit_def_id).cloned()
    }
}

pub fn load_portrait_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    session: Res<GameSession>,
) {
    let mut by_unit_id = HashMap::new();
    for def in &session.config.unit_list {
        let handle: Handle<Image> = asset_server.load(format!("portraits/{}.png", def.id));
        by_unit_id.insert(def.id.clone(), handle);
    }
    commands.insert_resource(PortraitAssets { by_unit_id });
}
