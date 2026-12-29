//! Client-side, cosmetic hit feedback inspired by BetterHitreg.
use mod_api::{
    self, ClientHost, CrosshairTarget, DrawContext, Flow, GuiLayer, GuiLayerDrawEvent,
    GuiLayerPlacement, Hooks, InteractionKey, InteractionKeyMappingTriggeredEvent,
    RegisterGuiLayersEvent, Registrar, RegistrationContext, SettingSpec, SoundPlay, SoundSource,
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const HUD_LAYER: &str = "better_hitreg_starling:hit_feedback";
const FEEDBACK_LIFETIME_MS: u64 = 850;

static HAS_FEEDBACK: AtomicBool = AtomicBool::new(false);
static LAST_FEEDBACK_MS: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
struct Mod;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        registrar
            .register_setting(
                SettingSpec::toggle("enabled", "setting.better_hitreg_starling.enabled", true)
                    .tooltip("setting.better_hitreg_starling.enabled.tooltip"),
            )
            .expect("valid enabled setting");
        registrar
            .register_setting(
                SettingSpec::toggle(
                    "show_feedback",
                    "setting.better_hitreg_starling.show_feedback",
                    true,
                )
                .tooltip("setting.better_hitreg_starling.show_feedback.tooltip"),
            )
            .expect("valid feedback setting");
        registrar
            .register_setting(
                SettingSpec::toggle(
                    "instant_sound",
                    "setting.better_hitreg_starling.instant_sound",
                    false,
                )
                .tooltip("setting.better_hitreg_starling.instant_sound.tooltip"),
            )
            .expect("valid sound setting");
        registrar
            .register_setting(
                SettingSpec::range(
                    "sound_volume",
                    "setting.better_hitreg_starling.sound_volume",
                    0.1,
                    1.0,
                    0.05,
                    0.55,
                )
                .tooltip("setting.better_hitreg_starling.sound_volume.tooltip"),
            )
            .expect("valid sound-volume setting");
        registrar
            .register_setting(
                SettingSpec::color(
                    "accent_color",
                    "setting.better_hitreg_starling.accent_color",
                    0x54E6D0,
                )
                .tooltip("setting.better_hitreg_starling.accent_color.tooltip"),
            )
            .expect("valid accent-color setting");
    }

    fn interaction_key_mapping_triggered(
        &self,
        host: &mut dyn ClientHost,
        event: &mut InteractionKeyMappingTriggeredEvent,
    ) -> Flow {
        if event.key != InteractionKey::Attack || !host.setting_bool("enabled").unwrap_or(true) {
            return Flow::Continue;
        }

        let Some(CrosshairTarget::Entity { point, .. }) = host.crosshair_target() else {
            return Flow::Continue;
        };

        HAS_FEEDBACK.store(true, Ordering::Relaxed);
        LAST_FEEDBACK_MS.store(host.millis(), Ordering::Relaxed);

        if host.setting_bool("instant_sound").unwrap_or(false) {
            let volume = host
                .setting_f64("sound_volume")
                .unwrap_or(0.55)
                .clamp(0.1, 1.0) as f32;
            let sound = SoundPlay::at(
                "minecraft:entity.player.attack.strong",
                SoundSource::Players,
                point,
            )
            .with_volume(volume);
            let _ = host.play_local_sound(&sound, 0);
        }

        Flow::Continue
    }

    fn register_gui_layers(&self, _: &RegistrationContext, event: &mut RegisterGuiLayersEvent<'_>) {
        event.layers.push(GuiLayer {
            id: HUD_LAYER.to_owned(),
            placement: GuiLayerPlacement::Above("minecraft:crosshair".to_owned()),
        });
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer != HUD_LAYER
            || !host.setting_bool("enabled").unwrap_or(true)
            || !host.setting_bool("show_feedback").unwrap_or(true)
            || !HAS_FEEDBACK.load(Ordering::Relaxed)
        {
            return;
        }

        let age = host
            .millis()
            .saturating_sub(LAST_FEEDBACK_MS.load(Ordering::Relaxed));
        let alpha = feedback_alpha(age);
        if alpha == 0 {
            HAS_FEEDBACK.store(false, Ordering::Relaxed);
            return;
        }

        draw_feedback_card(
            event.draw,
            host.setting_color("accent_color").unwrap_or(0x54E6D0),
            alpha,
        );
    }
}

fn feedback_alpha(age_ms: u64) -> u8 {
    if age_ms >= FEEDBACK_LIFETIME_MS {
        0
    } else {
        let remaining = FEEDBACK_LIFETIME_MS - age_ms;
        ((remaining * 230) / FEEDBACK_LIFETIME_MS) as u8
    }
}

fn draw_feedback_card(draw: &mut dyn DrawContext, accent: u32, alpha: u8) {
    let [screen_width, screen_height] = draw.size();
    let card_width = 176.0;
    let card_height = 36.0;
    let x = ((screen_width - card_width) / 2.0).max(4.0);
    let y = screen_height / 2.0 + 17.0;
    let fade = u32::from(alpha);
    let background = ((fade * 0xD9 / 255) << 24) | 0x101722;
    let accent_argb = (fade << 24) | (accent & 0x00FF_FFFF);
    let muted = ((fade * 180 / 255) << 24) | 0xB9C4D0;
    let white = (fade << 24) | 0xF5F8FC;

    draw.fill([x, y, card_width, card_height], background);
    draw.fill([x, y, card_width, 2.0], accent_argb);
    draw.fill([x, y, 3.0, card_height], accent_argb);
    draw.text("ATTACK PREVIEW", [x + 12.0, y + 6.0], white, true);
    draw.text_scaled(
        "LOCAL - NOT SERVER CONFIRMED",
        [x + 12.0, y + 20.0],
        0.8,
        muted,
        false,
    );
}

#[cfg(test)]
mod tests {
    use super::{FEEDBACK_LIFETIME_MS, feedback_alpha};

    #[test]
    fn feedback_fades_out_at_its_lifetime() {
        assert_eq!(feedback_alpha(0), 230);
        assert!(feedback_alpha(FEEDBACK_LIFETIME_MS / 2) > 0);
        assert_eq!(feedback_alpha(FEEDBACK_LIFETIME_MS), 0);
        assert_eq!(feedback_alpha(FEEDBACK_LIFETIME_MS + 1), 0);
    }
}
