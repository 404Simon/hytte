use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;

use crate::app::AppState;
use crate::error::ApiError;
use crate::networks::Networks;

fn client(proxies: &Networks, peer: IpAddr, headers: &HeaderMap) -> IpAddr {
    if !proxies.contains(peer) {
        return peer;
    }
    headers
        .get_all("x-forwarded-for")
        .iter()
        .rev()
        .flat_map(|value| value.to_str().unwrap_or_default().rsplit(','))
        .map_while(|ip| ip.trim().parse().ok())
        .map(|ip: IpAddr| ip.to_canonical())
        .find(|ip| !proxies.contains(*ip))
        .unwrap_or(peer)
}

pub struct ClientIp(pub IpAddr);

impl FromRequestParts<AppState> for ClientIp {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let ConnectInfo(peer) = ConnectInfo::<SocketAddr>::from_request_parts(parts, state)
            .await
            .map_err(anyhow::Error::from)?;
        let peer = peer.ip().to_canonical();
        Ok(Self(client(&state.trusted_proxies, peer, &parts.headers)))
    }
}
