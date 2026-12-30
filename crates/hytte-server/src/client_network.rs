use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use ipnet::{IpNet, Ipv4Net, Ipv6Net};

use crate::app::AppState;
use crate::error::ApiError;
use crate::networks::Networks;

const FORWARDED_FOR: &str = "x-forwarded-for";

fn client(proxies: &Networks, peer: IpAddr, headers: &HeaderMap) -> IpAddr {
    if !proxies.contains(peer) {
        if is_local(peer) && headers.contains_key(FORWARDED_FOR) {
            tracing::warn!(
                "{peer} looks like a reverse proxy but is not in HYTTE_TRUSTED_PROXIES, \
                 so everyone behind it shares one login limit"
            );
        }
        return peer;
    }
    headers
        .get_all(FORWARDED_FOR)
        .iter()
        .rev()
        .flat_map(|value| value.to_str().unwrap_or_default().rsplit(','))
        .map_while(|ip| ip.trim().parse().ok())
        .map(|ip: IpAddr| ip.to_canonical())
        .find(|ip| !proxies.contains(*ip))
        .unwrap_or(peer)
}

const fn is_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback(),
        IpAddr::V6(ip) => ip.is_unique_local() || ip.is_loopback(),
    }
}

pub struct ClientNetwork(pub IpNet);

impl FromRequestParts<AppState> for ClientNetwork {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let ConnectInfo(peer) = ConnectInfo::<SocketAddr>::from_request_parts(parts, state)
            .await
            .map_err(anyhow::Error::from)?;
        let peer = peer.ip().to_canonical();
        Ok(Self(
            match client(&state.trusted_proxies, peer, &parts.headers) {
                IpAddr::V4(ip) => Ipv4Net::from(ip).into(),
                IpAddr::V6(ip) => Ipv6Net::new_assert(ip, 64).trunc().into(),
            },
        ))
    }
}
