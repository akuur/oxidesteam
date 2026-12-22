use crate::models::{
    AppBranchInfo, AppDepotInspection, ChatMessage, DepotMetadata, FriendEntry, GuardKind,
    PersonaStatus, SavedSession,
};
use keyvalues_parser::{Obj, Vdf};
use std::collections::HashMap;
use std::sync::Arc;
use steam_vent::{Connection, ConnectionTrait, ServerList};
use steam_vent_proto_steam::steammessages_clientserver_friends::{
    CMsgClientChangeStatus, CMsgClientFriendsList, CMsgClientPersonaState,
    CMsgClientRequestFriendData,
};
use steam_vent_proto_steam::steammessages_friendmessages_steamclient::{
    CFriendMessages_GetRecentMessages_Request, CFriendMessages_IncomingMessage_Notification,
    CFriendMessages_SendMessage_Request,
};
use steam_vent_proto_steam::steammessages_player_steamclient::{
    CPlayer_GetOwnedGames_Request, CPlayer_GetPlayerLinkDetails_Request,
};
use steamid_ng::SteamID;
use steamroom::apps::AccessToken;
use steamroom::auth::GuardType;
use steamroom::client::{LoggedIn, SteamClient};
use steamroom::connection::CmServer;
use steamroom::depot::AppId;
use steamroom_client::login::{
    ApprovedAuth, CredentialsLoginFlow, GuardChallenge, LoginBuilder, MobileChallenge,
};
use tokio::sync::Mutex;
use tokio_stream::StreamExt;

#[derive(Debug, Clone)]
pub struct OwnedGameInfo {
    pub appid: u32,
    pub name: String,
    pub playtime_forever_mins: u32,
    pub playtime_2weeks_mins: u32,
    pub icon_hash: Option<String>,
    pub last_played: Option<i64>,
}

pub enum PendingGuard {
    Code(GuardChallenge),
    Mobile(MobileChallenge),
}

pub struct AuthSessionResult {
    pub account_name: String,
    pub refresh_token: String,
    pub steam_id: u64,
    pub server_count: usize,
    pub room_client: Arc<Mutex<SteamClient<LoggedIn>>>,
    pub vent_conn: Connection,
}

/// Discovers live Steam CM servers and reports server count (anonymous, read-only).
pub async fn discover_cm_servers() -> Result<ServerList, String> {
    ServerList::discover()
        .await
        .map_err(|e| format!("Failed discovering Steam CM servers: {e}"))
}

/// Connect anonymously to Steam CM (both `steamroom` for PICS/depots and `steam-vent` for RPC check).
pub async fn connect_anonymous()
-> Result<(usize, u64, Arc<Mutex<SteamClient<LoggedIn>>>, Connection), String> {
    let servers = CmServer::fetch()
        .await
        .map_err(|e| format!("Failed fetching CM server list: {e}"))?;
    let server_count = servers.len();

    let (room_client, vent_list) = tokio::join!(
        LoginBuilder::new().anonymous().login(),
        ServerList::discover(),
    );

    let room_client =
        room_client.map_err(|e| format!("Anonymous steamroom CM logon failed: {e}"))?;
    let vent_list = vent_list.map_err(|e| format!("steam-vent server discovery failed: {e}"))?;
    let vent_conn = Connection::anonymous(&vent_list)
        .await
        .map_err(|e| format!("Anonymous steam-vent CM logon failed: {e}"))?;
    let steam_id: u64 = vent_conn.steam_id().into();

    Ok((
        server_count,
        steam_id,
        Arc::new(Mutex::new(room_client)),
        vent_conn,
    ))
}

/// Resume session using a saved refresh token.
pub async fn connect_with_refresh_token(
    session: &SavedSession,
) -> Result<AuthSessionResult, String> {
    let servers = CmServer::fetch()
        .await
        .map_err(|e| format!("CM discovery failed: {e}"))?;
    let server_count = servers.len();

    let room_client = LoginBuilder::new()
        .device_name("OxideSteam (Linux)")
        .with_refresh_token(&session.account_name, &session.refresh_token)
        .login()
        .await
        .map_err(|e| format!("Saved session rejected by Steam: {e}"))?;

    let vent_list = ServerList::discover()
        .await
        .map_err(|e| format!("steam-vent server discovery failed: {e}"))?;
    let vent_conn = Connection::access(&vent_list, &session.account_name, &session.refresh_token)
        .await
        .map_err(|e| format!("steam-vent token logon failed: {e}"))?;

    let steam_id: u64 = vent_conn.steam_id().into();
    Ok(AuthSessionResult {
        account_name: session.account_name.clone(),
        refresh_token: session.refresh_token.clone(),
        steam_id,
        server_count,
        room_client: Arc::new(Mutex::new(room_client)),
        vent_conn,
    })
}

/// Complete auth from an `ApprovedAuth` produced by QR or credentials flow.
pub async fn finalize_approved_auth(
    approved: ApprovedAuth,
    fallback_account: &str,
) -> Result<AuthSessionResult, String> {
    let tokens = approved.tokens().clone();
    let account_name = tokens
        .account_name
        .clone()
        .unwrap_or_else(|| fallback_account.to_string());
    let refresh_token = tokens.refresh_token.clone();

    let servers = CmServer::fetch()
        .await
        .map_err(|e| format!("CM server discovery failed: {e}"))?;
    let server_count = servers.len();

    let room_client = approved
        .finish()
        .await
        .map_err(|e| format!("Steam logon failed: {e}"))?;

    let vent_list = ServerList::discover()
        .await
        .map_err(|e| format!("steam-vent server discovery failed: {e}"))?;
    let vent_conn = Connection::access(&vent_list, &account_name, &refresh_token)
        .await
        .map_err(|e| format!("steam-vent logon failed: {e}"))?;

    let steam_id: u64 = vent_conn.steam_id().into();
    Ok(AuthSessionResult {
        account_name,
        refresh_token,
        steam_id,
        server_count,
        room_client: Arc::new(Mutex::new(room_client)),
        vent_conn,
    })
}

/// Start QR login flow and return the challenge URL + future handle.
pub async fn start_qr_login() -> Result<steamroom_client::login::QrLoginFlow, String> {
    LoginBuilder::new()
        .device_name("OxideSteam (Linux)")
        .with_qr()
        .begin()
        .await
        .map_err(|e| format!("Failed starting QR auth session: {e}"))
}

/// Start credential login flow; returns either approved auth or pending 2FA challenge.
pub async fn start_password_login(
    account: &str,
    password: &str,
) -> Result<Result<ApprovedAuth, PendingGuard>, String> {
    let flow = LoginBuilder::new()
        .device_name("OxideSteam (Linux)")
        .with_credentials(account, password)
        .begin()
        .await
        .map_err(|e| format!("Password sign-in failed: {e}"))?;

    match flow {
        CredentialsLoginFlow::Approved(approved) => Ok(Ok(approved)),
        CredentialsLoginFlow::NeedsGuardCode(challenge) => Ok(Err(PendingGuard::Code(challenge))),
        CredentialsLoginFlow::NeedsMobileConfirm(challenge) => {
            Ok(Err(PendingGuard::Mobile(challenge)))
        }
        _ => Err("Steam returned an unsupported authentication step".to_string()),
    }
}

pub fn guard_kind_to_steamroom(kind: GuardKind) -> GuardType {
    match kind {
        GuardKind::DeviceCode => GuardType::DeviceCode,
        GuardKind::EmailCode => GuardType::EmailCode,
        GuardKind::DeviceConfirmation => GuardType::DeviceConfirmation,
    }
}

/// Fetch owned games using the authenticated `steam-vent` CM connection.
pub async fn fetch_owned_games(conn: &Connection) -> Result<Vec<OwnedGameInfo>, String> {
    let req = CPlayer_GetOwnedGames_Request {
        steamid: Some(conn.steam_id().into()),
        include_appinfo: Some(true),
        include_played_free_games: Some(true),
        ..CPlayer_GetOwnedGames_Request::default()
    };
    let resp = conn
        .service_method(req)
        .await
        .map_err(|e| format!("GetOwnedGames RPC failed: {e}"))?;

    let games = resp
        .games
        .into_iter()
        .map(|g| OwnedGameInfo {
            appid: g.appid() as u32,
            name: if g.name().is_empty() {
                format!("App {}", g.appid())
            } else {
                g.name().to_string()
            },
            playtime_forever_mins: g.playtime_forever().max(0) as u32,
            playtime_2weeks_mins: g.playtime_2weeks().max(0) as u32,
            icon_hash: if g.img_icon_url().is_empty() {
                None
            } else {
                Some(g.img_icon_url().to_string())
            },
            last_played: (g.rtime_last_played() > 0).then(|| g.rtime_last_played() as i64),
        })
        .collect();
    Ok(games)
}

/// Set own online persona state on Steam CM.
pub async fn set_persona_status(conn: &Connection, status: PersonaStatus) -> Result<(), String> {
    conn.send(CMsgClientChangeStatus {
        persona_state: Some(status.to_steam_i32() as u32),
        ..Default::default()
    })
    .await
    .map_err(|e| format!("Failed updating Steam status: {e}"))
}

/// Send a Steam chat message to a friend.
pub async fn send_friend_message(
    conn: &Connection,
    friend_steam_id: u64,
    text: &str,
) -> Result<(), String> {
    let req = CFriendMessages_SendMessage_Request {
        steamid: Some(friend_steam_id),
        message: Some(text.to_string()),
        chat_entry_type: Some(1),
        ..CFriendMessages_SendMessage_Request::default()
    };
    conn.service_method(req)
        .await
        .map_err(|e| format!("Failed sending chat message: {e}"))?;
    Ok(())
}

/// Fetch recent chat message history for a friend conversation.
pub async fn fetch_chat_history(
    conn: &Connection,
    friend_steam_id: u64,
    friend_name: &str,
    my_name: &str,
) -> Result<Vec<ChatMessage>, String> {
    let my_steam_id: u64 = conn.steam_id().into();
    let my_account_id = conn.steam_id().account_id();

    let req = CFriendMessages_GetRecentMessages_Request {
        steamid1: Some(my_steam_id),
        steamid2: Some(friend_steam_id),
        count: Some(50),
        most_recent_conversation: Some(true),
        ..CFriendMessages_GetRecentMessages_Request::default()
    };
    let resp = conn
        .service_method(req)
        .await
        .map_err(|e| format!("Failed fetching chat history: {e}"))?;

    let mut messages: Vec<ChatMessage> = resp
        .messages
        .into_iter()
        .map(|m| {
            let is_outgoing = m.accountid() == my_account_id;
            let from_steam_id = if is_outgoing {
                my_steam_id
            } else {
                friend_steam_id
            };
            ChatMessage {
                from_steam_id,
                sender_name: if is_outgoing {
                    my_name.to_string()
                } else {
                    friend_name.to_string()
                },
                text: m.message().to_string(),
                timestamp: m.timestamp() as i64,
                is_outgoing,
            }
        })
        .collect();
    messages.sort_by_key(|m| m.timestamp);
    Ok(messages)
}

/// Fetches the signed-in user's public Steam display name (IGN) and avatar SHA-1 hex hash.
pub async fn fetch_own_profile(
    conn: &Connection,
    steam_id: u64,
) -> (Option<String>, Option<String>) {
    let req = CPlayer_GetPlayerLinkDetails_Request {
        steamids: vec![steam_id],
        ..Default::default()
    };
    let Ok(resp) = conn.service_method(req).await else {
        return (None, None);
    };
    let Some(pub_data) = resp.accounts.first().and_then(|a| a.public_data.as_ref()) else {
        return (None, None);
    };
    let name = pub_data
        .persona_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let avatar = pub_data
        .sha_digest_avatar
        .as_ref()
        .filter(|h| !h.is_empty() && h.iter().any(|&b| b != 0))
        .map(hex::encode);
    (name, avatar)
}

/// Spawns live listeners for friends list and persona state updates.
pub fn spawn_social_listeners(
    conn: Connection,
    on_friends: impl Fn(Vec<FriendEntry>) + Send + Sync + 'static,
    on_self_persona: impl Fn(String, Option<PersonaStatus>) + Send + Sync + 'static,
) -> Vec<tokio::task::JoinHandle<()>> {
    let friends_map: Arc<Mutex<HashMap<u64, FriendEntry>>> = Arc::new(Mutex::new(HashMap::new()));
    let on_friends = Arc::new(on_friends);
    let my_steam_id: u64 = conn.steam_id().into();

    let mut handles = Vec::new();

    // 1. Friends list listener
    {
        let conn_c = conn.clone();
        let fmap = friends_map.clone();
        let cb = on_friends.clone();
        handles.push(tokio::spawn(async move {
            let mut stream = conn_c.on::<CMsgClientFriendsList>();
            while let Some(Ok(list)) = stream.next().await {
                let incremental = list.bincremental();
                let mut to_request = Vec::new();
                {
                    let mut map = fmap.lock().await;
                    if !incremental {
                        map.clear();
                    }
                    for f in &list.friends {
                        let sid = f.ulfriendid();
                        let rel = f.efriendrelationship();
                        // Steam friend relationship 3 = Friend
                        if rel == 3 && sid != 0 {
                            map.entry(sid).or_insert_with(|| FriendEntry {
                                steam_id: sid,
                                persona_name: format!(
                                    "{}",
                                    SteamID::from_steam64(sid)
                                        .map(|s| s.account_id())
                                        .unwrap_or(0)
                                ),
                                avatar_hash: None,
                                status: PersonaStatus::Offline,
                                game_id: 0,
                                game_name: None,
                                rich_presence: None,
                                last_seen_online: None,
                                unread_count: 0,
                            });
                            to_request.push(sid);
                        } else if incremental && rel != 3 {
                            map.remove(&sid);
                        }
                    }
                    let snapshot = sorted_friends(&map);
                    cb(snapshot);
                }
                if !to_request.is_empty() {
                    let _ = conn_c
                        .send(CMsgClientRequestFriendData {
                            persona_state_requested: Some(0x1 | 0x2 | 0x10 | 0x40 | 0x100 | 0x800),
                            friends: to_request,
                            ..Default::default()
                        })
                        .await;
                }
            }
        }));
    }

    // 2. Persona state updates listener
    {
        let fmap = friends_map.clone();
        let cb = on_friends.clone();
        let conn_self = conn.clone();
        handles.push(tokio::spawn(async move {
            let mut stream = conn.on::<CMsgClientPersonaState>();
            while let Some(Ok(update)) = stream.next().await {
                let mut touched = false;
                let mut map = fmap.lock().await;
                for p in update.friends {
                    let sid = p.friendid();
                    if sid == my_steam_id {
                        let name = p.player_name().to_string();
                        if !name.is_empty() {
                            on_self_persona(
                                name,
                                p.persona_state.map(PersonaStatus::from_steam_u32),
                            );
                        }
                        continue;
                    }
                    if let Some(entry) = map.get_mut(&sid) {
                        if let Some(name) = p.player_name.as_ref().filter(|n| !n.is_empty()) {
                            entry.persona_name = name.clone();
                        }
                        if let Some(st) = p.persona_state {
                            entry.status = PersonaStatus::from_steam_u32(st);
                        }
                        if let Some(gid) = p.game_played_app_id {
                            entry.game_id = gid;
                        }
                        if let Some(gname) = p.game_name.as_ref() {
                            entry.game_name = (!gname.is_empty()).then(|| gname.clone());
                        }
                        if let Some(hash) = p.avatar_hash.as_ref().filter(|h| !h.is_empty()) {
                            entry.avatar_hash = Some(hex::encode(hash));
                        }
                        if let Some(seen) = p.last_seen_online.filter(|&v| v > 0) {
                            entry.last_seen_online = Some(seen as i64);
                        }
                        for kv in &p.rich_presence {
                            if kv.key() == "status" && !kv.value().is_empty() {
                                entry.rich_presence = Some(kv.value().to_string());
                            }
                        }
                        touched = true;
                    }
                }
                if touched {
                    cb(sorted_friends(&map));
                }
            }
        }));
        if my_steam_id != 0 {
            handles.push(tokio::spawn(async move {
                let _ = conn_self
                    .send(CMsgClientRequestFriendData {
                        persona_state_requested: Some(0x1 | 0x2 | 0x10 | 0x40 | 0x100 | 0x800),
                        friends: vec![my_steam_id],
                        ..Default::default()
                    })
                    .await;
            }));
        }
    }

    handles
}

pub fn spawn_chat_listener(
    conn: Connection,
    on_chat: impl Fn(ChatMessage) + Send + Sync + 'static,
) -> tokio::task::JoinHandle<()> {
    let my_steam_id: u64 = conn.steam_id().into();
    tokio::spawn(async move {
        let mut stream = conn.on_notification::<CFriendMessages_IncomingMessage_Notification>();
        while let Some(Ok(msg)) = stream.next().await {
            let text = msg.message().to_string();
            if text.is_empty() {
                continue;
            }
            let friend_sid = msg.steamid_friend();
            let is_echo = msg.local_echo();
            let ts = if msg.rtime32_server_timestamp() > 0 {
                msg.rtime32_server_timestamp() as i64
            } else {
                chrono::Utc::now().timestamp()
            };
            on_chat(ChatMessage {
                from_steam_id: if is_echo { my_steam_id } else { friend_sid },
                sender_name: if is_echo {
                    "You".to_string()
                } else {
                    format!(
                        "{}",
                        SteamID::from_steam64(friend_sid)
                            .map(|s| s.account_id())
                            .unwrap_or(0)
                    )
                },
                text,
                timestamp: ts,
                is_outgoing: is_echo,
            });
        }
    })
}

fn sorted_friends(map: &HashMap<u64, FriendEntry>) -> Vec<FriendEntry> {
    let mut list: Vec<FriendEntry> = map.values().cloned().collect();
    list.sort_by(|a, b| {
        let rank = |f: &FriendEntry| {
            if f.is_in_game() {
                0
            } else if f.status != PersonaStatus::Offline && f.status != PersonaStatus::Invisible {
                1
            } else {
                2
            }
        };
        rank(a).cmp(&rank(b)).then_with(|| {
            a.persona_name
                .to_lowercase()
                .cmp(&b.persona_name.to_lowercase())
        })
    });
    list
}

/// Inspect an app's public/accessible PICS product info, branches, and depots over Steam CM.
pub async fn inspect_app_depots(
    client: Arc<Mutex<SteamClient<LoggedIn>>>,
    appid: u32,
) -> Result<AppDepotInspection, String> {
    let guard = client.lock().await;
    let tokens = guard
        .pics_get_access_tokens(&[AppId(appid)])
        .await
        .unwrap_or_default();
    let token = tokens
        .into_iter()
        .find(|t| t.app_id == AppId(appid))
        .unwrap_or(AccessToken {
            app_id: AppId(appid),
            token: 0,
        });
    let infos = guard
        .pics_get_product_info(&[token])
        .await
        .map_err(|e| format!("PICS product info failed for app {appid}: {e}"))?;
    drop(guard);

    let info = infos
        .into_iter()
        .find(|a| a.app_id == Some(AppId(appid)))
        .ok_or_else(|| format!("Steam returned no PICS entry for app {appid}"))?;

    let kv_bytes = info
        .kv_data
        .ok_or_else(|| format!("App {appid} returned empty PICS buffer"))?;
    let kv_text = String::from_utf8_lossy(&kv_bytes);
    let cleaned = kv_text.trim().trim_matches('\0');
    parse_pics_vdf(appid, info.change_number.unwrap_or(0), cleaned)
}

/// Parses Steam PICS text VDF into structured branch and depot metadata.
pub fn parse_pics_vdf(
    appid: u32,
    change_number: u32,
    vdf_text: &str,
) -> Result<AppDepotInspection, String> {
    let vdf = keyvalues_parser::parse(vdf_text)
        .map(Vdf::from)
        .map_err(|e| format!("PICS VDF parse error: {e}"))?;
    let root = vdf
        .value
        .get_obj()
        .ok_or_else(|| "PICS root is not a VDF object".to_string())?;

    let common = get_obj(root, "common");
    let name = common
        .and_then(|c| get_str(c, "name"))
        .unwrap_or_else(|| format!("App {appid}"));
    let app_type = common
        .and_then(|c| get_str(c, "type"))
        .unwrap_or_else(|| "Unknown".to_string());

    let mut branches = Vec::new();
    let mut depots = Vec::new();
    let mut latest_public_build_id = None;

    if let Some(depots_obj) = get_obj(root, "depots") {
        if let Some(branches_obj) = get_obj(depots_obj, "branches") {
            for (b_name, b_vals) in branches_obj.iter() {
                let Some(b_obj) = b_vals.first().and_then(|v| v.get_obj()) else {
                    continue;
                };
                let build_id = get_str(b_obj, "buildid").and_then(|s| s.parse::<u32>().ok());
                if b_name == "public" {
                    latest_public_build_id = build_id;
                }
                branches.push(AppBranchInfo {
                    name: b_name.to_string(),
                    build_id,
                    time_updated: get_str(b_obj, "timeupdated").and_then(|s| s.parse::<i64>().ok()),
                    description: get_str(b_obj, "description").filter(|s| !s.is_empty()),
                    pwd_required: get_str(b_obj, "pwdrequired").as_deref() == Some("1"),
                });
            }
            branches.sort_by(|a, b| {
                if a.name == "public" {
                    std::cmp::Ordering::Less
                } else if b.name == "public" {
                    std::cmp::Ordering::Greater
                } else {
                    a.name.cmp(&b.name)
                }
            });
        }

        for (key, vals) in depots_obj.iter() {
            let Ok(depot_id) = key.parse::<u32>() else {
                continue;
            };
            let Some(d_obj) = vals.first().and_then(|v| v.get_obj()) else {
                continue;
            };
            let d_name = get_str(d_obj, "name").unwrap_or_else(|| format!("Depot {depot_id}"));
            let os_list = get_obj(d_obj, "config").and_then(|c| get_str(c, "oslist"));
            let max_size = get_str(d_obj, "maxsize").and_then(|s| s.parse::<u64>().ok());
            let shared_install = get_str(d_obj, "depotfromapp").and_then(|s| s.parse::<u32>().ok());
            let is_dlc_or_shared = shared_install.is_some() || get_str(d_obj, "dlcappid").is_some();

            let mut branch_manifests = Vec::new();
            let mut public_manifest_id = None;
            if let Some(m_obj) = get_obj(d_obj, "manifests") {
                for (b_name, m_vals) in m_obj.iter() {
                    // Modern format: manifests.<branch>.gid = "12345"
                    // Older format: manifests.<branch> = "12345"
                    let gid = m_vals.first().and_then(|v| {
                        v.get_str().and_then(|s| s.parse::<u64>().ok()).or_else(|| {
                            v.get_obj()
                                .and_then(|o| get_str(o, "gid"))
                                .and_then(|s| s.parse::<u64>().ok())
                        })
                    });
                    if let Some(gid_val) = gid {
                        if b_name == "public" {
                            public_manifest_id = Some(gid_val);
                        }
                        branch_manifests.push((b_name.to_string(), gid_val));
                    }
                }
            }

            depots.push(DepotMetadata {
                depot_id,
                name: d_name,
                os_list,
                max_size,
                public_manifest_id,
                branch_manifests,
                is_dlc_or_shared,
                shared_install,
            });
        }
        depots.sort_by_key(|d| d.depot_id);
    }

    Ok(AppDepotInspection {
        appid,
        name,
        app_type,
        change_number,
        latest_public_build_id,
        branches,
        depots,
    })
}

fn get_obj<'a>(obj: &'a Obj<'a>, key: &str) -> Option<&'a Obj<'a>> {
    obj.get(key)?.first()?.get_obj()
}

fn get_str(obj: &Obj<'_>, key: &str) -> Option<String> {
    obj.get(key)?.first()?.get_str().map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pics_product_info_vdf() {
        let sample = r#"
"appinfo"
{
    "appid" "440"
    "common"
    {
        "name" "Team Fortress 2"
        "type" "Game"
    }
    "depots"
    {
        "441"
        {
            "config"
            {
                "oslist" "linux"
            }
            "manifests"
            {
                "public"
                {
                    "gid" "1234567890123"
                    "size" "555555"
                }
            }
        }
        "branches"
        {
            "public"
            {
                "buildid" "999999"
                "timeupdated" "1700000000"
            }
        }
    }
}
"#;
        let parsed = parse_pics_vdf(440, 42, sample).unwrap();
        assert_eq!(parsed.name, "Team Fortress 2");
        assert_eq!(parsed.app_type, "Game");
        assert_eq!(parsed.latest_public_build_id, Some(999999));
        assert_eq!(parsed.depots.len(), 1);
        assert_eq!(parsed.depots[0].depot_id, 441);
        assert_eq!(parsed.depots[0].os_list.as_deref(), Some("linux"));
        assert_eq!(parsed.depots[0].public_manifest_id, Some(1234567890123));
    }
}
