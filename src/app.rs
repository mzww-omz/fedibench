use crate::{preferences::Preferences, services::Service, theme::Theme, views};
use fedibelt_sdk::{
    Account, ConnectionState, EntityId, EventPayload, OperationId, Post, PostAction, Protocol,
};
use gpui::{prelude::*, *};
use std::collections::{HashMap, HashSet};
actions!(
    bench,
    [
        Compose,
        Refresh,
        Search,
        Escape,
        NextPost,
        PreviousPost,
        Quit,
        CopyPostText,
        FocusNext,
        FocusPrevious
    ]
);
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Home,
    Notifications,
    Search,
    Bookmarks,
    Settings,
}
impl View {
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Notifications => "Notifications",
            Self::Search => "Search",
            Self::Bookmarks => "Bookmarks",
            Self::Settings => "Settings",
        }
    }
}
pub struct Bench {
    pub service: Service,
    pub prefs: Preferences,
    pub focus: FocusHandle,
    pub accounts: Vec<Account>,
    pub account: Option<String>,
    pub posts: Vec<Post>,
    pub visible: Vec<usize>,
    pub list: ListState,
    pub view: View,
    pub selected: Option<EntityId>,
    pub revealed: HashSet<EntityId>,
    pub bookmarks: HashSet<EntityId>,
    pub pending: HashSet<EntityId>,
    pub statuses: HashMap<String, ConnectionState>,
    pub failures: Vec<String>,
    pub loading: bool,
    pub more: bool,
    pub message: Option<String>,
    pub media_only: bool,
    pub compact_filters: bool,
    pub hide_reposts: bool,
    pub platform: Option<Protocol>,
    pub compose: bool,
    pub draft: String,
    pub query: String,
    pub generation: u64,
    pub new_posts: Vec<Post>,
    pub drag: Option<(bool, f32, f32)>,
    pub menu_post: Option<EntityId>,
    pub thread: Option<(EntityId, usize, usize)>,
    pub thread_task: Option<tokio::task::AbortHandle>,
    pub text_selection: Option<(EntityId, usize, usize)>,
    pub media: HashMap<String, MediaState>,
    pub reply_to: Option<(String, String)>,
    pub publishing: bool,
    pub auth_task: Option<tokio::task::AbortHandle>,
    pub load_task: Option<tokio::task::AbortHandle>,
    pub draft_input: Entity<crate::input::TextInput>,
    pub search_input: Entity<crate::input::TextInput>,
}
pub enum MediaState {
    Loading,
    Ready(std::sync::Arc<RenderImage>),
    Unavailable(String),
}
impl Bench {
    pub fn new(service: Service, cx: &mut Context<Self>) -> Self {
        let prefs = Preferences::load();
        let focus = cx.focus_handle();
        let t = Theme::new(prefs.dark);
        let draft_input = cx.new(|cx| crate::input::TextInput::new("Write something…", t, cx));
        let search_input = cx.new(|cx| crate::input::TextInput::new("Search posts…", t, cx));
        cx.observe(&draft_input, |b, input, cx| {
            b.draft = input.read(cx).value();
            cx.notify();
        })
        .detach();
        cx.observe(&search_input, |b, input, cx| {
            b.query = input.read(cx).value();
            cx.notify();
        })
        .detach();
        let mut events = service.client.subscribe();
        let weak = cx.weak_entity();
        cx.spawn(async move |_, cx| {
            loop {
                let event = match events.recv().await {
                    Ok(event) => event,
                    Err(fedibelt_sdk::EventSubscriptionError::Lagged { .. }) => {
                        let _ = weak.update(cx, |b, cx| b.load(true, cx));
                        continue;
                    }
                    Err(fedibelt_sdk::EventSubscriptionError::Closed) => break,
                };
                let _ = weak.update(cx, |this, cx| {
                    match event.payload {
                        EventPayload::NewPost { post, .. }
                            if !this.loading && !this.publishing && this.view == View::Home =>
                        {
                            if !this.posts.iter().any(|p| p.id == post.id)
                                && !this.new_posts.iter().any(|p| p.id == post.id)
                                && this.account.as_ref().is_none_or(|id| {
                                    this.accounts.iter().any(|a| {
                                        &a.id == id && a.source.protocol == post.id.protocol
                                    })
                                })
                            {
                                this.new_posts.push(post);
                            }
                        }
                        EventPayload::PostUpdated { post, .. } => {
                            if let Some(existing) = this.posts.iter_mut().find(|p| p.id == post.id)
                            {
                                *existing = post;
                            }
                        }
                        EventPayload::ConnectionStateChanged {
                            source_id,
                            account_id,
                            state,
                        } => {
                            if let Some(id) = source_id.or(account_id) {
                                this.statuses.insert(id, state);
                            }
                        }
                        _ => return,
                    }
                    cx.notify();
                });
            }
        })
        .detach();
        let list = ListState::new(0, ListAlignment::Top, px(500.));
        let weak = cx.weak_entity();
        list.set_scroll_handler(move |event, _, cx| {
            if event.visible_range.end + 3 >= event.count {
                let weak = weak.clone();
                cx.defer(move |cx| {
                    let _ = weak.update(cx, |b, cx| {
                        if b.view == View::Home && b.more && !b.loading {
                            b.load(false, cx);
                        }
                    });
                });
            }
        });
        Self {
            service,
            prefs,
            focus,
            accounts: vec![],
            account: None,
            posts: vec![],
            visible: vec![],
            list,
            view: View::Home,
            selected: None,
            revealed: HashSet::new(),
            bookmarks: HashSet::new(),
            pending: HashSet::new(),
            statuses: HashMap::new(),
            failures: vec![],
            loading: false,
            more: false,
            message: None,
            media_only: false,
            compact_filters: false,
            hide_reposts: false,
            platform: None,
            compose: false,
            draft: String::new(),
            query: String::new(),
            generation: 0,
            new_posts: vec![],
            drag: None,
            menu_post: None,
            thread: None,
            thread_task: None,
            text_selection: None,
            media: HashMap::new(),
            reply_to: None,
            publishing: false,
            auth_task: None,
            load_task: None,
            draft_input,
            search_input,
        }
    }
    pub fn authorize(&mut self, source: fedibelt_sdk::Source, cx: &mut Context<Self>) {
        if self.service.demo_mode || self.auth_task.is_some() {
            return;
        }
        let client = self.service.client.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        let handle = self
            .service
            .runtime
            .spawn(crate::services::browser_auth(client, source, tx));
        self.auth_task = Some(handle.abort_handle());
        self.message = Some("Waiting for browser authorization…".into());
        cx.notify();
        cx.spawn(async move |this, cx| {
            if let Ok(url) = rx.await {
                let _ = cx.update(|app| app.open_url(&url));
            }
            let result = handle.await;
            let _ = this.update(cx, |b, cx| {
                b.auth_task = None;
                match result {
                    Ok(Ok(account)) => {
                        if !b.accounts.iter().any(|a| a.id == account.id) {
                            b.accounts.push(account);
                        }
                        b.message = Some("Account connected".into());
                    }
                    _ => b.message = Some("Authorization ended. Retry from Settings.".into()),
                }
                cx.notify()
            });
        })
        .detach();
    }
    pub fn theme(&self) -> Theme {
        Theme::new(self.prefs.dark)
    }
    pub fn save(&self) {
        let _ = self.prefs.save();
    }
    pub fn filter(&mut self) {
        let old = self.visible.len();
        let scroll = self.list.logical_scroll_top();
        let previous = self.visible.get(scroll.item_ix).copied();
        self.visible = self
            .posts
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                (!self.media_only || !p.attachments.is_empty())
                    && (!self.hide_reposts
                        || p.metadata.get("repost").is_none()
                            && p.metadata.get("reblog").is_none()
                            && p.metadata.get("reposted_by").is_none_or(|v| v.is_null()))
                    && self.platform.is_none_or(|v| p.id.protocol == v)
            })
            .map(|(i, _)| i)
            .collect();
        self.list.splice(0..old, self.visible.len());
        if let Some(index) = previous.and_then(|old| self.visible.iter().position(|i| *i >= old)) {
            self.list.scroll_to(ListOffset {
                item_ix: index,
                offset_in_item: scroll.offset_in_item,
            });
        } else {
            self.list.scroll_to(ListOffset {
                item_ix: 0,
                offset_in_item: px(0.),
            });
        }
    }
    pub fn navigate(&mut self, view: View, account: Option<String>, cx: &mut Context<Self>) {
        if let Some(task) = self.load_task.take() {
            task.abort();
        }
        self.service.session = Default::default();
        self.view = view;
        self.account = account;
        self.posts.clear();
        self.visible.clear();
        self.list.reset(0);
        self.list.scroll_to(ListOffset {
            item_ix: 0,
            offset_in_item: px(0.),
        });
        self.new_posts.clear();
        self.failures.clear();
        self.message = None;
        self.more = false;
        self.selected = None;
        self.text_selection = None;
        self.thread = None;
        self.menu_post = None;
        if let Some(task) = self.thread_task.take() {
            task.abort();
        }
        self.generation += 1;
        self.loading = false;
        self.load(true, cx);
    }
    pub fn load(&mut self, reset: bool, cx: &mut Context<Self>) {
        if self.loading || self.view == View::Settings || self.view == View::Search {
            return;
        }
        self.loading = true;
        let started = std::time::Instant::now();
        self.message = None;
        let generation = self.generation;
        let mut service = self.service.clone();
        let refresh = reset && !self.posts.is_empty() && self.view == View::Home;
        if refresh {
            service.session = Default::default();
        }
        let account = self.account.clone();
        let view = self.view;
        let handle = self.service.runtime.spawn(async move {
            let accounts = service.client.accounts().await.unwrap_or_default();
            let result = match view {
                View::Home => service.page(account, reset).await.map(|p| {
                    (
                        p.items,
                        p.has_more,
                        p.failures.into_iter().map(|f| f.source_id).collect(),
                    )
                }),
                View::Bookmarks => service
                    .client
                    .bookmarks(None, 100)
                    .await
                    .map(|p| (p.items, false, vec![])),
                View::Notifications => {
                    let mut posts = vec![];
                    for a in &accounts {
                        if let Ok(page) = service.client.notifications(&a.id, None, 30).await {
                            posts.extend(page.items.into_iter().filter_map(|n| n.post));
                        }
                    }
                    Ok((posts, false, vec![]))
                }
                _ => Ok((vec![], false, vec![])),
            };
            (accounts, result)
        });
        self.load_task = Some(handle.abort_handle());
        cx.spawn(async move |this, cx| {
            if let Ok((accounts, result)) = handle.await {
                let _ = this.update(cx, |b, cx| {
                    if generation != b.generation {
                        return;
                    }
                    b.accounts = accounts;
                    if std::env::var_os("FEDIBENCH_PROFILE").is_some() {
                        eprintln!(
                            "timeline operation completed in {} ms",
                            started.elapsed().as_millis()
                        );
                    }
                    b.loading = false;
                    b.load_task = None;
                    match result {
                        Ok((posts, more, failures)) => {
                            if !refresh {
                                b.more = more;
                            }
                            b.failures = failures;
                            if refresh {
                                b.new_posts.extend(
                                    posts
                                        .into_iter()
                                        .filter(|p| {
                                            !b.posts.iter().any(|q| q.id == p.id)
                                                && !b.new_posts.iter().any(|q| q.id == p.id)
                                        })
                                        .collect::<Vec<_>>(),
                                );
                            } else {
                                let old = b.visible.len();
                                for p in posts {
                                    if !b.posts.iter().any(|q| q.id == p.id) && b.posts.len() < 2048
                                    {
                                        b.posts.push(p);
                                    }
                                }
                                b.visible = b
                                    .posts
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, p)| {
                                        (!b.media_only || !p.attachments.is_empty())
                                            && (!b.hide_reposts
                                                || p.metadata.get("repost").is_none()
                                                    && p.metadata.get("reblog").is_none()
                                                    && p.metadata
                                                        .get("reposted_by")
                                                        .is_none_or(|v| v.is_null()))
                                            && b.platform.is_none_or(|v| p.id.protocol == v)
                                    })
                                    .map(|(i, _)| i)
                                    .collect();
                                if old == 0 {
                                    b.list.reset(b.visible.len());
                                    b.list.scroll_to(ListOffset {
                                        item_ix: 0,
                                        offset_in_item: px(0.),
                                    });
                                } else if old <= b.visible.len() {
                                    b.list.splice(old..old, b.visible.len() - old);
                                } else {
                                    b.list.reset(b.visible.len());
                                }
                            }
                        }
                        Err(_) => {
                            b.message = Some("Unable to load this view. Retry to reconnect.".into())
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
        cx.notify();
    }
    pub fn fetch_media(&mut self, url: String, cx: &mut Context<Self>) {
        if matches!(
            self.media.get(&url),
            Some(MediaState::Loading | MediaState::Ready(_))
        ) {
            return;
        }
        if self.media.len() >= 64 {
            self.media.retain(|_, v| matches!(v, MediaState::Loading));
        }
        self.media.insert(url.clone(), MediaState::Loading);
        let client = self.service.client.clone();
        let request = url.clone();
        let handle = self.service.runtime.spawn(async move {
            let media = client
                .fetch_media(&request)
                .await
                .map_err(|_| "Attachment retrieval failed".to_owned())?;
            if !matches!(
                media.content_type.as_str(),
                "image/png" | "image/jpeg" | "image/webp"
            ) {
                return Err("Preview unavailable for this media type".to_owned());
            }
            let mut decoder = image::ImageReader::new(std::io::Cursor::new(media.bytes()))
                .with_guessed_format()
                .map_err(|_| "Unknown image format".to_owned())?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(4096);
            limits.max_image_height = Some(4096);
            limits.max_alloc = Some(32 * 1024 * 1024);
            decoder.limits(limits);
            let mut rgba = decoder
                .decode()
                .map_err(|_| {
                    "Preview unavailable · fixture bytes are not a decodable image".to_owned()
                })?
                .thumbnail(720, 420)
                .to_rgba8();
            for pixel in rgba.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Ok(std::sync::Arc::new(RenderImage::new(vec![
                image::Frame::new(rgba),
            ])))
        });
        cx.spawn(async move |this, cx| {
            let result = handle.await;
            let _ = this.update(cx, |b, cx| {
                let state = match result {
                    Ok(Ok(image)) => MediaState::Ready(image),
                    Ok(Err(message)) => MediaState::Unavailable(message),
                    Err(_) => MediaState::Unavailable("Preview interrupted".into()),
                };
                b.media.insert(url, state);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub fn select_post(&mut self, id: EntityId, cx: &mut Context<Self>) {
        if self.selected.as_ref() == Some(&id) {
            return;
        }
        self.selected = Some(id.clone());
        self.thread = None;
        self.menu_post = None;
        if let Some(task) = self.thread_task.take() {
            task.abort();
        }
        let client = self.service.client.clone();
        let request = id.clone();
        let handle = self
            .service
            .runtime
            .spawn(async move { client.thread(&request.source_id, &request.remote_id).await });
        self.thread_task = Some(handle.abort_handle());
        cx.spawn(async move |this, cx| {
            let result = handle.await;
            let _ = this.update(cx, |b, cx| {
                if b.selected.as_ref() == Some(&id) {
                    if let Ok(Ok(thread)) = result {
                        b.thread = Some((id, thread.ancestors.len(), thread.descendants.len()));
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
    pub fn account_for(&self, post: &Post) -> Option<String> {
        let matches = |a: &&Account| {
            a.source.protocol == post.id.protocol
                && (a.source.id == post.id.source_id
                    || post.id.origin.as_ref().is_some_and(|origin| {
                        origin.trim_end_matches('/') == a.source.endpoint.trim_end_matches('/')
                    }))
        };
        if let Some(account) = self
            .account
            .as_ref()
            .and_then(|id| self.accounts.iter().find(|a| &a.id == id))
            .filter(matches)
        {
            return Some(account.id.clone());
        }
        let mut compatible = self.accounts.iter().filter(matches);
        let first = compatible.next()?;
        compatible.next().is_none().then(|| first.id.clone())
    }
    pub fn act(&mut self, post: Post, action: PostAction, cx: &mut Context<Self>) {
        let Some(account) = self.account_for(&post) else {
            return;
        };
        if !self.pending.insert(post.id.clone()) {
            return;
        }
        let client = self.service.client.clone();
        let id = post.id.clone();
        let remote = id.remote_id.clone();
        let handle = self.service.runtime.spawn(async move {
            client
                .action_with_operation(&account, &remote, action, OperationId::new())
                .await
        });
        cx.spawn(async move |this, cx| {
            let result = handle.await;
            let _ = this.update(cx, |b, cx| {
                b.pending.remove(&id);
                if !matches!(result, Ok(Ok(()))) {
                    b.message = Some("Action could not be completed.".into());
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub fn bookmark(&mut self, post: Post, cx: &mut Context<Self>) {
        let id = post.id.clone();
        let remove = self.bookmarks.contains(&id);
        let client = self.service.client.clone();
        let handle = self.service.runtime.spawn(async move {
            if remove {
                client.remove_bookmark(&post.id).await
            } else {
                client.add_bookmark(&post).await
            }
        });
        cx.spawn(async move |this, cx| {
            let result = handle.await;
            let _ = this.update(cx, |b, cx| {
                if matches!(result, Ok(Ok(()))) {
                    if remove {
                        b.bookmarks.remove(&id);
                    } else {
                        b.bookmarks.insert(id);
                    }
                    if b.view == View::Bookmarks {
                        b.posts.clear();
                        b.filter();
                        b.load(true, cx);
                    }
                } else {
                    b.message = Some("Bookmark update failed.".into())
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub fn publish(&mut self, cx: &mut Context<Self>) {
        if self.publishing {
            return;
        }
        let Some(account) = self
            .reply_to
            .as_ref()
            .map(|(account, _)| account.clone())
            .or_else(|| {
                self.account
                    .clone()
                    .or_else(|| self.accounts.first().map(|a| a.id.clone()))
            })
        else {
            return;
        };
        if self.draft.trim().is_empty() {
            return;
        }
        self.publishing = true;
        let content = self.draft.clone();
        let reply = self.reply_to.as_ref().map(|(_, id)| id.clone());
        let client = self.service.client.clone();
        let handle = self.service.runtime.spawn(async move {
            client
                .create_post_with_operation(
                    &account,
                    &content,
                    reply.as_deref(),
                    &[],
                    OperationId::new(),
                )
                .await
        });
        cx.spawn(async move |this, cx| {
            let result = handle.await;
            let _ = this.update(cx, |b, cx| {
                b.publishing = false;
                match result {
                    Ok(Ok(post)) => {
                        b.compose = false;
                        b.draft.clear();
                        b.draft_input
                            .update(cx, |input, cx| input.set(String::new(), cx));
                        b.reply_to = None;
                        b.new_posts.push(post);
                    }
                    _ => b.message = Some("Publishing failed.".into()),
                }
                cx.notify();
            });
        })
        .detach();
    }
    pub fn search(&mut self, cx: &mut Context<Self>) {
        let client = self.service.client.clone();
        let query = self.query.clone();
        let accounts = self.accounts.clone();
        self.generation += 1;
        let generation = self.generation;
        self.loading = true;
        let handle = self.service.runtime.spawn(async move {
            let mut posts = vec![];
            for a in accounts {
                if let Ok(items) = client.search(&a.id, &query, 30).await {
                    posts.extend(items)
                }
            }
            posts
        });
        cx.spawn(async move |this, cx| {
            if let Ok(posts) = handle.await {
                let _ = this.update(cx, |b, cx| {
                    if b.generation == generation {
                        b.posts = posts;
                        b.loading = false;
                        b.filter();
                        cx.notify();
                    }
                });
            }
        })
        .detach();
        cx.notify();
    }
    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.visible.is_empty() {
            return;
        }
        let pos = self
            .visible
            .iter()
            .position(|i| Some(&self.posts[*i].id) == self.selected.as_ref())
            .unwrap_or(if delta > 0 { usize::MAX } else { 0 });
        let pos = if pos == usize::MAX {
            0
        } else {
            pos.saturating_add_signed(delta)
        }
        .min(self.visible.len() - 1);
        self.select_post(self.posts[self.visible[pos]].id.clone(), cx);
        self.list.scroll_to_reveal_item(pos);
        cx.notify();
    }
}
impl Render for Bench {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme();
        self.draft_input.update(cx, |input, _| input.set_theme(t));
        self.search_input.update(cx, |input, _| input.set_theme(t));
        let width: f32 = window.viewport_size().width.into();
        let left = self.prefs.menu_visible && width >= self.prefs.menu_width + 390.;
        let inspector_fits = width
            >= self.prefs.widget_width
                + if left {
                    self.prefs.menu_width + 430.
                } else {
                    430.
                };
        let right = self.prefs.widgets_visible && inspector_fits;
        let root = div()
            .id("bench")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .bg(t.canvas)
            .text_color(t.text)
            .text_size(px(13.))
            .font_family(".AppleSystemUIFont")
            .on_action(cx.listener(|b, _: &Compose, window, cx| {
                b.compose = true;
                b.reply_to = None;
                b.draft_input.read(cx).focus_handle(cx).focus(window);
                cx.notify()
            }))
            .on_action(cx.listener(|b, _: &Refresh, _, cx| b.load(true, cx)))
            .on_action(cx.listener(|b, _: &Search, window, cx| {
                b.navigate(View::Search, None, cx);
                b.search_input.read(cx).focus_handle(cx).focus(window);
            }))
            .on_action(cx.listener(|b, _: &Escape, window, cx| {
                b.focus.focus(window);
                b.compose = false;
                b.menu_post = None;
                b.compact_filters = false;
                cx.notify()
            }))
            .on_action(cx.listener(|b, _: &NextPost, _, cx| {
                if !b.compose && b.view != View::Search {
                    b.move_selection(1, cx)
                }
            }))
            .on_action(cx.listener(|b, _: &PreviousPost, _, cx| {
                if !b.compose && b.view != View::Search {
                    b.move_selection(-1, cx)
                }
            }))
            .on_action(|_: &Quit, _, cx| cx.quit())
            .on_action(|_: &FocusNext, window, _| window.focus_next())
            .on_action(|_: &FocusPrevious, window, _| window.focus_prev())
            .on_action(cx.listener(|b, _: &CopyPostText, _, cx| {
                if let Some((id, start, end)) = &b.text_selection
                    && let Some(p) = b.posts.iter().find(|p| &p.id == id)
                    && let Some(text) = p.content.get((*start).min(*end)..(*start).max(*end))
                {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
                }
            }))
            .on_key_down(cx.listener(|b, e: &KeyDownEvent, _, cx| {
                if e.keystroke.key == "enter" && b.view == View::Search && !b.compose {
                    b.search(cx);
                }
            }))
            .on_mouse_move(cx.listener(|b, e: &MouseMoveEvent, _, cx| {
                if let Some((left, start, base)) = b.drag {
                    let x: f32 = e.position.x.into();
                    if left {
                        b.prefs.menu_width = (base + x - start).clamp(168., 340.)
                    } else {
                        b.prefs.widget_width = (base - x + start).clamp(220., 380.)
                    }
                    cx.notify()
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|b, _, _, _| {
                    if b.drag.take().is_some() {
                        b.save();
                    }
                }),
            );
        root.when(left, |d| {
            d.child(views::menu::render(self, cx))
                .child(self.divider(true, cx))
        })
        .when(!left && self.prefs.menu_visible, |d| {
            d.child(views::menu::compact(self, cx))
        })
        .child(views::timeline::render(
            self,
            cx,
            self.prefs.menu_visible,
            inspector_fits,
        ))
        .when(right, |d| {
            d.child(self.divider(false, cx))
                .child(views::widgets::render(self, cx))
        })
    }
}
impl Bench {
    fn divider(&self, left: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme();
        div()
            .id(if left { "left-resize" } else { "right-resize" })
            .w(px(4.))
            .h_full()
            .flex_shrink_0()
            .cursor_col_resize()
            .bg(t.line)
            .hover(move |s| s.bg(t.accent))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |b, e: &MouseDownEvent, _, _| {
                    b.drag = Some((
                        left,
                        e.position.x.into(),
                        if left {
                            b.prefs.menu_width
                        } else {
                            b.prefs.widget_width
                        },
                    ));
                }),
            )
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        if let Some(task) = self.load_task.take() {
            task.abort();
        }
        if let Some(task) = self.thread_task.take() {
            task.abort();
        }
        if let Some(task) = self.auth_task.take() {
            task.abort();
        }
    }
}
