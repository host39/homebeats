use homebeats_core::{Playlist, PlaylistEntry};

use crate::routes::library::serializer::time;
use crate::routes::subsonic::answer::{Element, Failure};
use crate::routes::subsonic::items::{seconds, song};
use crate::routes::subsonic::parameters::Item;
use crate::routes::subsonic::{Answer, Call};

/// Answers the calls of this module, `None` for others.
pub async fn answer(method: &str, call: &Call) -> Option<Answer> {
    let answer = match method {
        "getPlaylists" => list(call).await,
        "getPlaylist" => get(call).await,
        "createPlaylist" => create(call).await,
        "updatePlaylist" => update(call).await,
        "deletePlaylist" => delete(call).await,
        _ => return None,
    };
    Some(answer)
}

fn serialize(playlist: &Playlist, owner: &str) -> Element {
    let id = Item::Playlist(playlist.id).text();
    Element::new()
        .set("id", id.as_str())
        .set("name", playlist.name.as_str())
        .set("owner", owner)
        .set("public", false)
        .set("songCount", playlist.track_count)
        .set("duration", seconds(playlist.duration_ms))
        .set("created", time(playlist.created_at))
        .set("changed", time(playlist.updated_at))
        .set("coverArt", id.as_str())
}

async fn owner(call: &Call) -> Result<String, Failure> {
    Ok(call.state.identity.username(call.actor.user_id).await?)
}

async fn list(call: &Call) -> Answer {
    let owner = owner(call).await?;
    let playlists = call.state.playlists.list(call.actor.user_id).await?;
    let playlists = playlists.iter().map(|playlist| serialize(playlist, &owner));
    Ok(Element::new().one("playlists", Element::new().many("playlist", playlists)))
}

async fn get(call: &Call) -> Answer {
    let id = call.parameters.playlist("id")?;
    let playlist = call.state.playlists.get(call.actor.user_id, id).await?;
    whole(call, &playlist).await
}

async fn whole(call: &Call, playlist: &Playlist) -> Answer {
    let entries = entries(call, playlist).await?;
    let songs = entries.iter().map(|entry| song(&entry.track));
    let element = serialize(playlist, &owner(call).await?).many("entry", songs);
    Ok(Element::new().one("playlist", element))
}

async fn entries(call: &Call, playlist: &Playlist) -> Result<Vec<PlaylistEntry>, Failure> {
    let playlists = &call.state.playlists;
    Ok(playlists.entries(call.actor.user_id, playlist.id).await?)
}

/// Creates a playlist, or replaces the tracks of the one `playlistId` names.
async fn create(call: &Call) -> Answer {
    let (playlists, owner) = (&call.state.playlists, call.actor.user_id);
    let tracks = call.parameters.tracks("songId")?;
    let playlist = if call.parameters.get("playlistId").is_some() {
        let id = call.parameters.playlist("playlistId")?;
        playlists.replace(owner, id, &tracks).await?
    } else {
        let name = call.parameters.text("name")?;
        playlists.create(owner, name, &tracks).await?
    };
    whole(call, &playlist).await
}

async fn update(call: &Call) -> Answer {
    let (playlists, owner) = (&call.state.playlists, call.actor.user_id);
    let playlist = playlists
        .get(owner, call.parameters.playlist("playlistId")?)
        .await?;
    // Every parameter is read before the first change.
    let added = call.parameters.tracks("songIdToAdd")?;
    let entries = entries(call, &playlist).await?;
    let removed = call
        .parameters
        .all("songIndexToRemove")
        .map(|index| {
            let entry = index
                .parse()
                .ok()
                .and_then(|index: usize| entries.get(index));
            entry
                .map(|entry| entry.id)
                .ok_or_else(|| Failure::missing("songIndexToRemove"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    if let Some(name) = call.parameters.get("name") {
        playlists.rename(owner, playlist.id, name).await?;
    }
    if !added.is_empty() {
        playlists.append(owner, playlist.id, &added).await?;
    }
    for entry in removed {
        playlists.remove(owner, playlist.id, entry).await?;
    }
    Ok(Element::new())
}

async fn delete(call: &Call) -> Answer {
    let id = call.parameters.playlist("id")?;
    call.state.playlists.delete(call.actor.user_id, id).await?;
    Ok(Element::new())
}
