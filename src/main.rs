#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod analyzer;
mod demo;
mod exif_reader;
mod font_engine;
mod layout;
mod logos;
mod model;
mod presets;
mod renderer;
mod ui;
mod watermark;
mod wechat;
mod worker;

use eframe::egui;
use std::sync::Arc;

/// 加载内置应用图标供任务栏与窗口标题栏使用
fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../build/icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

/// 注册系统 CJK 字体，确保中文界面清晰锐利
fn setup_ui_fonts(ctx: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    if let Some(cjk_bytes) = font_engine::load_ui_cjk_font_bytes() {
        defs.font_data.insert(
            "system_cjk".to_string(),
            Arc::new(egui::FontData::from_owned(cjk_bytes)),
        );
        if let Some(list) = defs.families.get_mut(&egui::FontFamily::Proportional) {
            list.insert(0, "system_cjk".to_string());
        }
        if let Some(list) = defs.families.get_mut(&egui::FontFamily::Monospace) {
            list.push("system_cjk".to_string());
        }
    }
    ctx.set_fonts(defs);
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("FrameCraft")
        .with_inner_size([1380.0, 880.0])
        .with_min_inner_size([1020.0, 660.0])
        .with_drag_and_drop(true);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "FrameCraft",
        options,
        Box::new(|cc| {
            setup_ui_fonts(&cc.egui_ctx);
            Ok(Box::new(ui::FrameCraftApp::new(cc)))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{LogoId, LogoTone, WeChatConfig, WeChatMode};
    use std::time::Instant;

    #[test]
    fn test_all_presets_watermarks_logos_and_wechat() {
        let demos = demo::create_demo_photos();
        assert_eq!(demos.len(), 4);

        // 1. 校验 16 个官方矢量 Logo 在原色/单色 & 深浅底模式下均可光栅化
        for info in logos::LOGO_LIST {
            if matches!(info.id, LogoId::Auto | LogoId::None | LogoId::Custom) {
                continue;
            }
            for tone in [LogoTone::Brand, LogoTone::Monochrome] {
                for dark in [false, true] {
                    let res = logos::rasterize_logo(info.id, info.id, dark, tone, 48, None);
                    assert!(res.is_some(), "Logo {:?} ({:?}, dark={}) 渲染失败", info.id, tone, dark);
                }
            }
        }

        // 2. 校验 22 套边框预设（且默认均为官方原色标）
        let border_presets = presets::all_border_presets();
        assert_eq!(border_presets.len(), 22);
        let t0 = Instant::now();
        for p in &border_presets {
            let mut s = model::FrameSettings::default();
            (p.apply)(&mut s);
            assert_eq!(s.logo_tone, LogoTone::Brand, "预设 {} 非默认原色标", p.name);
            let out = renderer::render_photo(&demos[0], &s, true);
            assert!(out.image.width() > 200 && out.image.height() > 200);
        }
        let avg_preset_ms = t0.elapsed().as_secs_f64() * 1000.0 / border_presets.len() as f64;
        println!("[性能] 22 套边框预设代理渲染平均耗时: {:.1} ms/张", avg_preset_ms);

        // 3. 校验 15 套水印样式（纯水印无边框模式）
        let t1 = Instant::now();
        for wm in presets::WATERMARK_CATALOG {
            let mut s = model::FrameSettings::default();
            s.frame_enabled = false;
            s.watermark.enabled = true;
            s.watermark.style = wm.style;
            let out = renderer::render_photo(&demos[1], &s, true);
            assert_eq!(out.image.width(), demos[1].proxy_image.width());
            assert_eq!(out.image.height(), demos[1].proxy_image.height());
        }
        let avg_wm_ms = t1.elapsed().as_secs_f64() * 1000.0 / presets::WATERMARK_CATALOG.len() as f64;
        println!("[性能] 15 套纯水印代理渲染平均耗时: {:.1} ms/张", avg_wm_ms);

        // 4. 校验微信朋友圈防压缩规则（标准1080 / 2:1长图 / 横图黑边伪装）
        let full_render = renderer::render_photo(&demos[0], &model::FrameSettings::default(), false);
        let mut cfg = WeChatConfig::default();
        cfg.mode = WeChatMode::Standard1080;
        cfg.target_kb = 680;
        let (b1, s1) = wechat::encode_for_export(&full_render.image, &cfg).expect("标准1080编码失败");
        assert!(s1.width.min(s1.height) <= 1080);
        assert!(b1.len() <= 680 * 1024 + 4096);
        println!(
            "[防压-标准1080] {}x{} -> {:.1} KB ({})",
            s1.width,
            s1.height,
            b1.len() as f64 / 1024.0,
            s1.note
        );

        cfg.mode = WeChatMode::LandscapeBlackBar2x1;
        let (b2, s2) = wechat::encode_for_export(&full_render.image, &cfg).expect("黑边伪装编码失败");
        assert!(s2.height as f64 / s2.width as f64 >= 2.0);
        println!(
            "[防压-黑边伪装] {}x{} -> {:.1} KB ({})",
            s2.width,
            s2.height,
            b2.len() as f64 / 1024.0,
            s2.note
        );

        // 校验 2.35:1 宽幅长图模式
        let wide_render = renderer::render_photo(&demos[2], &model::FrameSettings::default(), false);
        cfg.mode = WeChatMode::Long2x1;
        let (b3, s3) = wechat::encode_for_export(&wide_render.image, &cfg).expect("2:1长图编码失败");
        assert!(s3.width.max(s3.height) <= 4524);
        assert!(s3.width.min(s3.height) <= 2262);
        println!(
            "[防压-2:1长图] {}x{} -> {:.1} KB ({})",
            s3.width,
            s3.height,
            b3.len() as f64 / 1024.0,
            s3.note
        );
    }
}
