use crate::analyzer::{analyze_tone, classify_aspect, describe_aspect, format_ratio_label};
use crate::demo::{create_demo_photos, make_proxy};
use crate::exif_reader::{detect_brand_logo, parse_exif_from_path};
use crate::logos::{render_logo_thumbnail, LOGO_LIST};
use crate::model::{
    BgMode, BorderDensity, Composition, DateFormat, DecorationStyle, ExportFormat, FontTheme,
    FrameSettings, FrameStyle, LogoId, LogoTone, PhotoItem, SeparatorStyle, StudioMode,
    TargetAspect, WatermarkColorMode, WatermarkPos, WatermarkStyle, WeChatConfig, WeChatMode,
};
use crate::presets::{all_border_presets, apply_preset_by_id, PresetGroup, WmGroup, WATERMARK_CATALOG};
use crate::renderer::render_photo;
use crate::wechat::{encode_for_export, ExportSummary};
use crate::worker::{export_batch_to_dir, export_single_to_path, PreviewJob, PreviewWorker};
use egui::{
    Align, Color32, ColorImage, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Sense,
    Stroke, TextureHandle, TextureOptions, Vec2,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

// 暗房中性灰阶调色板（克制、无发光霓虹、去 AI 感）
const BG_STAGE: Color32 = Color32::from_rgb(18, 18, 20);
const BG_PANEL: Color32 = Color32::from_rgb(26, 26, 29);
const BG_BAR: Color32 = Color32::from_rgb(22, 22, 25);
const BG_CARD: Color32 = Color32::from_rgb(33, 33, 37);
const BG_ACTIVE: Color32 = Color32::from_rgb(47, 48, 54);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(46, 46, 52);
const BORDER_ACTIVE: Color32 = Color32::from_rgb(122, 126, 138);
const TEXT_MAIN: Color32 = Color32::from_rgb(230, 230, 234);
const TEXT_MUTED: Color32 = Color32::from_rgb(142, 143, 152);
const ACCENT_LINE: Color32 = Color32::from_rgb(198, 174, 132); // 极克制低饱和暖金细线

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrameTab {
    Style,
    Layout,
    Logo,
    Exif,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WmTab {
    Style,
    Adjust,
}

pub struct FrameCraftApp {
    mode: StudioMode,
    frame_tab: FrameTab,
    wm_tab: WmTab,
    preset_group: PresetGroup,
    wm_group: WmGroup,

    photos: Vec<PhotoItem>,
    selected_idx: usize,
    next_id: u64,

    global_settings: FrameSettings,
    per_photo_scope: bool,
    wechat: WeChatConfig,

    show_original: bool,
    worker: PreviewWorker,
    render_seq: u64,
    dirty_preview: bool,

    preview_tex: Option<TextureHandle>,
    orig_tex: Option<TextureHandle>,
    orig_photo_id: Option<u64>,
    thumb_cache: HashMap<u64, TextureHandle>,
    logo_thumb_cache: HashMap<LogoId, TextureHandle>,

    out_w: u32,
    out_h: u32,
    adaptation_note: Option<String>,
    wechat_probe: Option<ExportSummary>,
    status_msg: Option<(String, Instant)>,
}

impl FrameCraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_darkroom_theme(&cc.egui_ctx);

        let photos = create_demo_photos();
        let worker = PreviewWorker::spawn(cc.egui_ctx.clone());

        let mut app = Self {
            mode: StudioMode::Frame,
            frame_tab: FrameTab::Style,
            wm_tab: WmTab::Style,
            preset_group: PresetGroup::All,
            wm_group: WmGroup::All,

            photos,
            selected_idx: 0,
            next_id: 100,

            global_settings: FrameSettings::default(),
            per_photo_scope: false,
            wechat: WeChatConfig::default(),

            show_original: false,
            worker,
            render_seq: 0,
            dirty_preview: true,

            preview_tex: None,
            orig_tex: None,
            orig_photo_id: None,
            thumb_cache: HashMap::new(),
            logo_thumb_cache: HashMap::new(),

            out_w: 0,
            out_h: 0,
            adaptation_note: None,
            wechat_probe: None,
            status_msg: None,
        };
        app.preload_logo_thumbs(&cc.egui_ctx);
        app
    }

    fn preload_logo_thumbs(&mut self, ctx: &egui::Context) {
        for info in LOGO_LIST {
            if let Some(img) = render_logo_thumbnail(info.id, 96, 36) {
                let ci = ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    img.as_raw(),
                );
                let tex = ctx.load_texture(format!("logo_{:?}", info.id), ci, TextureOptions::LINEAR);
                self.logo_thumb_cache.insert(info.id, tex);
            }
        }
    }

    fn notify(&mut self, msg: impl Into<String>) {
        self.status_msg = Some((msg.into(), Instant::now()));
    }

    fn current_photo(&self) -> Option<&PhotoItem> {
        self.photos.get(self.selected_idx)
    }

    fn effective_settings(&self) -> FrameSettings {
        if let Some(p) = self.current_photo() {
            if let Some(ref ov) = p.override_settings {
                return ov.clone();
            }
        }
        self.global_settings.clone()
    }

    /// 统一修改配置（自动遵循全局 / 单图作用域并触发异步重绘）
    fn mutate_settings(&mut self, f: impl FnOnce(&mut FrameSettings)) {
        if self.per_photo_scope {
            if let Some(p) = self.photos.get_mut(self.selected_idx) {
                let target = p.override_settings.get_or_insert_with(|| self.global_settings.clone());
                f(target);
            }
        } else {
            f(&mut self.global_settings);
        }
        self.dirty_preview = true;
        self.wechat_probe = None;
    }

    fn import_paths(&mut self, paths: Vec<PathBuf>) {
        let mut added = 0usize;
        let mut newly = Vec::new();
        for path in paths {
            let Ok(dyn_img) = image::open(&path) else {
                continue;
            };
            let full = dyn_img.to_rgba8();
            let (w, h) = full.dimensions();
            let proxy = make_proxy(&full, 1180);
            let (exif, detected_logo) = parse_exif_from_path(&path);
            let bucket = classify_aspect(w, h);
            let tone = analyze_tone(&proxy, bucket, &exif.make);
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("image.jpg")
                .to_string();
            self.next_id += 1;
            newly.push(PhotoItem {
                id: self.next_id,
                name,
                path: Some(path),
                full_image: Arc::new(full),
                proxy_image: Arc::new(proxy),
                width: w,
                height: h,
                aspect_bucket: bucket,
                exif,
                detected_logo,
                tone,
                override_settings: None,
                is_demo: false,
            });
            added += 1;
        }
        if added > 0 {
            let only_demo = self.photos.iter().all(|p| p.is_demo);
            if only_demo {
                self.photos = newly;
                self.thumb_cache.clear();
                self.selected_idx = 0;
            } else {
                self.selected_idx = self.photos.len();
                self.photos.extend(newly);
            }
            self.dirty_preview = true;
            self.wechat_probe = None;
            self.notify(format!("已导入 {} 张照片", added));
        }
    }

    fn trigger_import_dialog(&mut self) {
        if let Some(files) = rfd::FileDialog::new()
            .add_filter("图片文件", &["jpg", "jpeg", "png", "webp", "bmp", "tif", "tiff"])
            .pick_files()
        {
            self.import_paths(files);
        }
    }

    fn smart_match_all(&mut self) {
        let n = self.photos.len();
        for p in &mut self.photos {
            let mut s = p.override_settings.clone().unwrap_or_else(|| self.global_settings.clone());
            apply_preset_by_id(&mut s, &p.tone.recommended_preset);
            p.override_settings = Some(s);
        }
        self.per_photo_scope = true;
        self.dirty_preview = true;
        self.notify(format!("已为全部 {} 张照片按影调匹配风格", n));
    }

    fn run_export_single(&mut self) {
        let Some(photo) = self.current_photo().cloned() else {
            return;
        };
        let ext = if self.wechat.mode != WeChatMode::Off || self.wechat.format == ExportFormat::Jpeg {
            "jpg"
        } else {
            "png"
        };
        let stem = photo.name.rsplit_once('.').map(|(a, _)| a).unwrap_or(&photo.name);
        let default_name = format!("{}{}.{}", stem, self.wechat.filename_suffix, ext);

        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("输出图片", &[ext])
            .save_file()
        {
            match export_single_to_path(&photo, &self.global_settings, &self.wechat, &path) {
                Ok(sum) => {
                    self.notify(format!(
                        "已保存 {}×{} · {:.0} KB ({})",
                        sum.width,
                        sum.height,
                        sum.bytes as f64 / 1024.0,
                        sum.note
                    ));
                    self.wechat_probe = Some(sum);
                }
                Err(e) => self.notify(e),
            }
        }
    }

    fn run_export_batch(&mut self) {
        if self.photos.is_empty() {
            return;
        }
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            let t0 = Instant::now();
            match export_batch_to_dir(&self.photos, &self.global_settings, &self.wechat, &dir) {
                Ok(list) => {
                    let avg_kb = list.iter().map(|(_, s)| s.bytes).sum::<usize>() as f64
                        / list.len().max(1) as f64
                        / 1024.0;
                    self.notify(format!(
                        "批量导出完成：{} 张 · 平均 {:.0} KB · 用时 {:.2}s",
                        list.len(),
                        avg_kb,
                        t0.elapsed().as_secs_f32()
                    ));
                }
                Err(e) => self.notify(e),
            }
        }
    }

    fn probe_wechat_size(&mut self) {
        let Some(photo) = self.current_photo().cloned() else {
            return;
        };
        let settings = self.effective_settings();
        let rendered = render_photo(&photo, &settings, false);
        match encode_for_export(&rendered.image, &self.wechat) {
            Ok((_, sum)) => {
                self.wechat_probe = Some(sum);
            }
            Err(e) => self.notify(e),
        }
    }
}

impl eframe::App for FrameCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. 支持外部拖入图片文件
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.import_paths(dropped);
        }

        // 2. 快捷键：空格键对比原图，左右键切图（输入框未聚焦时）
        if !ctx.wants_keyboard_input() {
            self.show_original = ctx.input(|i| i.key_down(egui::Key::Space));
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowDown))
                && !self.photos.is_empty()
            {
                self.selected_idx = (self.selected_idx + 1) % self.photos.len();
                self.dirty_preview = true;
                self.wechat_probe = None;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowUp))
                && !self.photos.is_empty()
            {
                self.selected_idx = (self.selected_idx + self.photos.len() - 1) % self.photos.len();
                self.dirty_preview = true;
                self.wechat_probe = None;
            }
        }

        // 3. 派发异步后台预览任务（无阻塞主线程）
        if self.dirty_preview {
            self.dirty_preview = false;
            if let Some(photo) = self.current_photo().cloned() {
                let settings = self.effective_settings();
                self.render_seq += 1;
                self.worker.request(PreviewJob {
                    seq: self.render_seq,
                    photo,
                    settings,
                });
            }
        }

        // 4. 接收最新渲染成品并刷新 GPU 纹理
        if let Some(res) = self.worker.poll_latest() {
            self.out_w = res.out_w;
            self.out_h = res.out_h;
            self.adaptation_note = res.adaptation_note;
            let ci = ColorImage::from_rgba_unmultiplied(
                [res.image.width() as usize, res.image.height() as usize],
                res.image.as_raw(),
            );
            self.preview_tex = Some(ctx.load_texture("preview_canvas", ci, TextureOptions::LINEAR));
        }

        // 同步原图对比纹理
        let pending_orig = self.current_photo().and_then(|photo| {
            if self.orig_photo_id != Some(photo.id) {
                let ci = ColorImage::from_rgba_unmultiplied(
                    [photo.proxy_image.width() as usize, photo.proxy_image.height() as usize],
                    photo.proxy_image.as_raw(),
                );
                Some((photo.id, ci))
            } else {
                None
            }
        });
        if let Some((pid, ci)) = pending_orig {
            self.orig_tex = Some(ctx.load_texture("orig_preview", ci, TextureOptions::LINEAR));
            self.orig_photo_id = Some(pid);
        }

        // ================= 顶部工具栏（克制专业暗房风） =================
        egui::TopBottomPanel::top("top_bar")
            .exact_height(46.0)
            .frame(
                Frame::new()
                    .fill(BG_BAR)
                    .inner_margin(Margin::symmetric(14, 0))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("FrameCraft").size(14.5).strong().color(TEXT_MAIN));
                    ui.add_space(10.0);

                    // 三大核心工作区切换（边框 / 水印 / 朋友圈防压）
                    let eff = self.effective_settings();
                    mode_btn(ui, "边框", self.mode == StudioMode::Frame, eff.frame_enabled, || {
                        self.mode = StudioMode::Frame;
                    });
                    mode_btn(ui, "水印", self.mode == StudioMode::Watermark, eff.watermark.enabled, || {
                        self.mode = StudioMode::Watermark;
                    });
                    mode_btn(
                        ui,
                        "朋友圈防压",
                        self.mode == StudioMode::WeChat,
                        self.wechat.mode != WeChatMode::Off,
                        || self.mode = StudioMode::WeChat,
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // 主操作按钮：低饱和柔和象牙白，避免刺眼亮黄 AI 感
                        let batch_btn = egui::Button::new(
                            RichText::new(format!("批量导出 ({})", self.photos.len()))
                                .size(12.0)
                                .strong()
                                .color(Color32::from_rgb(18, 18, 20)),
                        )
                        .fill(Color32::from_rgb(228, 228, 232))
                        .corner_radius(CornerRadius::same(4))
                        .min_size(Vec2::new(92.0, 28.0));
                        if ui.add_enabled(!self.photos.is_empty(), batch_btn).clicked() {
                            self.run_export_batch();
                        }

                        if flat_btn(ui, "导出当前", false).clicked() {
                            self.run_export_single();
                        }

                        let cmp_resp = ui.add(
                            egui::Button::new(RichText::new("原图对比").size(12.0).color(TEXT_MAIN))
                                .fill(if self.show_original { BG_ACTIVE } else { BG_CARD })
                                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                                .corner_radius(CornerRadius::same(4))
                                .min_size(Vec2::new(68.0, 28.0)),
                        );
                        if cmp_resp.is_pointer_button_down_on() {
                            self.show_original = true;
                        }

                        if flat_btn(ui, "按影调适配", false).clicked() {
                            self.smart_match_all();
                        }

                        if flat_btn(ui, "导入照片", false).clicked() {
                            self.trigger_import_dialog();
                        }
                    });
                });
            });

        // ================= 左侧胶片队列 =================
        egui::SidePanel::left("filmstrip")
            .exact_width(196.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::same(10))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                let drop_btn = egui::Button::new(
                    RichText::new("+ 导入或拖入照片").size(12.0).color(TEXT_MAIN),
                )
                .fill(BG_CARD)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .corner_radius(CornerRadius::same(4))
                .min_size(Vec2::new(ui.available_width(), 32.0));
                if ui.add(drop_btn).clicked() {
                    self.trigger_import_dialog();
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("队列 {}", self.photos.len()))
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                    if self.photos.iter().any(|p| p.is_demo) {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new("示例").size(10.5).color(TEXT_MUTED));
                        });
                    }
                });
                ui.add_space(6.0);

                let mut remove_idx: Option<usize> = None;
                let mut select_new: Option<usize> = None;

                ScrollArea::vertical().show(ui, |ui| {
                    for (idx, p) in self.photos.iter().enumerate() {
                        let tex = self.thumb_cache.entry(p.id).or_insert_with(|| {
                            let sm = make_proxy(&p.proxy_image, 220);
                            let ci = ColorImage::from_rgba_unmultiplied(
                                [sm.width() as usize, sm.height() as usize],
                                sm.as_raw(),
                            );
                            ctx.load_texture(format!("thumb_{}", p.id), ci, TextureOptions::LINEAR)
                        });

                        let active = idx == self.selected_idx;
                        let card_resp = Frame::new()
                            .fill(if active { BG_ACTIVE } else { BG_CARD })
                            .stroke(Stroke::new(1.0_f32, if active { BORDER_ACTIVE } else { BORDER_SUBTLE }))
                            .corner_radius(CornerRadius::same(4))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                let aspect = tex.size_vec2().x / tex.size_vec2().y.max(1.0);
                                let box_h = 84.0;
                                let draw_w = (box_h * aspect).min(ui.available_width());
                                let draw_h = (draw_w / aspect).min(box_h);
                                ui.vertical_centered(|ui| {
                                    ui.image((tex.id(), Vec2::new(draw_w, draw_h)));
                                });
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    let title = if p.exif.model.is_empty() {
                                        p.name.as_str()
                                    } else {
                                        p.exif.model.as_str()
                                    };
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(title).size(11.0).color(TEXT_MAIN),
                                        )
                                        .truncate(),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    let ratio = format_ratio_label(p.width, p.height);
                                    let sub = if p.override_settings.is_some() {
                                        format!("{} · 独立", ratio)
                                    } else {
                                        format!("{} · {}", ratio, p.tone.mood_tag)
                                    };
                                    ui.label(RichText::new(sub).size(10.0).color(TEXT_MUTED));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .small_button(RichText::new("×").size(11.0).color(TEXT_MUTED))
                                            .clicked()
                                        {
                                            remove_idx = Some(idx);
                                        }
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click());

                        if card_resp.clicked() {
                            select_new = Some(idx);
                        }
                        ui.add_space(6.0);
                    }
                });

                if let Some(i) = select_new {
                    if i != self.selected_idx {
                        self.selected_idx = i;
                        self.dirty_preview = true;
                        self.wechat_probe = None;
                    }
                }
                if let Some(i) = remove_idx {
                    let id = self.photos[i].id;
                    self.photos.remove(i);
                    self.thumb_cache.remove(&id);
                    if self.selected_idx >= self.photos.len() && !self.photos.is_empty() {
                        self.selected_idx = self.photos.len() - 1;
                    }
                    self.dirty_preview = true;
                }
            });

        // ================= 右侧专业控制面板 =================
        egui::SidePanel::right("inspector")
            .exact_width(356.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(BG_PANEL)
                    .inner_margin(Margin::same(12))
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                match self.mode {
                    StudioMode::Frame => self.ui_frame_studio(ui),
                    StudioMode::Watermark => self.ui_watermark_studio(ui),
                    StudioMode::WeChat => self.ui_wechat_studio(ui),
                }
            });

        // ================= 中央中性灰暗房预览舞台 =================
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_STAGE).inner_margin(Margin::same(12)))
            .show(ctx, |ui| {
                // 顶部极简技术信息行（无花哨徽章）
                if let Some(photo) = self.current_photo() {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(describe_aspect(photo.aspect_bucket, photo.width, photo.height))
                                .size(11.5)
                                .color(TEXT_MAIN),
                        );
                        if let Some(ref note) = self.adaptation_note {
                            ui.label(RichText::new("  |  ").size(11.0).color(BORDER_ACTIVE));
                            ui.label(RichText::new(note).size(11.0).color(TEXT_MUTED));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if self.out_w > 0 {
                                let out_ratio = format_ratio_label(self.out_w, self.out_h);
                                ui.label(
                                    RichText::new(format!(
                                        "{}×{}  →  {}×{} ({})",
                                        photo.width, photo.height, self.out_w, self.out_h, out_ratio
                                    ))
                                    .size(11.0)
                                    .monospace()
                                    .color(TEXT_MUTED),
                                );
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(8.0);
                }

                // 居中画布展示区
                let avail = ui.available_size();
                let tex_opt = if self.show_original {
                    self.orig_tex.as_ref()
                } else {
                    self.preview_tex.as_ref()
                };

                if let Some(tex) = tex_opt {
                    let ts = tex.size_vec2();
                    let scale = ((avail.x - 16.0) / ts.x.max(1.0))
                        .min((avail.y - 36.0) / ts.y.max(1.0))
                        .min(1.0);
                    let draw_sz = Vec2::new(ts.x * scale, ts.y * scale);

                    ui.centered_and_justified(|ui| {
                        ui.image((tex.id(), draw_sz));
                    });
                } else {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new("拖入照片开始编辑").size(13.0).color(TEXT_MUTED));
                    });
                }

                // 底部轻量状态反馈（3 秒自动淡出）
                if let Some((ref msg, t)) = self.status_msg {
                    if t.elapsed().as_secs() < 5 {
                        egui::Area::new(egui::Id::new("toast_bar"))
                            .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -14.0))
                            .show(ctx, |ui| {
                                Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(28, 29, 34, 240))
                                    .stroke(Stroke::new(1.0_f32, BORDER_ACTIVE))
                                    .corner_radius(CornerRadius::same(4))
                                    .inner_margin(Margin::symmetric(12, 6))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(msg).size(11.5).color(TEXT_MAIN));
                                    });
                            });
                    }
                }
            });
    }
}

// =============================================================================
// 右侧三大工作区面板实现
// =============================================================================
impl FrameCraftApp {
    fn ui_scope_bar(&mut self, ui: &mut egui::Ui) {
        let has_override = self.current_photo().map(|p| p.override_settings.is_some()).unwrap_or(false);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - if has_override { 46.0 } else { 6.0 }) * 0.5;
            if seg_btn(ui, "全局统一", !self.per_photo_scope, w).clicked() {
                self.per_photo_scope = false;
            }
            let cur_lbl = if has_override { "仅当前图 •" } else { "仅当前图" };
            if seg_btn(ui, cur_lbl, self.per_photo_scope, w).clicked() {
                self.per_photo_scope = true;
            }
            if has_override {
                if ui.small_button(RichText::new("重置").size(11.0).color(TEXT_MUTED)).clicked() {
                    if let Some(p) = self.photos.get_mut(self.selected_idx) {
                        p.override_settings = None;
                    }
                    self.per_photo_scope = false;
                    self.dirty_preview = true;
                }
            }
        });
        ui.add_space(6.0);
    }

    /// 工作区一：艺术边框
    fn ui_frame_studio(&mut self, ui: &mut egui::Ui) {
        self.ui_scope_bar(ui);

        let eff = self.effective_settings();
        ui.horizontal(|ui| {
            ui.label(RichText::new("启用边框").size(12.0).color(TEXT_MAIN));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut enabled = eff.frame_enabled;
                if ui.checkbox(&mut enabled, "").changed() {
                    self.mutate_settings(|s| s.frame_enabled = enabled);
                }
            });
        });
        ui.add_space(6.0);

        // 4 个简洁子标签
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 18.0) / 4.0;
            if seg_btn(ui, "风格", self.frame_tab == FrameTab::Style, w).clicked() {
                self.frame_tab = FrameTab::Style;
            }
            if seg_btn(ui, "比例", self.frame_tab == FrameTab::Layout, w).clicked() {
                self.frame_tab = FrameTab::Layout;
            }
            if seg_btn(ui, "Logo", self.frame_tab == FrameTab::Logo, w).clicked() {
                self.frame_tab = FrameTab::Logo;
            }
            if seg_btn(ui, "EXIF", self.frame_tab == FrameTab::Exif, w).clicked() {
                self.frame_tab = FrameTab::Exif;
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(8.0);

        ScrollArea::vertical()
            .id_salt("frame_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 6.0).max(200.0));
                match self.frame_tab {
                    FrameTab::Style => self.ui_frame_style_tab(ui, &eff),
                    FrameTab::Layout => self.ui_frame_layout_tab(ui, &eff),
                    FrameTab::Logo => self.ui_frame_logo_tab(ui, &eff),
                    FrameTab::Exif => self.ui_frame_exif_tab(ui, &eff),
                }
            });
    }

    fn ui_frame_style_tab(&mut self, ui: &mut egui::Ui, eff: &FrameSettings) {
        // 原片影调与色卡（克制单行展示，无 AI 营销文案）
        if let Some(photo) = self.current_photo().cloned() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("影调：{}", photo.tone.mood_tag)).size(11.0).color(TEXT_MUTED));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if eff.preset_id != photo.tone.recommended_preset {
                        if ui.small_button(RichText::new("应用推荐").size(10.5).color(ACCENT_LINE)).clicked() {
                            let rec = photo.tone.recommended_preset.clone();
                            self.mutate_settings(|s| apply_preset_by_id(s, &rec));
                        }
                    }
                    for &c in photo.tone.palette_swatches.iter().rev() {
                        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::click());
                        ui.painter().circle_filled(rect.center(), 5.5, Color32::from_rgb(c[0], c[1], c[2]));
                        ui.painter().circle_stroke(rect.center(), 5.5, Stroke::new(1.0_f32, BORDER_ACTIVE));
                        if resp.clicked() {
                            self.mutate_settings(|s| {
                                s.bg_mode = BgMode::Custom;
                                s.bg_color = c;
                            });
                        }
                    }
                });
            });
            ui.add_space(8.0);
        }

        // 分类筛选
        ui.horizontal_wrapped(|ui| {
            for (g, lbl) in [
                (PresetGroup::All, "全部"),
                (PresetGroup::Brand, "品牌"),
                (PresetGroup::Gallery, "画廊"),
                (PresetGroup::Modern, "玻璃"),
                (PresetGroup::Editorial, "画册"),
                (PresetGroup::Film, "胶片"),
            ] {
                if chip_btn(ui, lbl, self.preset_group == g).clicked() {
                    self.preset_group = g;
                }
            }
        });
        ui.add_space(8.0);

        // 22 套边框模板 2 列网格（使用 columns 确保卡片纵向排版且严格不越界）
        let presets = all_border_presets();
        let filtered: Vec<_> = presets
            .into_iter()
            .filter(|p| self.preset_group == PresetGroup::All || p.group == self.preset_group)
            .collect();

        for pair in filtered.chunks(2) {
            ui.columns(2, |cols| {
                for (ci, p) in pair.iter().enumerate() {
                    let active = eff.preset_id == p.id && eff.frame_enabled;
                    let resp = Frame::new()
                        .fill(if active { BG_ACTIVE } else { BG_CARD })
                        .stroke(Stroke::new(1.0_f32, if active { ACCENT_LINE } else { BORDER_SUBTLE }))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::symmetric(8, 7))
                        .show(&mut cols[ci], |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(RichText::new(p.name).size(12.0).color(TEXT_MAIN))
                                        .truncate(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    for c in p.swatch.iter().rev() {
                                        let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                        ui.painter().circle_filled(
                                            r.center(),
                                            3.5,
                                            Color32::from_rgb(c[0], c[1], c[2]),
                                        );
                                    }
                                });
                            });
                            ui.add_space(2.0);
                            ui.add(
                                egui::Label::new(RichText::new(p.tag).size(10.0).color(TEXT_MUTED))
                                    .truncate(),
                            );
                        })
                        .response
                        .interact(Sense::click());

                    if resp.clicked() {
                        let pid = p.id;
                        self.mutate_settings(|s| apply_preset_by_id(s, pid));
                    }
                }
            });
            ui.add_space(5.0);
        }

        ui.add_space(10.0);
        section_title(ui, "结构形态");
        let styles = [
            (FrameStyle::FourSided, "四边均衡"),
            (FrameStyle::BottomBar, "经典底栏"),
            (FrameStyle::GalleryFrame, "画廊实框"),
            (FrameStyle::MuseumMat, "画廊卡纸"),
            (FrameStyle::GlassCard, "液态玻璃"),
            (FrameStyle::AmbientBlur, "高斯光韵"),
            (FrameStyle::MagazineCover, "画报杂志"),
            (FrameStyle::EditorialOffset, "画册错落"),
            (FrameStyle::GallerySide, "东方竖栏"),
            (FrameStyle::PostageStamp, "旅行邮票"),
            (FrameStyle::NatGeoPortal, "国家地理"),
            (FrameStyle::FilmRebate, "暗房胶片"),
            (FrameStyle::ViewfinderHud, "取景器"),
            (FrameStyle::CinemaLetterbox, "宽银幕"),
            (FrameStyle::PolaroidPrint, "拍立得"),
            (FrameStyle::OverlayGlass, "画内浮标"),
        ];
        ui.horizontal_wrapped(|ui| {
            for (st, lbl) in styles {
                if chip_btn(ui, lbl, eff.frame_style == st).clicked() {
                    self.mutate_settings(|s| {
                        s.frame_enabled = true;
                        s.frame_style = st;
                    });
                }
            }
        });

        ui.add_space(10.0);
        if matches!(eff.frame_style, FrameStyle::AmbientBlur | FrameStyle::GlassCard) {
            section_title(ui, "模糊底衬");
            let mut br = eff.blur_radius;
            if slider_row(ui, "模糊强度", &mut br, 20.0..=100.0, "%") {
                self.mutate_settings(|s| s.blur_radius = br);
            }
            let mut bb = eff.blur_brightness * 100.0;
            if slider_row(ui, "底衬明度", &mut bb, 35.0..=110.0, "%") {
                self.mutate_settings(|s| s.blur_brightness = bb / 100.0);
            }
        } else {
            section_title(ui, "底色策略");
            ui.horizontal_wrapped(|ui| {
                for (m, lbl) in [
                    (BgMode::Preset, "预设纸色"),
                    (BgMode::AutoLuminance, "随明暗黑白"),
                    (BgMode::AutoTint, "莫兰迪同色"),
                    (BgMode::Custom, "自定义"),
                ] {
                    if chip_btn(ui, lbl, eff.bg_mode == m).clicked() {
                        self.mutate_settings(|s| s.bg_mode = m);
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for c in [
                    [248u8, 247, 244],
                    [243, 239, 230],
                    [232, 236, 239],
                    [26, 27, 31],
                    [12, 13, 16],
                ] {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                    ui.painter().circle_filled(r.center(), 8.5, Color32::from_rgb(c[0], c[1], c[2]));
                    ui.painter().circle_stroke(r.center(), 8.5, Stroke::new(1.0_f32, BORDER_ACTIVE));
                    if resp.clicked() {
                        self.mutate_settings(|s| {
                            s.bg_mode = BgMode::Custom;
                            s.bg_color = c;
                        });
                    }
                }
                let mut col = eff.bg_color;
                if ui.color_edit_button_srgb(&mut col).changed() {
                    self.mutate_settings(|s| {
                        s.bg_mode = BgMode::Custom;
                        s.bg_color = col;
                    });
                }
            });
        }
    }

    fn ui_frame_layout_tab(&mut self, ui: &mut egui::Ui, eff: &FrameSettings) {
        let mut adapt = eff.auto_adapt_aspect;
        if ui.checkbox(&mut adapt, "多比例自动适配（横/竖/宽银幕/9:16）").changed() {
            self.mutate_settings(|s| s.auto_adapt_aspect = adapt);
        }
        ui.add_space(8.0);

        section_title(ui, "输出画幅");
        ui.horizontal_wrapped(|ui| {
            for (ar, lbl) in [
                (TargetAspect::Original, "原比例"),
                (TargetAspect::R3x4, "3:4 小红书"),
                (TargetAspect::R4x5, "4:5 Ins"),
                (TargetAspect::R1x1, "1:1 方图"),
                (TargetAspect::R16x9, "16:9 宽屏"),
            ] {
                if chip_btn(ui, lbl, eff.target_aspect == ar).clicked() {
                    self.mutate_settings(|s| s.target_aspect = ar);
                }
            }
        });

        ui.add_space(8.0);
        section_title(ui, "留白档位");
        ui.horizontal_wrapped(|ui| {
            for (d, lbl) in [
                (BorderDensity::Minimal, "极简"),
                (BorderDensity::Balanced, "均衡"),
                (BorderDensity::Gallery, "画廊"),
                (BorderDensity::Exhibition, "影展"),
            ] {
                if chip_btn(ui, lbl, eff.density == d).clicked() {
                    self.mutate_settings(|s| s.density = d);
                }
            }
        });

        ui.add_space(8.0);
        section_title(ui, "装裱装饰线");
        ui.horizontal_wrapped(|ui| {
            for (d, lbl) in [
                (DecorationStyle::None, "无"),
                (DecorationStyle::OuterKeyline, "画册外框"),
                (DecorationStyle::FooterRule, "底栏细线"),
                (DecorationStyle::ViewfinderMarks, "取景角标"),
                (DecorationStyle::DoubleMat, "双层卡纸"),
            ] {
                if chip_btn(ui, lbl, eff.decoration == d).clicked() {
                    self.mutate_settings(|s| s.decoration = d);
                }
            }
        });

        ui.add_space(10.0);
        section_title(ui, "精细参数");
        let mut bs = eff.border_scale * 100.0;
        if slider_row(ui, "边框宽度", &mut bs, 50.0..=180.0, "%") {
            self.mutate_settings(|s| s.border_scale = bs / 100.0);
        }
        let mut fs = eff.footer_scale * 100.0;
        if slider_row(ui, "铭牌高度", &mut fs, 70.0..=150.0, "%") {
            self.mutate_settings(|s| s.footer_scale = fs / 100.0);
        }
        let mut pg = eff.paper_grain * 100.0;
        if slider_row(ui, "纸张颗粒", &mut pg, 0.0..=70.0, "%") {
            self.mutate_settings(|s| s.paper_grain = pg / 100.0);
        }
        let mut sh = eff.photo_shadow * 100.0;
        if slider_row(ui, "悬浮柔影", &mut sh, 0.0..=100.0, "%") {
            self.mutate_settings(|s| s.photo_shadow = sh / 100.0);
        }
        let mut rad = eff.photo_radius;
        if slider_row(ui, "照片圆角", &mut rad, 0.0..=28.0, "") {
            self.mutate_settings(|s| s.photo_radius = rad);
        }

        ui.add_space(6.0);
        let mut bevel = eff.mat_bevel;
        if ui.checkbox(&mut bevel, "45° 卡纸内嵌凹槽").changed() {
            self.mutate_settings(|s| s.mat_bevel = bevel);
        }
        let mut dots = eff.show_palette_dots;
        if ui.checkbox(&mut dots, "显示原片 5 色色卡圆点").changed() {
            self.mutate_settings(|s| s.show_palette_dots = dots);
        }
        let mut obw = eff.optical_bottom_weight;
        if ui.checkbox(&mut obw, "底部光学加重").changed() {
            self.mutate_settings(|s| s.optical_bottom_weight = obw);
        }
        let mut ins = eff.inner_stroke;
        if ui.checkbox(&mut ins, "画面极细内框线").changed() {
            self.mutate_settings(|s| s.inner_stroke = ins);
        }
    }

    fn ui_frame_logo_tab(&mut self, ui: &mut egui::Ui, eff: &FrameSettings) {
        ui.horizontal(|ui| {
            section_title(ui, "官方矢量 Logo");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button(RichText::new("上传自定义").size(10.5).color(ACCENT_LINE)).clicked() {
                    if let Some(p) = rfd::FileDialog::new()
                        .add_filter("Logo", &["svg", "png", "webp"])
                        .pick_file()
                    {
                        self.mutate_settings(|s| {
                            s.custom_logo_path = Some(p);
                            s.logo_id = LogoId::Custom;
                            s.fields.logo = true;
                        });
                    }
                }
            });
        });

        // 自动识别快捷行
        let auto_w = ui.available_width();
        if seg_btn(ui, "自动识别（按 EXIF 匹配尼康 / 蔡司等）", eff.logo_id == LogoId::Auto, auto_w).clicked() {
            self.mutate_settings(|s| {
                s.logo_id = LogoId::Auto;
                s.fields.logo = true;
            });
        }
        ui.add_space(6.0);

        // 缩略图 3 列网格展示全部官方 Logo（纵向卡片防越界）
        let items: Vec<_> = LOGO_LIST.iter().filter(|l| l.id != LogoId::Auto).collect();
        for row in items.chunks(3) {
            ui.columns(3, |cols| {
                for (ci, info) in row.iter().enumerate() {
                    let active = eff.logo_id == info.id;
                    let resp = Frame::new()
                        .fill(if active { BG_ACTIVE } else { BG_CARD })
                        .stroke(Stroke::new(1.0_f32, if active { ACCENT_LINE } else { BORDER_SUBTLE }))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(Margin::same(5))
                        .show(&mut cols[ci], |ui| {
                            ui.set_width(ui.available_width());
                            if let Some(tex) = self.logo_thumb_cache.get(&info.id) {
                                Frame::new()
                                    .fill(Color32::from_rgb(244, 244, 246))
                                    .corner_radius(CornerRadius::same(3))
                                    .inner_margin(Margin::symmetric(4, 3))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.set_height(24.0);
                                        ui.centered_and_justified(|ui| {
                                            let sz = tex.size_vec2();
                                            let sc = (68.0 / sz.x.max(1.0)).min(20.0 / sz.y.max(1.0)).min(1.0);
                                            ui.image((tex.id(), sz * sc));
                                        });
                                    });
                                ui.add_space(3.0);
                            }
                            ui.vertical_centered(|ui| {
                                ui.add(
                                    egui::Label::new(RichText::new(info.label).size(10.0).color(TEXT_MAIN))
                                        .truncate(),
                                );
                            });
                        })
                        .response
                        .interact(Sense::click());

                    if resp.clicked() {
                        if info.id == LogoId::Custom && eff.custom_logo_path.is_none() {
                            if let Some(p) = rfd::FileDialog::new()
                                .add_filter("Logo", &["svg", "png", "webp"])
                                .pick_file()
                            {
                                self.mutate_settings(|s| {
                                    s.custom_logo_path = Some(p);
                                    s.logo_id = LogoId::Custom;
                                    s.fields.logo = true;
                                });
                            }
                        } else {
                            let id = info.id;
                            self.mutate_settings(|s| {
                                s.logo_id = id;
                                s.fields.logo = id != LogoId::None;
                            });
                        }
                    }
                }
            });
            ui.add_space(5.0);
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 6.0) * 0.5;
            if seg_btn(ui, "官方原色标", eff.logo_tone == LogoTone::Brand, w).clicked() {
                self.mutate_settings(|s| s.logo_tone = LogoTone::Brand);
            }
            if seg_btn(ui, "画廊单色标", eff.logo_tone == LogoTone::Monochrome, w).clicked() {
                self.mutate_settings(|s| s.logo_tone = LogoTone::Monochrome);
            }
        });

        let mut ls = eff.logo_scale * 100.0;
        if slider_row(ui, "Logo 大小", &mut ls, 65.0..=145.0, "%") {
            self.mutate_settings(|s| s.logo_scale = ls / 100.0);
        }

        ui.add_space(8.0);
        section_title(ui, "参数排版");
        ui.horizontal_wrapped(|ui| {
            for (c, lbl) in [
                (Composition::Split, "左右分栏"),
                (Composition::Centered, "居中展陈"),
                (Composition::PaletteCard, "色彩色卡"),
                (Composition::MinimalLine, "极简单行"),
                (Composition::Editorial, "影展题记"),
            ] {
                if chip_btn(ui, lbl, eff.composition == c).clicked() {
                    self.mutate_settings(|s| s.composition = c);
                }
            }
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for (ft, lbl) in [
                (FontTheme::ModernSans, "无衬线"),
                (FontTheme::GallerySerif, "画廊衬线"),
                (FontTheme::TechMono, "等宽 Mono"),
            ] {
                if chip_btn(ui, lbl, eff.font_theme == ft).clicked() {
                    self.mutate_settings(|s| s.font_theme = ft);
                }
            }
            ui.add_space(8.0);
            for (sp, lbl) in [
                (SeparatorStyle::Dot, "·"),
                (SeparatorStyle::Pipe, "|"),
                (SeparatorStyle::Slash, "/"),
                (SeparatorStyle::Space, "空"),
            ] {
                if chip_btn(ui, lbl, eff.separator == sp).clicked() {
                    self.mutate_settings(|s| s.separator = sp);
                }
            }
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("日期格式").size(11.0).color(TEXT_MUTED));
            for (df, lbl) in [
                (DateFormat::Dot, "2026.12.14"),
                (DateFormat::DashTime, "含时分"),
                (DateFormat::English, "英文"),
            ] {
                if chip_btn(ui, lbl, eff.date_format == df).clicked() {
                    self.mutate_settings(|s| s.date_format = df);
                }
            }
        });

        let mut fsc = eff.font_scale * 100.0;
        if slider_row(ui, "字号倍率", &mut fsc, 75.0..=130.0, "%") {
            self.mutate_settings(|s| s.font_scale = fsc / 100.0);
        }
        let mut trk = eff.letter_spacing * 100.0;
        if slider_row(ui, "字间距", &mut trk, 0.0..=14.0, "") {
            self.mutate_settings(|s| s.letter_spacing = trk / 100.0);
        }
        let mut ab = eff.accent_bar;
        if ui.checkbox(&mut ab, "品牌点缀竖条").changed() {
            self.mutate_settings(|s| s.accent_bar = ab);
        }
    }

    fn ui_frame_exif_tab(&mut self, ui: &mut egui::Ui, eff: &FrameSettings) {
        section_title(ui, "显示字段开关");
        let mut f = eff.fields.clone();
        let mut changed = false;
        egui::Grid::new("exif_toggles").num_columns(2).spacing([8.0, 5.0]).show(ui, |ui| {
            changed |= ui.checkbox(&mut f.logo, "品牌 Logo").changed();
            changed |= ui.checkbox(&mut f.camera, "机身型号").changed();
            ui.end_row();
            changed |= ui.checkbox(&mut f.lens, "镜头信息").changed();
            changed |= ui.checkbox(&mut f.focal_length, "焦段 (mm)").changed();
            ui.end_row();
            changed |= ui.checkbox(&mut f.aperture, "光圈 (f/)").changed();
            changed |= ui.checkbox(&mut f.shutter_speed, "快门速度").changed();
            ui.end_row();
            changed |= ui.checkbox(&mut f.iso, "ISO 感光度").changed();
            changed |= ui.checkbox(&mut f.exposure_bias, "曝光补偿").changed();
            ui.end_row();
            changed |= ui.checkbox(&mut f.date_taken, "拍摄日期").changed();
            changed |= ui.checkbox(&mut f.custom_title, "作品标题").changed();
            ui.end_row();
            changed |= ui.checkbox(&mut f.custom_subtitle, "署名 / 地点").changed();
            ui.end_row();
        });
        ui.add_space(4.0);
        changed |= ui.checkbox(&mut f.prefer_35mm, "手机照片优先显示 35mm 等效焦段").changed();
        if changed {
            self.mutate_settings(|s| s.fields = f);
        }

        ui.add_space(10.0);
        section_title(ui, "当前照片 EXIF 编辑 / 快填");
        ui.horizontal_wrapped(|ui| {
            if chip_btn(ui, "Nikon Z6 II", false).clicked() {
                if let Some(p) = self.photos.get_mut(self.selected_idx) {
                    p.exif.make = "Nikon".into();
                    p.exif.model = "Nikon Z6 II".into();
                    p.exif.lens = "NIKKOR Z 50mm f/1.8 S".into();
                    p.detected_logo = LogoId::NikonZ;
                    self.dirty_preview = true;
                }
            }
            if chip_btn(ui, "Nikon Zf", false).clicked() {
                if let Some(p) = self.photos.get_mut(self.selected_idx) {
                    p.exif.make = "Nikon".into();
                    p.exif.model = "Nikon Zf".into();
                    p.exif.lens = "NIKKOR Z 40mm f/2 (SE)".into();
                    p.detected_logo = LogoId::NikonClassic;
                    self.dirty_preview = true;
                }
            }
            if chip_btn(ui, "vivo X200 Pro mini", false).clicked() {
                if let Some(p) = self.photos.get_mut(self.selected_idx) {
                    p.exif.make = "vivo".into();
                    p.exif.model = "vivo X200 Pro mini".into();
                    p.exif.lens = "ZEISS Vario-Tessar".into();
                    p.detected_logo = LogoId::ZeissTStar;
                    self.dirty_preview = true;
                }
            }
        });
        ui.add_space(6.0);

        if let Some(p) = self.photos.get_mut(self.selected_idx) {
            let mut edited = false;
            edited |= text_field(ui, "机身", &mut p.exif.model);
            edited |= text_field(ui, "镜头", &mut p.exif.lens);
            if eff.fields.prefer_35mm {
                edited |= text_field(ui, "等效焦段", &mut p.exif.focal_length_35mm);
            } else {
                edited |= text_field(ui, "实际焦段", &mut p.exif.focal_length);
            }
            edited |= text_field(ui, "光圈", &mut p.exif.aperture);
            edited |= text_field(ui, "快门", &mut p.exif.shutter_speed);
            edited |= text_field(ui, "ISO", &mut p.exif.iso);
            edited |= text_field(ui, "曝光补偿", &mut p.exif.exposure_bias);
            edited |= text_field(ui, "日期", &mut p.exif.date_taken);
            edited |= text_field(ui, "标题", &mut p.exif.custom_title);
            edited |= text_field(ui, "署名", &mut p.exif.custom_subtitle);

            if edited {
                let d = detect_brand_logo(&p.exif.make, &p.exif.model, &p.exif.lens);
                if d != LogoId::None {
                    p.detected_logo = d;
                }
                self.dirty_preview = true;
            }
        }
    }

    /// 工作区二：独立艺术水印工作室
    fn ui_watermark_studio(&mut self, ui: &mut egui::Ui) {
        self.ui_scope_bar(ui);
        let eff = self.effective_settings();
        let wm = eff.watermark.clone();

        ui.horizontal(|ui| {
            ui.label(RichText::new("启用水印").size(12.0).color(TEXT_MAIN));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut en = wm.enabled;
                if ui.checkbox(&mut en, "").changed() {
                    self.mutate_settings(|s| s.watermark.enabled = en);
                }
            });
        });
        ui.add_space(4.0);

        // 纯水印 vs 叠加边框一键切换
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 6.0) * 0.5;
            if seg_btn(ui, "仅纯水印（无边框）", !eff.frame_enabled, w).clicked() {
                self.mutate_settings(|s| {
                    s.frame_enabled = false;
                    s.watermark.enabled = true;
                });
            }
            if seg_btn(ui, "叠加当前边框", eff.frame_enabled, w).clicked() {
                self.mutate_settings(|s| s.frame_enabled = true);
            }
        });
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let w = (ui.available_width() - 6.0) * 0.5;
            if seg_btn(ui, "款式与内容 (15)", self.wm_tab == WmTab::Style, w).clicked() {
                self.wm_tab = WmTab::Style;
            }
            if seg_btn(ui, "落点与调节", self.wm_tab == WmTab::Adjust, w).clicked() {
                self.wm_tab = WmTab::Adjust;
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(8.0);

        ScrollArea::vertical()
            .id_salt("wm_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 6.0).max(200.0));
                if self.wm_tab == WmTab::Style {
                    ui.horizontal_wrapped(|ui| {
                        for (g, lbl) in [
                            (WmGroup::All, "全部 15"),
                            (WmGroup::Phone, "手机大厂"),
                            (WmGroup::Gallery, "摄影图库"),
                            (WmGroup::Artistic, "艺术署名"),
                        ] {
                            if chip_btn(ui, lbl, self.wm_group == g).clicked() {
                                self.wm_group = g;
                            }
                        }
                    });
                    ui.add_space(8.0);

                    let items: Vec<_> = WATERMARK_CATALOG
                        .iter()
                        .filter(|w| self.wm_group == WmGroup::All || w.group == self.wm_group)
                        .collect();

                    for pair in items.chunks(2) {
                        ui.columns(2, |cols| {
                            for (ci, item) in pair.iter().enumerate() {
                                let active = wm.enabled && wm.style == item.style;
                                let resp = Frame::new()
                                    .fill(if active { BG_ACTIVE } else { BG_CARD })
                                    .stroke(Stroke::new(1.0_f32, if active { ACCENT_LINE } else { BORDER_SUBTLE }))
                                    .corner_radius(CornerRadius::same(4))
                                    .inner_margin(Margin::symmetric(8, 7))
                                    .show(&mut cols[ci], |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(item.label).size(11.5).color(TEXT_MAIN),
                                            )
                                            .truncate(),
                                        );
                                        ui.add_space(2.0);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(item.sub).size(10.0).color(TEXT_MUTED),
                                            )
                                            .truncate(),
                                        );
                                    })
                                    .response
                                    .interact(Sense::click());

                                if resp.clicked() {
                                    if item.style == WatermarkStyle::CustomImage && wm.custom_image_path.is_none() {
                                        if let Some(p) = rfd::FileDialog::new()
                                            .add_filter("透明签名", &["png", "webp"])
                                            .pick_file()
                                        {
                                            self.mutate_settings(|s| {
                                                s.watermark.enabled = true;
                                                s.watermark.style = WatermarkStyle::CustomImage;
                                                s.watermark.custom_image_path = Some(p);
                                            });
                                        }
                                    } else {
                                        let st = item.style;
                                        let def_pos = item.default_pos;
                                        self.mutate_settings(|s| {
                                            s.watermark.enabled = true;
                                            s.watermark.style = st;
                                            if s.watermark.pos != WatermarkPos::Tiled {
                                                s.watermark.pos = def_pos;
                                            }
                                            if st == WatermarkStyle::CinnabarSeal
                                                && !s.watermark.text.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
                                            {
                                                s.watermark.text = "光影印记".to_string();
                                            } else if st == WatermarkStyle::VerticalPoem
                                                && !s.watermark.text.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))
                                            {
                                                s.watermark.text = "一念光影".to_string();
                                                s.watermark.subtext = "印".to_string();
                                            }
                                        });
                                    }
                                }
                            }
                        });
                        ui.add_space(5.0);
                    }

                ui.add_space(10.0);
                if wm.style == WatermarkStyle::CustomImage {
                    if flat_btn(ui, "选择本地透明 PNG 签名", false).clicked() {
                        if let Some(p) = rfd::FileDialog::new()
                            .add_filter("透明签名", &["png", "webp"])
                            .pick_file()
                        {
                            self.mutate_settings(|s| {
                                s.watermark.enabled = true;
                                s.watermark.custom_image_path = Some(p);
                            });
                        }
                    }
                } else {
                    section_title(ui, "水印内容");
                    let mut t = wm.text.clone();
                    if text_field(ui, "主文字", &mut t) {
                        self.mutate_settings(|s| {
                            s.watermark.enabled = true;
                            s.watermark.text = t;
                        });
                    }
                    let mut sub = wm.subtext.clone();
                    if text_field(ui, "副文字", &mut sub) {
                        self.mutate_settings(|s| {
                            s.watermark.enabled = true;
                            s.watermark.subtext = sub;
                        });
                    }
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for (a, b) in [
                            ("ChenXZ", "PHOTOGRAPHY · 2026"),
                            ("陈小舟", "500px · TUCHONG"),
                            ("光影印记", "印"),
                            ("一念山海", "藏"),
                        ] {
                            if chip_btn(ui, a, false).clicked() {
                                self.mutate_settings(|s| {
                                    s.watermark.enabled = true;
                                    s.watermark.text = a.to_string();
                                    s.watermark.subtext = b.to_string();
                                });
                            }
                        }
                    });

                    if wm.style == WatermarkStyle::CinnabarSeal {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let w = (ui.available_width() - 6.0) * 0.5;
                            if seg_btn(ui, "白文朱底（阴文）", wm.seal_filled, w).clicked() {
                                self.mutate_settings(|s| {
                                    s.watermark.enabled = true;
                                    s.watermark.seal_filled = true;
                                });
                            }
                            if seg_btn(ui, "朱文透底（阳文）", !wm.seal_filled, w).clicked() {
                                self.mutate_settings(|s| {
                                    s.watermark.enabled = true;
                                    s.watermark.seal_filled = false;
                                });
                            }
                        });
                    }
                }
            } else {
                section_title(ui, "落点位置");
                ui.horizontal_wrapped(|ui| {
                    for (p, lbl) in [
                        (WatermarkPos::TopLeft, "左上"),
                        (WatermarkPos::TopRight, "右上"),
                        (WatermarkPos::BottomLeft, "左下"),
                        (WatermarkPos::BottomCenter, "底中"),
                        (WatermarkPos::BottomRight, "右下"),
                        (WatermarkPos::Center, "居中"),
                        (WatermarkPos::Tiled, "全图斜向防盗平铺"),
                    ] {
                        if chip_btn(ui, lbl, wm.pos == p).clicked() {
                            self.mutate_settings(|s| {
                                s.watermark.enabled = true;
                                s.watermark.pos = p;
                            });
                        }
                    }
                });

                ui.add_space(10.0);
                section_title(ui, "水印色彩");
                ui.horizontal_wrapped(|ui| {
                    for (m, lbl) in [
                        (WatermarkColorMode::Auto, "智能反色"),
                        (WatermarkColorMode::White, "柔白"),
                        (WatermarkColorMode::Black, "墨黑"),
                        (WatermarkColorMode::Gold, "鎏金"),
                        (WatermarkColorMode::Cinnabar, "朱砂"),
                    ] {
                        if chip_btn(ui, lbl, wm.color_mode == m).clicked() {
                            self.mutate_settings(|s| {
                                s.watermark.enabled = true;
                                s.watermark.color_mode = m;
                            });
                        }
                    }
                    let mut col = wm.custom_color;
                    if ui.color_edit_button_srgb(&mut col).changed() {
                        self.mutate_settings(|s| {
                            s.watermark.enabled = true;
                            s.watermark.color_mode = WatermarkColorMode::Custom;
                            s.watermark.custom_color = col;
                        });
                    }
                });

                ui.add_space(10.0);
                section_title(ui, "比例与角度");
                let mut sc = wm.scale * 100.0;
                if slider_row(ui, "大小", &mut sc, 50.0..=200.0, "%") {
                    self.mutate_settings(|s| {
                        s.watermark.enabled = true;
                        s.watermark.scale = sc / 100.0;
                    });
                }
                let mut op = wm.opacity * 100.0;
                if slider_row(ui, "不透明度", &mut op, 12.0..=100.0, "%") {
                    self.mutate_settings(|s| {
                        s.watermark.enabled = true;
                        s.watermark.opacity = op / 100.0;
                    });
                }
                let mut mg = wm.margin * 100.0;
                if slider_row(ui, "边缘留白", &mut mg, 1.5..=14.0, "%") {
                    self.mutate_settings(|s| {
                        s.watermark.enabled = true;
                        s.watermark.margin = mg / 100.0;
                    });
                }
                let mut rot = wm.rotation;
                if slider_row(ui, "旋转角度", &mut rot, -25.0..=25.0, "°") {
                    self.mutate_settings(|s| {
                        s.watermark.enabled = true;
                        s.watermark.rotation = rot;
                    });
                }
                let mut sh = wm.drop_shadow;
                if ui.checkbox(&mut sh, "柔和文字投影").changed() {
                    self.mutate_settings(|s| {
                        s.watermark.enabled = true;
                        s.watermark.drop_shadow = sh;
                    });
                }
            }
        });
    }

    /// 工作区三：微信朋友圈防压缩导出
    fn ui_wechat_studio(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical()
            .id_salt("wc_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 6.0).max(200.0));
                section_title(ui, "微信朋友圈防压缩策略");

                // 简洁客观说明规则
                Frame::new()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "微信压缩机制：\n\
                                     • 常规画幅 (<2:1) 强制压至短边 1080px\n\
                                     • 长图 (≥2:1) 放宽至长边 ≤4524px / 短边 ≤2262px\n\
                                     • 文件过大 (>1MB) 或 PNG/广色域会触发粗暴二压\n\n\
                                     防压缩引擎采用 Lanczos3 预缩 + 微量 USM 锐化 + 二分画质控体积 + 标准 sRGB JPEG。",
                                )
                                .size(11.0)
                                .color(TEXT_MUTED),
                            )
                            .wrap(),
                        );
                    });

            ui.add_space(10.0);
            let modes = [
                (
                    WeChatMode::Standard1080,
                    "标准防压缩（短边 1080px · 推荐）",
                    "常规横/竖/方图主动预缩至短边 1080，避免服务端粗暴降采样",
                ),
                (
                    WeChatMode::LandscapeBlackBar2x1,
                    "横图黑边伪装 1:2.05（突破横图限制）",
                    "为横图上下补纯黑边达到长图阈值，朋友圈黑底大图下黑边隐形",
                ),
                (
                    WeChatMode::Long2x1,
                    "2:1 长图高像素模式",
                    "保留长边 ≤4524px / 短边 ≤2262px 高清细节，适合长图与拼图",
                ),
                (
                    WeChatMode::Off,
                    "关闭防压缩（原图全分辨率）",
                    "直接按原始成品像素导出 JPEG 或无损 PNG",
                ),
            ];

            for (m, title, desc) in modes {
                let active = self.wechat.mode == m;
                let resp = Frame::new()
                    .fill(if active { BG_ACTIVE } else { BG_CARD })
                    .stroke(Stroke::new(1.0_f32, if active { ACCENT_LINE } else { BORDER_SUBTLE }))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(RichText::new(title).size(12.0).color(TEXT_MAIN)).wrap());
                        ui.add_space(2.0);
                        ui.add(egui::Label::new(RichText::new(desc).size(10.5).color(TEXT_MUTED)).wrap());
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    self.wechat.mode = m;
                    self.wechat_probe = None;
                }
                ui.add_space(5.0);
            }

            ui.add_space(8.0);
            if self.wechat.mode != WeChatMode::Off {
                section_title(ui, "体积上限与锐化补偿");
                ui.horizontal_wrapped(|ui| {
                    for kb in [300u32, 500, 650, 850] {
                        if chip_btn(ui, &format!("{} KB", kb), self.wechat.target_kb == kb).clicked() {
                            self.wechat.target_kb = kb;
                            self.wechat_probe = None;
                        }
                    }
                });
                let mut kb_f = self.wechat.target_kb as f32;
                if slider_row(ui, "目标上限", &mut kb_f, 250.0..=980.0, " KB") {
                    self.wechat.target_kb = kb_f.round() as u32;
                    self.wechat_probe = None;
                }
                let mut sharp = self.wechat.sharpen_amount * 100.0;
                if slider_row(ui, "屏幕锐化", &mut sharp, 0.0..=100.0, "%") {
                    self.wechat.sharpen_amount = sharp / 100.0;
                    self.wechat_probe = None;
                }
            } else {
                section_title(ui, "原图导出格式");
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 6.0) * 0.5;
                    if seg_btn(ui, "JPEG", self.wechat.format == ExportFormat::Jpeg, w).clicked() {
                        self.wechat.format = ExportFormat::Jpeg;
                    }
                    if seg_btn(ui, "PNG 无损", self.wechat.format == ExportFormat::Png, w).clicked() {
                        self.wechat.format = ExportFormat::Png;
                    }
                });
                if self.wechat.format == ExportFormat::Jpeg {
                    let mut q = self.wechat.jpeg_quality as f32;
                    if slider_row(ui, "JPEG 品质", &mut q, 75.0..=100.0, "%") {
                        self.wechat.jpeg_quality = q.round() as u8;
                    }
                }
            }

            ui.add_space(6.0);
            text_field(ui, "文件后缀", &mut self.wechat.filename_suffix);

            ui.add_space(10.0);
            if ui
                .add(
                    egui::Button::new(RichText::new("测算当前图最终体积与画质").size(12.0).color(TEXT_MAIN))
                        .fill(BG_CARD)
                        .stroke(Stroke::new(1.0_f32, BORDER_ACTIVE))
                        .corner_radius(CornerRadius::same(4))
                        .min_size(Vec2::new(ui.available_width(), 32.0)),
                )
                .clicked()
            {
                self.probe_wechat_size();
            }

            if let Some(ref sum) = self.wechat_probe {
                ui.add_space(8.0);
                Frame::new()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, ACCENT_LINE))
                    .corner_radius(CornerRadius::same(4))
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(format!(
                                "成品尺寸：{} × {} px ({})",
                                sum.width,
                                sum.height,
                                format_ratio_label(sum.width, sum.height)
                            ))
                            .size(11.5)
                            .monospace()
                            .color(TEXT_MAIN),
                        );
                        let q_str = sum
                            .final_quality
                            .map(|q| format!(" · Q{}", q))
                            .unwrap_or_default();
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!(
                                    "预计体积：{:.1} KB{}  ·  {}",
                                    sum.bytes as f64 / 1024.0,
                                    q_str,
                                    sum.note
                                ))
                                .size(11.5)
                                .monospace()
                                .color(ACCENT_LINE),
                            )
                            .wrap(),
                        );
                    });
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 6.0) * 0.5;
                if ui
                    .add(
                        egui::Button::new(RichText::new("导出当前").size(12.0).color(TEXT_MAIN))
                            .fill(BG_CARD)
                            .stroke(Stroke::new(1.0_f32, BORDER_ACTIVE))
                            .corner_radius(CornerRadius::same(4))
                            .min_size(Vec2::new(w, 32.0)),
                    )
                    .clicked()
                {
                    self.run_export_single();
                }
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("批量导出目录")
                                .size(12.0)
                                .strong()
                                .color(Color32::from_rgb(18, 18, 20)),
                        )
                        .fill(Color32::from_rgb(228, 228, 232))
                        .corner_radius(CornerRadius::same(4))
                        .min_size(Vec2::new(w, 32.0)),
                    )
                    .clicked()
                {
                    self.run_export_batch();
                }
            });
        });
    }
}

// =============================================================================
// 暗房克制风格控件辅助函数
// =============================================================================
fn apply_darkroom_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG_PANEL;
    style.visuals.window_fill = BG_PANEL;
    style.visuals.extreme_bg_color = Color32::from_rgb(16, 16, 19);
    style.visuals.widgets.noninteractive.bg_fill = BG_CARD;
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_MAIN);
    style.visuals.widgets.inactive.bg_fill = BG_CARD;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_MAIN);
    style.visuals.widgets.hovered.bg_fill = BG_ACTIVE;
    style.visuals.widgets.active.bg_fill = BG_ACTIVE;
    style.visuals.selection.bg_fill = Color32::from_rgb(66, 68, 78);
    style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_LINE);
    style.spacing.item_spacing = Vec2::new(6.0, 5.0);
    ctx.set_style(style);
}

fn section_title(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).size(11.0).strong().color(TEXT_MUTED));
    ui.add_space(4.0);
}

fn mode_btn(ui: &mut egui::Ui, label: &str, active: bool, enabled_dot: bool, on_click: impl FnOnce()) {
    let txt = if enabled_dot { format!("{} •", label) } else { label.to_string() };
    let resp = ui.add(
        egui::Button::new(
            RichText::new(txt)
                .size(12.0)
                .color(if active { TEXT_MAIN } else { TEXT_MUTED }),
        )
        .fill(if active { BG_ACTIVE } else { Color32::TRANSPARENT })
        .stroke(Stroke::new(1.0_f32, if active { BORDER_ACTIVE } else { Color32::TRANSPARENT }))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(64.0, 28.0)),
    );
    if resp.clicked() {
        on_click();
    }
}

fn flat_btn(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(TEXT_MAIN))
            .fill(if active { BG_ACTIVE } else { BG_CARD })
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(4))
            .min_size(Vec2::new(66.0, 28.0)),
    )
}

fn seg_btn(ui: &mut egui::Ui, label: &str, active: bool, width: f32) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(11.5)
                .color(if active { TEXT_MAIN } else { TEXT_MUTED }),
        )
        .fill(if active { BG_ACTIVE } else { BG_CARD })
        .stroke(Stroke::new(1.0_f32, if active { ACCENT_LINE } else { BORDER_SUBTLE }))
        .corner_radius(CornerRadius::same(4))
        .min_size(Vec2::new(width.max(40.0), 26.0)),
    )
}

fn chip_btn(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(11.0)
                .color(if active { TEXT_MAIN } else { TEXT_MUTED }),
        )
        .fill(if active { BG_ACTIVE } else { BG_CARD })
        .stroke(Stroke::new(1.0_f32, if active { ACCENT_LINE } else { BORDER_SUBTLE }))
        .corner_radius(CornerRadius::same(3)),
    )
}

fn slider_row(
    ui: &mut egui::Ui,
    label: &str,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    suffix: &str,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let total_w = ui.available_width();
        ui.allocate_ui(Vec2::new(62.0, 20.0), |ui| {
            ui.label(RichText::new(label).size(11.0).color(TEXT_MUTED));
        });
        ui.spacing_mut().slider_width = (total_w - 62.0 - 52.0 - 16.0).max(90.0);
        changed = ui
            .add(
                egui::Slider::new(val, range)
                    .show_value(false)
                    .trailing_fill(true),
            )
            .changed();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(format!("{:.0}{}", *val, suffix))
                    .size(11.0)
                    .monospace()
                    .color(TEXT_MAIN),
            );
        });
    });
    changed
}

fn text_field(ui: &mut egui::Ui, label: &str, value: &mut String) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.allocate_ui(Vec2::new(56.0, 22.0), |ui| {
            ui.label(RichText::new(label).size(11.0).color(TEXT_MUTED));
        });
        changed = ui
            .add(egui::TextEdit::singleline(value).desired_width(ui.available_width()))
            .changed();
    });
    changed
}
