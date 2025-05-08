use http::Uri;

#[doc = " Configuration of a proxy that a `Client` should pass requests to."]
#[doc = ""]
#[doc = " A `Proxy` has a couple pieces to it:"]
#[doc = ""]
#[doc = " - a URL of how to talk to the proxy"]
#[doc = " - rules on what `Client` requests should be directed to the proxy"]
#[doc = ""]
#[doc = " For instance, let's look at `Proxy::http`:"]
#[doc = ""]
#[doc = " ```rust"]
#[doc = " # fn run() -> Result<(), Box<dyn std::error::Error>> {"]
#[doc = " let proxy = reqwest::Proxy::http(\"https://secure.example\")?;"]
#[doc = " # Ok(())"]
#[doc = " # }"]
#[doc = " ```"]
#[doc = ""]
#[doc = " This proxy will intercept all HTTP requests, and make use of the proxy"]
#[doc = " at `https://secure.example`. A request to `http://hyper.rs` will talk"]
#[doc = " to your proxy. A request to `https://hyper.rs` will not."]
#[doc = ""]
#[doc = " Multiple `Proxy` rules can be configured for a `Client`. The `Client` will"]
#[doc = " check each `Proxy` in the order it was added. This could mean that a"]
#[doc = " `Proxy` added first with eager intercept rules, such as `Proxy::all`,"]
#[doc = " would prevent a `Proxy` later in the list from ever working, so take care."]
#[doc = ""]
#[doc = " By enabling the `\"socks\"` feature it is possible to use a socks proxy:"]
#[doc = " ```rust"]
#[doc = " # fn run() -> Result<(), Box<dyn std::error::Error>> {"]
#[doc = " let proxy = reqwest::Proxy::http(\"socks5://192.168.1.1:9000\")?;"]
#[doc = " # Ok(())"]
#[doc = " # }"]
#[doc = " ```"]
#[derive(Clone)]
pub(crate) struct Proxy {}

#[doc = " A particular scheme used for proxying requests."]
#[doc = ""]
#[doc = " For example, HTTP vs SOCKS5"]
#[derive(Clone)]
pub(crate) enum ProxyScheme {
    Http {},
    Https {},
    #[cfg(feature = "socks")]
    Socks4 {},
    #[cfg(feature = "socks")]
    Socks5 {},
}

impl Proxy {
    pub(crate) fn maybe_has_http_auth(&self) -> bool {
        panic!("minimization")
    }

    pub(crate) fn intercept<D: Dst>(&self, uri: &D) -> Option<ProxyScheme> {
        panic!("minimization")
    }
}

#[doc = " A helper trait to allow testing `Proxy::intercept` without having to"]
#[doc = " construct `hyper::client::connect::Destination`s."]
pub(crate) trait Dst {
    fn scheme(&self) -> &str;
    fn host(&self) -> &str;
    fn port(&self) -> Option<u16>;
}

#[doc(hidden)]
impl Dst for Uri {
    fn scheme(&self) -> &str {
        panic!("minimization")
    }

    fn host(&self) -> &str {
        panic!("minimization")
    }

    fn port(&self) -> Option<u16> {
        panic!("minimization")
    }
}
