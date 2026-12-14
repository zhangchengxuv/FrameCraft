use crate::model::{ExportFormat, FrameSettings, PhotoItem, WeChatConfig, WeChatMode};
use crate::renderer::render_photo;
use crate::wechat::{encode_for_export, ExportSummary};
use image::RgbaImage;
use rayon::prelude::*;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

/// 预览渲染请求
pub struct PreviewJob {
    pub seq: u64,
    pub photo: PhotoItem,
    pub settings: FrameSettings,
}

/// 预览渲染结果
#[allow(dead_code)]
pub struct PreviewResult {
    pub seq: u64,
    pub image: RgbaImage,
    pub out_w: u32,
    pub out_h: u32,
    pub adaptation_note: Option<String>,
}

/// 后台异步预览工作线程（自动跳过陈旧队列任务，保证拖拽滑块零卡顿）
pub struct PreviewWorker {
    tx: Sender<PreviewJob>,
    rx: Receiver<PreviewResult>,
}

impl PreviewWorker {
    pub fn spawn(repaint_ctx: egui::Context) -> Self {
        let (job_tx, job_rx) = mpsc::channel::<PreviewJob>();
        let (res_tx, res_rx) = mpsc::channel::<PreviewResult>();

        thread::spawn(move || {
            while let Ok(mut job) = job_rx.recv() {
                // 丢弃堆积的旧滑块帧，始终只渲染最新状态
                while let Ok(newer) = job_rx.try_recv() {
                    job = newer;
                }
                let out = render_photo(&job.photo, &job.settings, true);
                // 反推全分辨率成品尺寸用于顶栏显示
                let scale = job.photo.width as f32 / job.photo.proxy_image.width().max(1) as f32;
                let full_w = (out.layout.canvas_w as f32 * scale).round() as u32;
                let full_h = (out.layout.canvas_h as f32 * scale).round() as u32;
                let _ = res_tx.send(PreviewResult {
                    seq: job.seq,
                    image: out.image,
                    out_w: full_w,
                    out_h: full_h,
                    adaptation_note: out.layout.adaptation_note,
                });
                repaint_ctx.request_repaint();
            }
        });

        Self { tx: job_tx, rx: res_rx }
    }

    pub fn request(&self, job: PreviewJob) {
        let _ = self.tx.send(job);
    }

    pub fn poll_latest(&self) -> Option<PreviewResult> {
        let mut latest = None;
        while let Ok(r) = self.rx.try_recv() {
            latest = Some(r);
        }
        latest
    }
}

/// 单张导出（全分辨率 + 可选微信朋友圈防压缩）
pub fn export_single_to_path(
    photo: &PhotoItem,
    global: &FrameSettings,
    wechat: &WeChatConfig,
    save_path: &PathBuf,
) -> Result<ExportSummary, String> {
    let settings = photo.override_settings.as_ref().unwrap_or(global);
    let rendered = render_photo(photo, settings, false);
    let (bytes, summary) = encode_for_export(&rendered.image, wechat)?;
    std::fs::write(save_path, bytes).map_err(|e| format!("写入文件失败: {}", e))?;
    Ok(summary)
}

/// Rayon 多核并行批量导出到指定目录
pub fn export_batch_to_dir(
    photos: &[PhotoItem],
    global: &FrameSettings,
    wechat: &WeChatConfig,
    dir: &PathBuf,
) -> Result<Vec<(String, ExportSummary)>, String> {
    let ext = if wechat.mode != WeChatMode::Off || wechat.format == ExportFormat::Jpeg {
        "jpg"
    } else {
        "png"
    };

    let results: Vec<Result<(String, ExportSummary), String>> = photos
        .par_iter()
        .enumerate()
        .map(|(idx, photo)| {
            let settings = photo.override_settings.as_ref().unwrap_or(global);
            let rendered = render_photo(photo, settings, false);
            let (bytes, summary) = encode_for_export(&rendered.image, wechat)?;
            let stem = photo
                .name
                .rsplit_once('.')
                .map(|(a, _)| a)
                .unwrap_or(&photo.name);
            let fname = format!("{}{}_{:02}.{}", stem, wechat.filename_suffix, idx + 1, ext);
            let out_path = dir.join(&fname);
            std::fs::write(&out_path, bytes).map_err(|e| format!("{} 写入失败: {}", fname, e))?;
            Ok((fname, summary))
        })
        .collect();

    let mut ok_list = Vec::with_capacity(results.len());
    for r in results {
        ok_list.push(r?);
    }
    Ok(ok_list)
}
