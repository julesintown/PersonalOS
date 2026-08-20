//! Object endpoints: local import, remote open (cached), Keep (pinned),
//! content read. Implements the "no downloads" model (briefing §10, Test A).

use crate::state::{ApiResult, AppState};
use axum::extract::{Multipart, Path, Query, State};
use axum::Json;
use chrono::Utc;
use pos_common::{
    Content, ControlState, CoreError, NewEvent, Object, ObjectId, ObjectVersion, Origin,
    Persistence, Principal, ProvenanceEntry, VersionId,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ImportLocal {
    pub path: String,
}

/// Import a local file as a user-controlled, pinned Object.
pub async fn import_local(
    State(st): State<AppState>,
    Json(req): Json<ImportLocal>,
) -> ApiResult<Json<Object>> {
    let bytes = std::fs::read(&req.path).map_err(|e| CoreError::Io(e.to_string()))?;
    let media_type = guess_media_type(&req.path);
    let hash = st.store.cas().put(&bytes)?;
    let now = Utc::now();

    let object_id = ObjectId::new();
    let version = ObjectVersion {
        id: VersionId::new(),
        object_id: object_id.clone(),
        blob_hash: Some(hash.clone()),
        created_at: now,
        parent_version: None,
        media_type: media_type.clone(),
        size_bytes: Some(bytes.len() as u64),
    };

    let obj = Object {
        id: object_id.clone(),
        object_type: "document".into(),
        schema_version: 1,
        created_at: now,
        updated_at: now,
        origin: Origin::Local { path: req.path.clone() },
        control: ControlState::UserControlled,
        persistence: Persistence::Pinned,
        current_version: Some(version.id.clone()),
        content: Content {
            media_type,
            blob_ref: Some(hash),
            size_bytes: Some(bytes.len() as u64),
        },
        provenance: vec![ProvenanceEntry {
            at: now,
            action: "imported".into(),
            note: Some("local file import".into()),
            source_object: None,
            source_uri: Some(format!("file://{}", req.path)),
        }],
        tags: vec![],
    };
    // Object first: object_versions.object_id has a FK to objects(id).
    st.store.insert_object(&obj)?;
    st.store.insert_version(&version)?;
    st.store.append_event(
        NewEvent::new("object.import")
            .principal(Principal::user())
            .object(object_id)
            .confirmed(true)
            .payload(serde_json::json!({ "path": req.path, "bytes": bytes.len() })),
    )?;
    Ok(Json(obj))
}

/// Import an uploaded file (drag & drop from the shell) as a user-controlled,
/// pinned Object. Same semantics as `import_local` but the bytes come over the
/// wire instead of from a server path.
pub async fn import_upload(
    State(st): State<AppState>,
    mut mp: Multipart,
) -> ApiResult<Json<Object>> {
    while let Some(field) = mp
        .next_field()
        .await
        .map_err(|e| CoreError::Invalid(e.to_string()))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let filename = field.file_name().map(str::to_string).unwrap_or_else(|| "upload".into());
        let ct = field.content_type().map(str::to_string);
        let bytes = field
            .bytes()
            .await
            .map_err(|e| CoreError::Invalid(e.to_string()))?
            .to_vec();
        let media_type = ct.unwrap_or_else(|| guess_media_type(&filename));

        let hash = st.store.cas().put(&bytes)?;
        let now = Utc::now();
        let object_id = ObjectId::new();
        let version = ObjectVersion {
            id: VersionId::new(),
            object_id: object_id.clone(),
            blob_hash: Some(hash.clone()),
            created_at: now,
            parent_version: None,
            media_type: media_type.clone(),
            size_bytes: Some(bytes.len() as u64),
        };
        let obj = Object {
            id: object_id.clone(),
            object_type: "document".into(),
            schema_version: 1,
            created_at: now,
            updated_at: now,
            origin: Origin::Local { path: filename.clone() },
            control: ControlState::UserControlled,
            persistence: Persistence::Pinned,
            current_version: Some(version.id.clone()),
            content: Content {
                media_type,
                blob_ref: Some(hash),
                size_bytes: Some(bytes.len() as u64),
            },
            provenance: vec![ProvenanceEntry {
                at: now,
                action: "imported".into(),
                note: Some("dropped file".into()),
                source_object: None,
                source_uri: Some(format!("upload://{filename}")),
            }],
            tags: vec![],
        };
        st.store.insert_object(&obj)?;
        st.store.insert_version(&version)?;
        st.store.append_event(
            NewEvent::new("object.import")
                .principal(Principal::user())
                .object(object_id)
                .confirmed(true)
                .payload(serde_json::json!({ "filename": filename, "bytes": bytes.len() })),
        )?;
        return Ok(Json(obj));
    }
    Err(CoreError::Invalid("no 'file' field in upload".into()).into())
}

#[derive(Deserialize)]
pub struct OpenRemote {
    pub uri: String,
}

/// Open a remote URL as a *cached*, externally-controlled Object. Bytes are
/// fetched immediately so the object is usable without a Downloads workflow.
pub async fn open_remote(
    State(st): State<AppState>,
    Json(req): Json<OpenRemote>,
) -> ApiResult<Json<Object>> {
    let resp = reqwest::get(&req.uri)
        .await
        .map_err(|e| CoreError::Io(format!("fetch failed: {e}")))?;
    let media_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(';').next().unwrap_or(s).trim().to_string())
        .unwrap_or_else(|| "application/octet-stream".into());
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| CoreError::Io(format!("read body failed: {e}")))?
        .to_vec();

    let hash = st.store.cas().put(&bytes)?;
    let now = Utc::now();
    let object_id = ObjectId::new();

    let version = ObjectVersion {
        id: VersionId::new(),
        object_id: object_id.clone(),
        blob_hash: Some(hash.clone()),
        created_at: now,
        parent_version: None,
        media_type: media_type.clone(),
        size_bytes: Some(bytes.len() as u64),
    };

    let obj = Object {
        id: object_id.clone(),
        object_type: "document".into(),
        schema_version: 1,
        created_at: now,
        updated_at: now,
        origin: Origin::Web { uri: req.uri.clone() },
        control: ControlState::External,
        // Cached, not pinned: the user has not chosen Keep yet.
        persistence: Persistence::Cached,
        current_version: Some(version.id.clone()),
        content: Content {
            media_type,
            blob_ref: Some(hash),
            size_bytes: Some(bytes.len() as u64),
        },
        provenance: vec![ProvenanceEntry {
            at: now,
            action: "fetched".into(),
            note: Some("opened remote resource".into()),
            source_object: None,
            source_uri: Some(req.uri.clone()),
        }],
        tags: vec![],
    };
    st.store.insert_object(&obj)?;
    st.store.insert_version(&version)?;
    st.store.append_event(
        NewEvent::new("object.open_remote")
            .principal(Principal::user())
            .object(object_id)
            .confirmed(true)
            .payload(serde_json::json!({ "uri": req.uri, "bytes": bytes.len() })),
    )?;
    Ok(Json(obj))
}

/// "Keep": flip a cached object to pinned. Provenance/source is preserved
/// (Appendix B, invariant #9).
pub async fn keep(
    State(st): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Object>> {
    let id = ObjectId(id);
    let mut obj = st.store.get_object(&id)?;
    let previous = obj.persistence;
    obj.persistence = Persistence::Pinned;
    obj.updated_at = Utc::now();
    obj.provenance.push(ProvenanceEntry {
        at: Utc::now(),
        action: "pinned".into(),
        note: Some("user chose Keep".into()),
        source_object: None,
        source_uri: None,
    });
    st.store.update_object(&obj)?;
    st.store.append_event(
        NewEvent::new("object.pin")
            .principal(Principal::user())
            .object(id)
            .confirmed(true)
            .payload(serde_json::json!({
                "previous": previous, "current": Persistence::Pinned
            })),
    )?;
    Ok(Json(obj))
}

#[derive(Deserialize)]
pub struct ListParams {
    #[serde(default = "default_limit")]
    pub limit: u32,
}
fn default_limit() -> u32 {
    100
}

pub async fn list(
    State(st): State<AppState>,
    Query(p): Query<ListParams>,
) -> ApiResult<Json<Vec<Object>>> {
    Ok(Json(st.store.list_objects(p.limit)?))
}

pub async fn get(
    State(st): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Object>> {
    Ok(Json(st.store.get_object(&ObjectId(id))?))
}

/// Raw content of an object's current blob (for preview in the shell).
pub async fn content(
    State(st): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<axum::response::Response> {
    use axum::http::header::CONTENT_TYPE;
    use axum::response::IntoResponse;
    let obj = st.store.get_object(&ObjectId(id))?;
    let Some(hash) = &obj.content.blob_ref else {
        return Err(CoreError::NotFound("object has no cached content".into()).into());
    };
    let bytes = st.store.cas().get(hash)?;
    Ok(([(CONTENT_TYPE, obj.content.media_type)], bytes).into_response())
}

fn guess_media_type(path: &str) -> String {
    let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "txt" | "md" => "text/plain",
        "json" => "application/json",
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "csv" => "text/csv",
        "html" | "htm" => "text/html",
        _ => "application/octet-stream",
    }
    .to_string()
}
