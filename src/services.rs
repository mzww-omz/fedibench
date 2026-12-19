use fedibelt_sdk::{Client, DemoConfig, SdkError, TimelinePage, TimelineRequest, TimelineSession};
use std::{sync::Arc, time::Duration};
use tokio::{runtime::Runtime, sync::Mutex};
#[derive(Clone)]
pub struct Service {
    pub client: Client,
    pub demo_mode: bool,
    seed: Arc<tokio::sync::OnceCell<()>>,
    pub runtime: Arc<Runtime>,
    pub session: Arc<Mutex<Option<TimelineSession>>>,
}
impl Service {
    pub fn demo() -> Self {
        Self {
            demo_mode: true,
            seed: Arc::new(tokio::sync::OnceCell::new()),
            client: Client::demo(
                DemoConfig::new(7).latency(Duration::from_millis(
                    std::env::var("FEDIBENCH_DEMO_LATENCY_MS")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(120)
                        .min(3000),
                )),
            ),
            runtime: Arc::new(Runtime::new().expect("Tokio runtime")),
            session: Arc::new(Mutex::new(None)),
        }
    }
    pub fn live(path: &std::path::Path) -> anyhow::Result<Self> {
        let sources: Vec<fedibelt_sdk::Source> = serde_json::from_slice(&std::fs::read(path)?)?;
        let home = std::env::var_os("HOME")
            .ok_or_else(|| anyhow::anyhow!("Home directory unavailable"))?;
        let data = std::path::PathBuf::from(home).join("Library/Application Support/Fedibench");
        std::fs::create_dir_all(&data)?;
        let runtime = Arc::new(Runtime::new()?);
        let client = runtime.block_on(Client::open(
            fedibelt_sdk::ClientConfig::new()
                .database_file(data.join("accounts.db"))
                .sources(sources),
        ))?;
        Ok(Self {
            client,
            runtime,
            session: Arc::new(Mutex::new(None)),
            demo_mode: false,
            seed: Arc::new(tokio::sync::OnceCell::new()),
        })
    }
    /// Interactive terminal onboarding keeps password and private-key fields out
    /// of the native view state. The SDK owns credential persistence.
    pub fn authenticate_terminal(&self, source_id: &str) -> anyhow::Result<()> {
        use fedibelt_sdk::Protocol;
        use zeroize::Zeroizing;
        if self.demo_mode {
            anyhow::bail!("Authentication is unavailable in demo mode");
        }
        let source = self
            .client
            .sources()
            .iter()
            .find(|source| source.id == source_id)
            .ok_or_else(|| anyhow::anyhow!("Unknown source"))?;
        let prompt = |label: &str| rpassword::prompt_password(label).map(Zeroizing::new);
        self.runtime.block_on(async {
            match source.protocol {
                Protocol::Atproto => {
                    let identifier = prompt("Account identifier: ")?;
                    let password = prompt("App password: ")?;
                    self.client
                        .authenticate_atproto_password(source_id, &identifier, &password)
                        .await?;
                }
                Protocol::Lemmy => {
                    let identifier = prompt("Username or email: ")?;
                    let password = prompt("Password: ")?;
                    self.client
                        .authenticate_lemmy_password(source_id, &identifier, &password)
                        .await?;
                }
                Protocol::Nostr => {
                    let key = prompt("Private key: ")?;
                    self.client.add_account(source_id, &key).await?;
                }
                _ => {
                    let token = prompt("Existing access token: ")?;
                    self.client.add_account(source_id, &token).await?;
                }
            }
            Ok::<_, anyhow::Error>(())
        })
    }
    async fn seed_demo(&self) {
        if !self.demo_mode {
            return;
        }
        self.seed.get_or_init(||async {
            for (account,content) in [
                ("demo-account-mastodon","Spent the morning sorting notes from the independent publishing meetup. The most interesting thread was about how small communities maintain their own archives and keep knowledge discoverable."),
                ("demo-account-misskey","Working on a small photo essay about the city before sunrise. The light changes so quickly around the station that every walk feels a little different."),
                ("demo-account-atproto","A useful reminder from today's reading: good tools support the rhythms of the work. Small improvements to the everyday interactions add up."),
            ]{let _=self.client.create_post(account,content,None,&[]).await;}
        }).await;
    }
    pub async fn page(
        &self,
        account: Option<String>,
        reset: bool,
    ) -> Result<TimelinePage, SdkError> {
        self.seed_demo().await;
        let mut session = self.session.lock().await;
        if reset || session.is_none() {
            if let Some(mut old) = session.take() {
                old.close();
            }
            let request = match account {
                Some(id) => TimelineRequest::new().accounts(vec![id]),
                None => {
                    if self.demo_mode {
                        TimelineRequest::new()
                    } else {
                        let accounts = self.client.accounts().await?;
                        if accounts.is_empty() {
                            TimelineRequest::new()
                        } else {
                            TimelineRequest::new()
                                .accounts(accounts.into_iter().map(|a| a.id).collect())
                        }
                    }
                }
            };
            *session = Some(self.client.open_timeline(request).await?);
        }
        session.as_mut().unwrap().next(16).await
    }
}

/// Start a browser authorization flow and receive its callback on a temporary
/// loopback listener. Fedibelt validates callback state and exchanges credentials.
pub async fn browser_auth(
    client: Client,
    source: fedibelt_sdk::Source,
    browser: tokio::sync::oneshot::Sender<String>,
) -> anyhow::Result<fedibelt_sdk::Account> {
    use fedibelt_sdk::{MiAuthOptions, OAuthOptions, Protocol};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let origin = format!("http://127.0.0.1:{}", listener.local_addr()?.port());
    let redirect = format!("{origin}/callback");
    let flow = match source.protocol {
        Protocol::Mastodon | Protocol::Pixelfed => {
            client
                .begin_oauth(
                    &source.id,
                    OAuthOptions::new(&redirect).client_name("Fedibench"),
                )
                .await?
        }
        Protocol::Misskey => {
            client
                .begin_miauth(
                    &source.id,
                    MiAuthOptions::new().callback(&redirect).name("Fedibench"),
                )
                .await?
        }
        _ => anyhow::bail!("Browser authorization unavailable"),
    };
    browser
        .send(flow.authorization_url().to_owned())
        .map_err(|_| anyhow::anyhow!("Authorization cancelled"))?;
    let (mut stream, _) =
        tokio::time::timeout(Duration::from_secs(180), listener.accept()).await??;
    let mut request = Vec::new();
    tokio::time::timeout(Duration::from_secs(5), async {
        let mut byte = [0u8; 1];
        while request.len() < 8192 && !request.ends_with(b"\r\n\r\n") {
            if stream.read(&mut byte).await? == 0 {
                break;
            }
            request.push(byte[0]);
        }
        Ok::<_, std::io::Error>(())
    })
    .await??;
    let request = std::str::from_utf8(&request)?;
    let first = request.lines().next().unwrap_or_default();
    let mut parts = first.split_whitespace();
    if parts.next() != Some("GET") {
        anyhow::bail!("Invalid authorization callback");
    }
    let target = parts
        .next()
        .filter(|path| path.starts_with("/callback?"))
        .ok_or_else(|| anyhow::anyhow!("Invalid authorization callback"))?;
    let callback = format!("{origin}{target}");
    let result = flow.complete(&callback).await;
    let message = if result.is_ok() {
        "Account connected. Return to Fedibench."
    } else {
        "Authorization failed. Return to Fedibench to retry."
    };
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{message}",
        message.len()
    );
    let _ = stream.write_all(response.as_bytes()).await;
    Ok(result?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_pages_are_distinct_and_include_partial_failures() {
        let service = Service::demo();
        service.runtime.block_on(async {
            let first = service.page(None, true).await.unwrap();
            assert!(first.has_more);
            assert!(first.failures.iter().any(|f| f.source_id == "demo-flaky"));
            let second = service.page(None, false).await.unwrap();
            assert!(!second.items.is_empty());
            assert!(
                second
                    .items
                    .iter()
                    .all(|post| first.items.iter().all(|old| post.id != old.id))
            );
            service.client.shutdown().await.unwrap();
        });
    }
    #[test]
    fn account_actions_and_bookmarks_use_sdk_state() {
        let service = Service::demo();
        service.runtime.block_on(async {
            let page = service
                .page(Some("demo-account-mastodon".into()), true)
                .await
                .unwrap();
            let post = page.items.iter().find(|p| p.is_sensitive()).unwrap();
            service.client.add_bookmark(post).await.unwrap();
            assert!(
                service
                    .client
                    .bookmarks(None, 20)
                    .await
                    .unwrap()
                    .items
                    .iter()
                    .any(|p| p.id == post.id)
            );
            service
                .client
                .action(
                    "demo-account-mastodon",
                    &post.id.remote_id,
                    fedibelt_sdk::PostAction::Like,
                )
                .await
                .unwrap();
            let updated = service
                .client
                .account_post("demo-account-mastodon", &post.id.remote_id)
                .await
                .unwrap();
            assert_eq!(updated.metadata["viewer_liked"], true);
            service.client.remove_bookmark(&post.id).await.unwrap();
            assert!(
                service
                    .client
                    .bookmarks(None, 20)
                    .await
                    .unwrap()
                    .items
                    .is_empty()
            );
            service.client.shutdown().await.unwrap();
        });
    }
}
