use std::fmt;
use std::future::Future;
use std::sync::Arc;
use std::task::ready;
use std::thread;
use std::time::Duration;
use log::error;
use log::trace;
use tokio::sync::mpsc;
use tokio::sync::oneshot;
use super::request::Request;
use super::request::RequestBuilder;
use super::response::Response;
use super::wait;
use crate::async_impl;
use crate::IntoUrl;
use crate::Method;

#[doc = " A `Client` to make Requests with."]
#[doc = ""]
#[doc = " The Client has various configuration values to tweak, but the defaults"]
#[doc = " are set to what is usually the most commonly desired value. To configure a"]
#[doc = " `Client`, use `Client::builder()`."]
#[doc = ""]
#[doc = " The `Client` holds a connection pool internally, so it is advised that"]
#[doc = " you create one and **reuse** it."]
#[doc = ""]
#[doc = " # Examples"]
#[doc = ""]
#[doc = " ```rust"]
#[doc = " use reqwest::blocking::Client;"]
#[doc = " #"]
#[doc = " # fn run() -> Result<(), reqwest::Error> {"]
#[doc = " let client = Client::new();"]
#[doc = " let resp = client.get(\"http://httpbin.org/\").send()?;"]
#[doc = " #   drop(resp);"]
#[doc = " #   Ok(())"]
#[doc = " # }"]
#[doc = ""]
#[doc = " ```"]
#[derive(Clone)]
pub struct Client {
    inner: ClientHandle,
}

#[doc = " A `ClientBuilder` can be used to create a `Client` with  custom configuration."]
#[doc = ""]
#[doc = " # Example"]
#[doc = ""]
#[doc = " ```"]
#[doc = " # fn run() -> Result<(), reqwest::Error> {"]
#[doc = " use std::time::Duration;"]
#[doc = ""]
#[doc = " let client = reqwest::blocking::Client::builder()"]
#[doc = "     .timeout(Duration::from_secs(10))"]
#[doc = "     .build()?;"]
#[doc = " # Ok(())"]
#[doc = " # }"]
#[doc = " ```"]
#[must_use]
pub(crate) struct ClientBuilder {
    inner: async_impl::ClientBuilder,
    timeout: Timeout,
}

impl ClientBuilder {
    #[doc = " Constructs a new `ClientBuilder`."]
    #[doc = ""]
    #[doc = " This is the same as `Client::builder()`."]
    pub(crate) fn new() -> Self {
        ClientBuilder {
            inner: async_impl::ClientBuilder::new(),
            timeout: Timeout::default(),
        }
    }
}

impl ClientBuilder {
    #[doc = " Returns a `Client` that uses this `ClientBuilder` configuration."]
    #[doc = ""]
    #[doc = " # Errors"]
    #[doc = ""]
    #[doc = " This method fails if TLS backend cannot be initialized, or the resolver"]
    #[doc = " cannot load the system configuration."]
    #[doc = ""]
    #[doc = " # Panics"]
    #[doc = ""]
    #[doc = " This method panics if called from within an async runtime. See docs on"]
    #[doc = " [`reqwest::blocking`][crate::blocking] for details."]
    pub(crate) fn build(self) -> crate::Result<Client> {
        ClientHandle::new(self).map(|handle| Client { inner: handle })
    }
}

impl Client {
    #[doc = " Constructs a new `Client`."]
    #[doc = ""]
    #[doc = " # Panic"]
    #[doc = ""]
    #[doc = " This method panics if TLS backend cannot be initialized, or the resolver"]
    #[doc = " cannot load the system configuration."]
    #[doc = ""]
    #[doc = " Use `Client::builder()` if you wish to handle the failure as an `Error`"]
    #[doc = " instead of panicking."]
    #[doc = ""]
    #[doc = " This method also panics if called from within an async runtime. See docs"]
    #[doc = " on [`reqwest::blocking`][crate::blocking] for details."]
    pub fn new() -> Client {
        ClientBuilder::new().build().expect("Client::new()")
    }

    #[doc = " Start building a `Request` with the `Method` and `Url`."]
    #[doc = ""]
    #[doc = " Returns a `RequestBuilder`, which will allow setting headers and"]
    #[doc = " request body before sending."]
    #[doc = ""]
    #[doc = " # Errors"]
    #[doc = ""]
    #[doc = " This method fails whenever supplied `Url` cannot be parsed."]
    pub fn request<U: IntoUrl>(&self, method: Method, url: U) -> RequestBuilder {
        let req = url.into_url().map(move |url| Request::new(method, url));
        RequestBuilder::new(self.clone(), req)
    }

    #[doc = " Executes a `Request`."]
    #[doc = ""]
    #[doc = " A `Request` can be built manually with `Request::new()` or obtained"]
    #[doc = " from a RequestBuilder with `RequestBuilder::build()`."]
    #[doc = ""]
    #[doc = " You should prefer to use the `RequestBuilder` and"]
    #[doc = " `RequestBuilder::send()`."]
    #[doc = ""]
    #[doc = " # Errors"]
    #[doc = ""]
    #[doc = " This method fails if there was an error while sending request,"]
    #[doc = " or redirect limit was exhausted."]
    pub(crate) fn execute(&self, request: Request) -> crate::Result<Response> {
        self.inner.execute_request(request)
    }
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        panic!("minimization")
    }
}

#[derive(Clone)]
struct ClientHandle {
    timeout: Timeout,
    inner: Arc<InnerClientHandle>,
}

type OneshotResponse = oneshot::Sender<crate::Result<async_impl::Response>>;
type ThreadSender = mpsc::UnboundedSender<(async_impl::Request, OneshotResponse)>;

struct InnerClientHandle {
    tx: Option<ThreadSender>,
    thread: Option<thread::JoinHandle<()>>,
}

impl ClientHandle {
    fn new(builder: ClientBuilder) -> crate::Result<ClientHandle> {
        let timeout = builder.timeout;
        let builder = builder.inner;
        let (tx, rx) = mpsc::unbounded_channel::<(async_impl::Request, OneshotResponse)>();
        let (spawn_tx, spawn_rx) = oneshot::channel::<crate::Result<()>>();
        let handle = thread::Builder::new().name("reqwest-internal-sync-runtime".into()).spawn(move || {
            use tokio::runtime;

            let rt =
                match runtime::Builder::new_current_thread().enable_all().build().map_err(crate::error::builder) {
                    Err(e) => {
                        if let Err(e) = spawn_tx.send(Err(e)) {
                            error!("Failed to communicate runtime creation failure: {e:?}");
                        }
                        return;
                    },
                    Ok(v) => v,
                };
            let f = async move {
                let client = match builder.build() {
                    Err(e) => {
                        if let Err(e) = spawn_tx.send(Err(e)) {
                            error!("Failed to communicate client creation failure: {e:?}");
                        }
                        return;
                    },
                    Ok(v) => v,
                };
                if let Err(e) = spawn_tx.send(Ok(())) {
                    error!("Failed to communicate successful startup: {e:?}");
                    return;
                }
                let mut rx = rx;
                while let Some((req, req_tx)) = rx.recv().await {
                    let req_fut = client.execute(req);
                    tokio::spawn(forward(req_fut, req_tx));
                }
                trace!("({:?}) Receiver is shutdown", thread::current().id());
            };
            trace!("({:?}) start runtime::block_on", thread::current().id());
            rt.block_on(f);
            trace!("({:?}) end runtime::block_on", thread::current().id());
            drop(rt);
            trace!("({:?}) finished", thread::current().id());
        }).map_err(crate::error::builder)?;
        match wait::timeout(spawn_rx, None) {
            Ok(Ok(())) => (),
            Ok(Err(err)) => return Err(err),
            Err(_canceled) => event_loop_panicked(),
        }
        let inner_handle = Arc::new(InnerClientHandle {
            tx: Some(tx),
            thread: Some(handle),
        });
        Ok(ClientHandle {
            timeout,
            inner: inner_handle,
        })
    }

    fn execute_request(&self, req: Request) -> crate::Result<Response> {
        let (tx, rx) = oneshot::channel();
        let (req, body) = req.into_async();
        let url = req.url().clone();
        let timeout = req.timeout().copied().or(self.timeout.0);
        self.inner.tx.as_ref().expect("core thread exited early").send((req, tx)).expect("core thread panicked");
        let result: Result<crate::Result<async_impl::Response>, wait::Waited<crate::Error>> =
            if let Some(body) = body {
                let f = async move {
                    body.send().await?;
                    rx.await.map_err(|_canceled| event_loop_panicked())
                };
                wait::timeout(f, timeout)
            } else {
                let f = async move {
                    rx.await.map_err(|_canceled| event_loop_panicked())
                };
                wait::timeout(f, timeout)
            };
        match result {
            Ok(Err(err)) => Err(err.with_url(url)),
            Ok(Ok(res)) => Ok(Response::new(res, timeout, KeepCoreThreadAlive(Some(self.inner.clone())))),
            Err(wait::Waited::TimedOut(e)) => Err(crate::error::request(e).with_url(url)),
            Err(wait::Waited::Inner(err)) => Err(err.with_url(url)),
        }
    }
}

async fn forward<F>(fut: F, mut tx: OneshotResponse)
where
    F: Future<Output = crate::Result<async_impl::Response>> {
    use std::task::Poll;

    futures_util::pin_mut!(fut);
    let res = std::future::poll_fn(|cx| {
        match fut.as_mut().poll(cx) {
            Poll::Ready(val) => Poll::Ready(Some(val)),
            Poll::Pending => {
                ready!(tx.poll_closed(cx));
                Poll::Ready(None)
            },
        }
    }).await;
    if let Some(res) = res {
        let _ = tx.send(res);
    }
}

#[derive(Clone, Copy)]
struct Timeout(Option<Duration>);

impl Default for Timeout {
    fn default() -> Timeout {
        Timeout(Some(Duration::from_secs(30)))
    }
}

pub(crate) struct KeepCoreThreadAlive(
    #[allow(dead_code)]
    Option<Arc<InnerClientHandle>>,
);

#[cold]
#[inline(never)]
fn event_loop_panicked() -> ! {
    panic!("minimization")
}
