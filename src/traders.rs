use eframe::egui;
use std::collections::BTreeMap;
#[path = "trader_assets.rs"]
mod assets;
struct TraderAsset {
    name: &'static str,
    source: &'static str,
    bytes: &'static [u8],
}
#[derive(Default)]
pub struct TraderPortraits {
    textures: BTreeMap<&'static str, Option<egui::TextureHandle>>,
}
impl TraderPortraits {
    pub fn image(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::Image<'static>> {
        let asset = assets::ASSETS.iter().find(|asset| asset.name == name)?;
        let texture = self
            .textures
            .entry(asset.name)
            .or_insert_with(|| {
                let image = image::load_from_memory(asset.bytes).ok()?.into_rgba8();
                if image.width() > 160 || image.height() > 160 {
                    return None;
                }
                let size = [image.width() as usize, image.height() as usize];
                Some(ctx.load_texture(
                    format!("trader_{}", asset.name),
                    egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
                    egui::TextureOptions::LINEAR,
                ))
            })
            .as_ref()?;
        let size = texture.size_vec2();
        let scale = (72.0 / size.x).min(72.0 / size.y);
        Some(egui::Image::new((texture.id(), size * scale)))
    }
    pub fn source(name: &str) -> Option<&'static str> {
        assets::ASSETS
            .iter()
            .find(|asset| asset.name == name)
            .map(|asset| asset.source)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portraits_cover_all_catalog_traders_and_stay_small() {
        let mut state = crate::model::State::default();
        crate::catalog::install(&mut state).unwrap();
        for entry in state.profiles[0]
            .entries
            .iter()
            .filter(|e| !e.trader.is_empty())
        {
            assert!(assets::ASSETS
                .iter()
                .any(|asset| asset.name == entry.trader));
        }
        let mut total = 0;
        for asset in assets::ASSETS {
            let image = image::load_from_memory(asset.bytes).unwrap();
            assert!(image.width() <= 160 && image.height() <= 160);
            total += image.width() * image.height() * 4;
            assert!(asset
                .source
                .starts_with("https://escapefromtarkov.fandom.com/"));
        }
        assert!(total <= 11 * 160 * 160 * 4);
    }
}
