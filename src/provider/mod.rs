pub mod dynv6;

use async_trait::async_trait;

use crate::config::Provider as ProviderCfg;
use crate::error::Result;
use crate::ip::RecordKind;

pub struct Upsert<'a> {
    pub zone: &'a str,
    pub sub: &'a str,
    pub fqdn: &'a str,
    pub kind: RecordKind,
    pub ip: &'a str,
    pub ttl: u32,
}

#[async_trait]
pub trait Provider: Send + Sync {
    /// 记录已一致时直接返回
    async fn upsert(&self, req: &Upsert<'_>) -> Result<()>;
}

pub fn build(cfg: &ProviderCfg, client: reqwest::Client) -> Box<dyn Provider> {
    let t = |v: &str| v.trim().to_string();
    match cfg {
        ProviderCfg::Dynv6 { token } => Box::new(dynv6::Dynv6::new(client, t(token))),
    }
}
