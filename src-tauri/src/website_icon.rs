use std::{io::Cursor, sync::LazyLock, time::Duration};

use base64::{Engine, engine::general_purpose::STANDARD};
use kuchikiki::traits::TendrilSink;
use reqwest::{Client, Url};

use crate::{
	shared::{ActionContext, ActionInstance},
	store::profiles::{acquire_locks_mut, get_instance_mut},
};

pub const OPEN_URL: &str = "com.amansprojects.starterpack.openurl";
const SIZE: u32 = 144;
const MAX_BYTES: usize = 1024 * 1024;
static CLIENT: LazyLock<Result<Client, reqwest::Error>> = LazyLock::new(|| {
	Client::builder()
		.timeout(Duration::from_secs(5))
		.redirect(reqwest::redirect::Policy::custom(|attempt| {
			if fetchable(attempt.url()) && attempt.previous().len() < 5 {
				attempt.follow()
			} else {
				attempt.stop()
			}
		}))
		.user_agent("OpenDeck")
		.build()
});

fn fetchable(url: &Url) -> bool {
	matches!(url.scheme(), "http" | "https") && url.username().is_empty() && url.password().is_none()
}

fn source(settings: &serde_json::Value, encoder: bool) -> Option<Url> {
	if settings["fetchIcon"].as_bool() == Some(false) {
		return None;
	}
	["down", "up", "anticlockwise", "clockwise"]
		.into_iter()
		.take(if encoder { 4 } else { 2 })
		.filter_map(|field| Url::parse(settings[field].as_str()?.trim()).ok())
		.find(fetchable)
		.map(|mut url| {
			url.set_fragment(None);
			url
		})
}

fn supports(instance: &ActionInstance) -> bool {
	instance.action.uuid == OPEN_URL && instance.action.plugin == crate::profile_picker::STARTERPACK
}

pub fn changed_source(instance: &ActionInstance, settings: &serde_json::Value) -> Option<Option<Url>> {
	if !supports(instance) {
		return None;
	}
	let encoder = instance.context.controller == "Encoder";
	let new = source(settings, encoder);
	let enabled_for_existing = new.is_some() && instance.settings.get("fetchIcon").is_none() && settings["fetchIcon"].as_bool() == Some(true);
	(new != source(&instance.settings, encoder) || enabled_for_existing).then_some(new)
}

pub fn inspector_opened(instance: &ActionInstance) {
	if supports(instance)
		&& instance
			.states
			.first()
			.zip(instance.action.states.first())
			.is_some_and(|(state, default)| state.image == default.image && state.image_override.is_none())
		&& let Some(url) = source(&instance.settings, instance.context.controller == "Encoder")
	{
		schedule(instance.context.clone(), Some(url));
	}
}

pub fn schedule(context: ActionContext, url: Option<Url>) {
	tokio::spawn(async move {
		if let Err(error) = update(context, url).await {
			log::debug!("Could not update website icon: {error}");
		}
	});
}

async fn update(context: ActionContext, url: Option<Url>) -> anyhow::Result<()> {
	let image = if let Some(url) = &url {
		tokio::time::timeout(Duration::from_secs(10), fetch_icon(url)).await.ok().flatten()
	} else {
		None
	};

	let mut locks = acquire_locks_mut().await;
	let Some(instance) = get_instance_mut(&context, &mut locks).await? else { return Ok(()) };
	if !supports(instance) || source(&instance.settings, context.controller == "Encoder") != url {
		return Ok(());
	}
	let Some(state) = instance.states.first_mut() else { return Ok(()) };
	let Some(default) = instance.action.states.first() else { return Ok(()) };
	let image = image.unwrap_or_else(|| default.image.clone());
	if state.image == image {
		return Ok(());
	}
	state.image = image;
	let device = crate::shared::DEVICES.get(&context.device).ok_or_else(|| anyhow::anyhow!("device not found"))?;
	locks.profile_stores.get_profile_store_mut(&device, &context.profile).await?.value.stale = true;
	crate::events::frontend::instances::update_state(crate::APP_HANDLE.get().unwrap(), context, &mut locks).await?;
	Ok(())
}

async fn download(url: Url, truncate: bool) -> Option<(Url, Vec<u8>)> {
	if !fetchable(&url) {
		return None;
	}
	let mut response = CLIENT.as_ref().ok()?.get(url).send().await.ok()?.error_for_status().ok()?;
	let address = response.url().clone();
	let mut body = Vec::new();
	while let Some(chunk) = response.chunk().await.ok()? {
		let remaining = MAX_BYTES - body.len();
		if chunk.len() > remaining {
			if !truncate {
				return None;
			}
			body.extend_from_slice(&chunk[..remaining]);
			break;
		}
		body.extend_from_slice(&chunk);
	}
	Some((address, body))
}

fn icon_links(page: &Url, html: &[u8]) -> Vec<Url> {
	let doc = kuchikiki::parse_html().one(String::from_utf8_lossy(html).into_owned()).document_node;
	let base = doc
		.select_first("base[href]")
		.ok()
		.and_then(|node| page.join(node.attributes.borrow().get("href")?).ok())
		.filter(fetchable)
		.unwrap_or_else(|| page.clone());
	let mut icons = Vec::new();
	let mut touch_icons = Vec::new();
	for link in doc.select("link[rel][href]").into_iter().flatten() {
		let attributes = link.attributes.borrow();
		let mut rel = attributes.get("rel").unwrap_or_default().split_ascii_whitespace();
		let Some(icon) = attributes.get("href").and_then(|href| base.join(href).ok()).filter(fetchable) else {
			continue;
		};
		if rel.clone().any(|rel| rel.eq_ignore_ascii_case("icon")) {
			icons.push(icon);
		} else if rel.any(|rel| rel.eq_ignore_ascii_case("apple-touch-icon") || rel.eq_ignore_ascii_case("apple-touch-icon-precomposed")) {
			touch_icons.push(icon);
		}
	}
	icons.extend(touch_icons);
	let mut seen = std::collections::HashSet::new();
	icons.retain(|icon| seen.insert(icon.clone()));
	icons.truncate(5);
	icons
}

async fn fetch_icon(url: &Url) -> Option<String> {
	let (page, html) = download(url.clone(), true).await.unwrap_or_else(|| (url.clone(), Vec::new()));
	let mut candidates = icon_links(&page, &html);
	let fallback = page.join("/favicon.ico").ok()?;
	if !candidates.contains(&fallback) {
		candidates.push(fallback);
	}
	for candidate in candidates {
		if let Some((_, bytes)) = download(candidate, false).await
			&& let Ok(Some(png)) = tokio::task::spawn_blocking(move || normalize(&bytes)).await
		{
			return Some(format!("data:image/png;base64,{}", STANDARD.encode(png)));
		}
	}
	None
}

fn normalize(bytes: &[u8]) -> Option<Vec<u8>> {
	use image::{ImageFormat, ImageReader, Limits, imageops::FilterType};
	let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
	if reader.format().is_none() {
		let mut options = resvg::usvg::Options::default();
		options.image_href_resolver.resolve_string = Box::new(|_, _| None);
		let svg = resvg::usvg::Tree::from_data(bytes, &options).ok()?;
		let scale = SIZE as f32 / svg.size().width().max(svg.size().height());
		let width = (svg.size().width() * scale).round().max(1.0) as u32;
		let height = (svg.size().height() * scale).round().max(1.0) as u32;
		let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
		resvg::render(&svg, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
		return pixmap.encode_png().ok();
	}
	let mut limits = Limits::default();
	limits.max_image_width = Some(2048);
	limits.max_image_height = Some(2048);
	limits.max_alloc = Some(32 * 1024 * 1024);
	reader.limits(limits);
	let image = reader.decode().ok()?.resize(SIZE, SIZE, FilterType::Lanczos3);
	let mut png = Cursor::new(Vec::new());
	image.write_to(&mut png, ImageFormat::Png).ok()?;
	Some(png.into_inner())
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	#[test]
	fn defaults_to_first_web_url_and_respects_opt_out() {
		let settings = json!({"down":"mailto:example@example.org","up":"https://example.org/page#anchor","clockwise":"https://other.example"});
		assert_eq!(source(&settings, true).unwrap().as_str(), "https://example.org/page");
		assert!(source(&json!({"down":"https://example.org","fetchIcon":false}), false).is_none());
		assert!(source(&json!({"clockwise":"https://example.org"}), false).is_none());
	}

	#[test]
	fn resolves_declared_icons_in_order() {
		let page = Url::parse("https://example.org/article").unwrap();
		let html = br#"<base href="/static/"><link rel="apple-touch-icon" href="touch.png"><link REL="shortcut ICON" href="icon.svg"><link rel="icon" href="file:///tmp/icon"><link rel="stylesheet" href="theme.png">"#;
		let links: Vec<_> = icon_links(&page, html).into_iter().map(|url| url.to_string()).collect();
		assert_eq!(links, ["https://example.org/static/icon.svg", "https://example.org/static/touch.png"]);
	}

	#[test]
	fn converts_svg_to_png_and_rejects_non_images() {
		let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10" fill="red"/></svg>"#;
		let png = normalize(svg).unwrap();
		let image = image::load_from_memory(&png).unwrap();
		assert_eq!((image.width(), image.height()), (144, 72));
		assert!(normalize(b"not an image").is_none());
	}

	#[tokio::test]
	async fn downloads_a_page_icon_and_falls_back_to_favicon() {
		let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
		let host = server.server_addr().to_ip().unwrap();
		let thread = std::thread::spawn(move || {
			let mut ico = Cursor::new(Vec::new());
			image::DynamicImage::new_rgba8(16, 16).write_to(&mut ico, image::ImageFormat::Ico).unwrap();
			for _ in 0..4 {
				let request = server.recv_timeout(Duration::from_secs(5)).unwrap().expect("icon request");
				let response = match request.url() {
					"/nested/page" => tiny_http::Response::from_string(r#"<link rel="icon" href="icon.svg">"#),
					"/nested/icon.svg" => tiny_http::Response::from_string(r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><circle r="6" cx="8" cy="8"/></svg>"#),
					"/plain" => tiny_http::Response::from_string("<p>No declared icon</p>"),
					"/favicon.ico" => tiny_http::Response::from_data(ico.get_ref().clone()),
					url => panic!("Unexpected request {url}"),
				};
				request.respond(response).unwrap();
			}
		});
		for page in ["nested/page", "plain"] {
			let url = Url::parse(&format!("http://{host}/{page}")).unwrap();
			let icon = fetch_icon(&url).await.unwrap();
			let png = STANDARD.decode(icon.strip_prefix("data:image/png;base64,").unwrap()).unwrap();
			assert_eq!(image::load_from_memory(&png).unwrap().width(), SIZE);
		}
		thread.join().unwrap();
	}
}
