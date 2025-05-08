use url::Url;

#[doc = " A trait to try to convert some type into a `Url`."]
#[doc = ""]
#[doc = " This trait is \"sealed\", such that only types within reqwest can"]
#[doc = " implement it."]
pub(crate) trait IntoUrl: IntoUrlSealed { }

impl<'a> IntoUrl for &'a str { }

pub(crate) trait IntoUrlSealed {
    fn into_url(self) -> crate::Result<Url>;
    fn as_str(&self) -> &str;
}

impl IntoUrlSealed for Url {
    fn into_url(self) -> crate::Result<Url> {
        #[cfg(target_arch = "wasm32")]
        if self.scheme() == "blob" && self.path().starts_with("http") && self.as_str()[5..].into_url().is_ok() {
            return Ok(self);
        }
        if self.has_host() {
            Ok(self)
        } else {
            Err(crate::error::url_bad_scheme(self))
        }
    }

    fn as_str(&self) -> &str {
        panic!("minimization")
    }
}

impl<'a> IntoUrlSealed for &'a str {
    fn into_url(self) -> crate::Result<Url> {
        Url::parse(self).map_err(crate::error::builder)?.into_url()
    }

    fn as_str(&self) -> &str {
        panic!("minimization")
    }
}

pub(crate) fn try_uri(url: &Url) -> crate::Result<http::Uri> {
    url.as_str().parse().map_err(|_| crate::error::url_invalid_uri(url.clone()))
}
