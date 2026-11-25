# GRID File Manager — API Specification

**Document:** `API-Specification.md`  
**Product:** GRID File Manager  
**Version:** 1.0  
**Status:** Proposed API contract baseline  
**Prepared:** 14 November 2026  
**Related documents:** `blueprint.md`, `architecture.md`, `SRS.md`, `database-design.md`

---

## 1. Purpose

Dokumen ini mendefinisikan kontrak komunikasi untuk GRID File Manager. Dokumen membedakan dua jenis interface:

1. **Cloud REST API** — komunikasi HTTPS antara aplikasi native GRID File Manager dan layanan GRID Private Cloud.
2. **Local Shared Core Interface** — komunikasi internal antara UI native dan Rust Shared Core melalui FFI/JNI, bukan melalui HTTP localhost.

Pemisahan ini penting karena operasi file lokal harus tetap berfungsi tanpa akun, backend, atau internet. Cloud API hanya digunakan untuk fitur yang membutuhkan layanan jarak jauh, seperti akun, sinkronisasi, penyimpanan cloud, dan remote sharing.

API ini merupakan baseline untuk pembuatan kontrak OpenAPI 3.x, SDK/client, implementasi backend, dan automated contract tests. Endpoint, schema, serta payload di dokumen ini masih berstatus proposed sampai melalui review dan PoC.

## 2. Scope and principles

### 2.1 In scope

- Authentication and user profile integration.
- Tenant selection and membership authorization.
- Device registration and revocation.
- Cloud folders and file metadata.
- Resumable uploads and authorized downloads.
- File versions and trash/restore.
- Explicit sync roots and synchronization sessions.
- Change feed, cursors, and conflict resolution.
- Share links and remote download grants.
- Quota and usage reporting.
- Security and audit requirements.
- Local native-to-Rust Shared Core interface.

### 2.2 Out of scope for initial API

- Local filesystem operations through a network API.
- Cloud full-text content search unless explicitly introduced in a later phase.
- AI, embeddings, AI semantic search, or AI-assisted actions.
- General-purpose remote command execution.
- Public plugin execution APIs.
- Real-time collaboration protocol.
- Billing/payment provider integration details.
- Third-party cloud provider APIs; those are separate connector contracts.
- Arbitrary access to a device's full filesystem.

### 2.3 API principles

1. **Local-first:** local file operations do not call the Cloud API.
2. **Explicit consent:** cloud upload and sync are limited to user-selected roots or individually selected files.
3. **Server-side authorization:** every cloud request is authenticated and authorized by the service.
4. **Tenant isolation:** all tenant-owned objects and operations are scoped to the active tenant.
5. **Least privilege:** tokens and device permissions have minimum required scope.
6. **Idempotency:** retryable mutations support idempotency keys.
7. **Resumability:** large file transfers support restart after interruption.
8. **Conflict visibility:** concurrent changes are surfaced rather than silently overwritten.
9. **No secrets in URLs:** credentials and capability tokens must not be placed in query strings.
10. **Versioned contracts:** public API changes follow an explicit compatibility policy.
11. **Capability awareness:** endpoints return only operations supported by the current service/provider.
12. **No AI dependency:** the initial contract has no AI endpoint or embedding resource.

## 3. System boundaries

```text
+------------------------- GRID File Manager Client ----------------------+
|                                                                         |
|  Windows UI / Linux UI / Android UI / macOS UI                          |
|                  |                                                      |
|                  v                                                      |
|       Native Platform Adapter                                           |
|          |                         |                                    |
|          | local operations         | remote operations                 |
|          v                         v                                    |
|   Rust Shared Core             Cloud API Client                         |
|          |                         |                                    |
|   SQLite / OS APIs                HTTPS                                 |
|   Local providers                  |                                    |
+------------------------------------|------------------------------------+
                                     |
                                     v
+-------------------------- GRID Private Cloud ---------------------------+
| API Gateway -> Identity -> Tenant Authorization -> Application Services |
|                                                |                         |
|                              Metadata DB / Object Storage / Workers      |
+-------------------------------------------------------------------------+
```

**Important:** the Cloud API is not a proxy for ordinary local file operations. The Rust core and platform adapters are responsible for local file access.

## 4. Environments and base URLs

Proposed environment separation:

| Environment | Base URL | Purpose |
|---|---|---|
| Local development | `http://127.0.0.1:<port>` or test gateway | Developer-only mock/test environment |
| Development cloud | `https://api-dev.grid.example/v1` | Internal integration |
| Staging cloud | `https://api-staging.grid.example/v1` | QA and pre-production |
| Production cloud | `https://api.grid.example/v1` | Customer traffic |

The `grid.example` hostnames are placeholders and must be replaced after domain and infrastructure decisions.

Production API must use HTTPS. Plain HTTP may only be used for local development with synthetic data. Production must not accept insecure downgrade.

All paths below are relative to the `/v1` base path unless explicitly stated otherwise.

## 5. Protocol and serialization

### 5.1 HTTP

- HTTPS for all production API traffic.
- JSON request and response bodies for control-plane resources.
- `application/json; charset=utf-8` for JSON.
- `application/problem+json` for errors following the Problem Details model.
- Direct object-storage transfer for large binary content whenever supported.
- No large file binary payload should pass through the main metadata API unless the deployment deliberately chooses a small-file fallback and documents the limit.

### 5.2 JSON conventions

- Property names use `snake_case`.
- Resource identifiers are opaque strings (UUID format is recommended for server-generated IDs).
- Timestamps use RFC 3339 / ISO 8601 UTC, for example `2026-11-14T12:30:00Z`.
- Byte sizes use integer byte counts, not formatted strings.
- Boolean fields use `true` or `false`.
- Unknown response fields must be ignored by clients for forward compatibility.
- Clients must not send undocumented fields and expect the server to honor them.
- Nullable and optional fields must be documented separately in the eventual OpenAPI schema.

### 5.3 Identifiers

- `tenant_id`, `node_id`, `device_id`, `upload_id`, `version_id`, and `share_id` are identifiers, not authorization credentials.
- IDs should be generated server-side using a cryptographically secure or standards-based identifier strategy.
- A client must never gain access merely by knowing or changing an identifier.
- Object-storage keys are internal implementation identifiers and are not returned as authorization substitutes.

## 6. Authentication and authorization

### 6.1 Native client authentication

Native applications are public clients and must not contain a confidential client secret.

Proposed authentication flow:
- OAuth 2.0 Authorization Code with PKCE through the system browser or approved platform authentication session.
- Short-lived access token for API calls.
- Refresh token stored only in OS-protected credential storage and rotated/revoked according to identity policy.
- Device registration linked to an authenticated user and tenant membership.
- Logout removes local session material and revokes refresh/device session where supported.

The exact identity provider, scopes, MFA policy, and account recovery flow remain open decisions.

### 6.2 Token handling

- Access tokens are sent using `Authorization: Bearer <token>`.
- Tokens must not appear in URLs, filenames, logs, crash reports, or telemetry.
- Tokens must not be stored in ordinary SQLite preferences.
- Refresh tokens must be protected by Windows Credential Manager/DPAPI, Linux secret service or an equivalent protected store, Android Keystore-backed storage, or macOS Keychain as appropriate.
- The API client must handle `401` by performing an approved refresh flow once and retrying only when the request is safely repeatable.
- A revoked device/session must be denied even if the client still has cached local data.

### 6.3 Tenant context

Tenant-scoped endpoints use the tenant identifier in the path:

`/tenants/{tenant_id}/...`

This identifier is a requested context only. The server must:
1. authenticate the caller;
2. resolve membership and role for the requested tenant;
3. verify tenant/device/session status;
4. authorize the requested action on the resource;
5. set tenant context for repository/database operations;
6. deny access if any check fails.

Do not rely on a caller-supplied `X-Tenant-ID` header. If the API includes such a header for routing diagnostics, it must not override server-resolved authorization context.

### 6.4 Suggested roles

Role names are policy examples; actual permission matrix must be approved before organization collaboration launches.

| Role | Typical capability |
|---|---|
| `owner` | Manage tenant, members, policies, and resources |
| `admin` | Manage members and resources within delegated authority |
| `member` | Use permitted storage and sharing features |
| `viewer` | Read-only access where granted |
| `support` | No default customer-content access; time-bound break-glass access only with audit |

A role label alone does not grant access. Services must apply a permission policy to the specific action and resource.

### 6.5 Example authorization matrix

| Action | Unauthenticated | Tenant member | Tenant admin/owner | Public share capability |
|---|---:|---:|---:|---:|
| View own profile | No | Yes | Yes | No |
| List tenant files | No | By policy | By policy | No |
| Upload to tenant | No | By policy | By policy | No |
| Change tenant membership | No | No | Yes | No |
| Revoke device | No | Own device or policy | By policy | No |
| Download shared item | No | Not necessarily | Not necessarily | Scoped only |
| Redeem a public share | No | Not required | Not required | Valid token required |
| Access another tenant's node | No | No | No, unless explicit separate membership | No |

## 7. Common request headers

| Header | Required | Description |
|---|---|---|
| `Authorization` | Yes for protected endpoints | Bearer access token |
| `Accept` | Recommended | `application/json` |
| `Content-Type` | For JSON body | `application/json` |
| `Idempotency-Key` | Required for supported retryable mutations | Client-generated unique key for one logical operation |
| `If-Match` | Required for selected updates | ETag or resource revision to prevent lost updates |
| `If-None-Match` | Optional | Conditional read/cache validation |
| `X-Request-ID` | Optional | Client-generated correlation ID; server validates length/format |
| `X-Grid-Client-Version` | Recommended | Application version |
| `X-Grid-Platform` | Recommended | `windows`, `linux`, `android`, or `macos` |
| `X-Grid-Device-ID` | Required for device-bound endpoints | Registered device identifier |

The service must generate its own request/correlation identifier if the client does not supply one. Client request IDs are diagnostic metadata, not authorization evidence.

### 7.1 Idempotency rules

For a mutation that supports `Idempotency-Key`:
- same key + same authenticated principal + same tenant + same request intent returns the original logical result;
- same key reused with a materially different request returns `409 Conflict`;
- idempotency records are retained for a documented period;
- key scope includes tenant and operation class;
- idempotency does not replace authorization or resource validation.

### 7.2 Conditional updates

Resources that can be concurrently modified should expose an `ETag` or revision.

Clients use `If-Match` for updates/deletes that must not overwrite a newer revision. The service returns `412 Precondition Failed` if the resource has changed since the client read it.

## 8. Response conventions

### 8.1 Single resource

```json
{
  "data": {
    "id": "node_opaque_id",
    "name": "Project",
    "node_type": "folder"
  },
  "request_id": "req_01J..."
}
```

### 8.2 Paginated collection

```json
{
  "data": [
    {
      "id": "node_opaque_id",
      "name": "report.pdf",
      "node_type": "file"
    }
  ],
  "page": {
    "next_cursor": "opaque_cursor_value",
    "has_more": true
  },
  "request_id": "req_01J..."
}
```

Pagination requirements:
- cursor values are opaque and must not be interpreted by clients;
- cursor is scoped to the authorized tenant, query, and sort order;
- clients must not manufacture or modify cursor contents;
- default page size: 50;
- maximum page size: 100 initially, subject to load testing;
- stable sort order must be used for a cursor sequence.

### 8.3 Error format

Use `application/problem+json`.

```json
{
  "type": "https://docs.grid.example/problems/resource-conflict",
  "title": "Resource conflict",
  "status": 409,
  "detail": "The file has changed since the last synchronization.",
  "code": "SYNC_CONFLICT",
  "request_id": "req_01J...",
  "retryable": false,
  "violations": [
    {
      "field": "base_version_id",
      "reason": "stale_revision"
    }
  ]
}
```

Do not return stack traces, SQL errors, storage bucket paths, internal key references, access tokens, or protected resource details.

## 9. HTTP status code policy

| Status | Meaning | Client behavior |
|---|---|---|
| `200 OK` | Successful read or update with response | Process response |
| `201 Created` | Resource created | Store returned resource ID |
| `202 Accepted` | Asynchronous operation accepted | Poll operation status or use notification |
| `204 No Content` | Successful operation without response body | Treat as completed |
| `400 Bad Request` | Malformed request | Correct request; do not retry unchanged |
| `401 Unauthorized` | Missing, invalid, or expired authentication | Refresh/re-authenticate under policy |
| `403 Forbidden` | Authenticated but action not permitted | Do not retry without permission change |
| `404 Not Found` | Resource absent or deliberately concealed | Handle as unavailable |
| `409 Conflict` | State or idempotency conflict | Refresh state or resolve conflict |
| `412 Precondition Failed` | ETag/revision mismatch | Re-fetch and reconcile |
| `413 Content Too Large` | Request exceeds configured limit | Use direct upload or split request |
| `415 Unsupported Media Type` | Content type not supported | Correct media type/format |
| `422 Unprocessable Content` | Valid JSON but invalid business rules | Show field-level error |
| `423 Locked` | Temporary resource lock, if implemented | Retry according to `Retry-After` |
| `429 Too Many Requests` | Rate/quota protection | Respect `Retry-After` |
| `500 Internal Server Error` | Unexpected service failure | Retry only if operation is safe/idempotent |
| `502/503/504` | Gateway/service unavailable/timeout | Exponential backoff with jitter |

A `404` may be used rather than `403` for resources whose existence must not be disclosed. The response policy must be consistent.

## 10. API resource model

### 10.1 Core resources

| Resource | Description |
|---|---|
| User | Authenticated GRID account profile |
| Tenant | Personal or organization storage/security boundary |
| Membership | User's tenant role and membership state |
| Device | Registered GRID installation |
| Node | Cloud file or folder metadata |
| Object Version | Immutable content version stored in object storage |
| Upload Session | Resumable transfer operation |
| Sync Root | User-selected sync scope |
| Sync Session | Short-lived synchronization work context |
| Change Event | Tenant-scoped change feed item |
| Conflict | Concurrent local/cloud state requiring resolution |
| Share Link | Limited-time capability to access a specified resource |
| Quota | Tenant storage and transfer limits |
| Usage Event | Metered storage/transfer activity |
| Audit Event | Security-relevant action record |

### 10.2 Cloud node example

```json
{
  "id": "node_opaque_id",
  "parent_id": "folder_opaque_id",
  "node_type": "file",
  "name": "quarterly-report.pdf",
  "mime_type": "application/pdf",
  "size_bytes": 482901,
  "current_version_id": "version_opaque_id",
  "revision": "rev_000014",
  "created_at": "2026-11-14T08:10:00Z",
  "updated_at": "2026-11-14T09:30:00Z",
  "deleted_at": null,
  "capabilities": {
    "download": true,
    "rename": true,
    "move": true,
    "delete": true,
    "version_history": true,
    "share": true
  }
}
```

`capabilities` is computed by the server for the current principal and resource. It is a UI hint and does not replace authorization checks on subsequent requests.

## 11. Endpoint catalogue

All tenant-scoped endpoints below are under `/tenants/{tenant_id}`. Authentication and tenant authorization apply unless stated otherwise.

### 11.1 User and account

| Method | Endpoint | Purpose |
|---|---|---|
| `GET` | `/me` | Get current user profile and account state |
| `GET` | `/me/tenants` | List tenants available to the authenticated user |
| `GET` | `/me/sessions` | List active sessions/devices where policy permits |
| `DELETE` | `/me/sessions/{session_id}` | Revoke a user session |

`GET /me` returns a minimal profile and authentication subject reference. It must not return credential secrets or internal identity-provider tokens.

### 11.2 Tenants and memberships

| Method | Endpoint | Purpose |
|---|---|---|
| `POST` | `/tenants` | Create a personal/organization tenant, if enabled |
| `GET` | `/tenants/{tenant_id}` | Get tenant profile |
| `PATCH` | `/tenants/{tenant_id}` | Update tenant profile |
| `GET` | `/tenants/{tenant_id}/members` | List tenant memberships |
| `POST` | `/tenants/{tenant_id}/members/invitations` | Invite a member |
| `PATCH` | `/tenants/{tenant_id}/members/{user_id}` | Update membership role/state |
| `DELETE` | `/tenants/{tenant_id}/members/{user_id}` | Revoke/remove a membership |

Membership administration is not required for the first personal-cloud release unless multi-user tenants are included. Endpoint publication is gated by product approval and permission model completion.

### 11.3 Devices

| Method | Endpoint | Purpose |
|---|---|---|
| `GET` | `/tenants/{tenant_id}/devices` | List authorized tenant devices |
| `POST` | `/tenants/{tenant_id}/devices` | Register current device |
| `GET` | `/tenants/{tenant_id}/devices/{device_id}` | Get device state |
| `PATCH` | `/tenants/{tenant_id}/devices/{device_id}` | Rename/update device metadata |
| `DELETE` | `/tenants/{tenant_id}/devices/{device_id}` | Revoke device |

Device registration request:

```json
{
  "platform": "windows",
  "device_name": "Workstation",
  "app_version": "1.0.0",
  "device_public_key": null
}
```

`device_public_key` is reserved for a future device-key design. It must not be treated as implemented until key generation, proof-of-possession, rotation, and revocation are specified.

### 11.4 Quota and usage

| Method | Endpoint | Purpose |
|---|---|---|
| `GET` | `/tenants/{tenant_id}/quota` | Get current quota and usage summary |
| `GET` | `/tenants/{tenant_id}/usage?from=&to=&cursor=` | Get usage history, subject to permissions |

Example quota response:

```json
{
  "data": {
    "storage_limit_bytes": 107374182400,
    "storage_used_bytes": 42949672960,
    "transfer_limit_bytes": 536870912000,
    "transfer_used_bytes": 10737418240,
    "max_devices": 5,
    "remaining_storage_bytes": 64424509440,
    "as_of": "2026-11-14T10:00:00Z"
  }
}
```

Quota is authoritative on the server. Client-side estimates are informational only.

### 11.5 Files and folders

| Method | Endpoint | Purpose |
|---|---|---|
| `GET` | `/tenants/{tenant_id}/nodes` | List children under a parent/folder |
| `POST` | `/tenants/{tenant_id}/folders` | Create folder |
| `GET` | `/tenants/{tenant_id}/nodes/{node_id}` | Get file/folder metadata |
| `PATCH` | `/tenants/{tenant_id}/nodes/{node_id}` | Rename or update allowed metadata |
| `POST` | `/tenants/{tenant_id}/nodes/{node_id}/move` | Move node to another folder |
| `DELETE` | `/tenants/{tenant_id}/nodes/{node_id}` | Move node to cloud trash/tombstone |
| `GET` | `/tenants/{tenant_id}/trash` | List recoverable deleted nodes |
| `POST` | `/tenants/{tenant_id}/trash/{node_id}/restore` | Restore a trashed node |
| `DELETE` | `/tenants/{tenant_id}/trash/{node_id}` | Permanently purge if policy and permission allow |
| `GET` | `/tenants/{tenant_id}/search` | Search cloud metadata in authorized scope |

Listing query parameters:
- `parent_id` — folder identifier; omit for tenant root.
- `page_size` — 1–100, default 50.
- `cursor` — opaque next-page cursor.
- `sort` — supported documented sort key.
- `direction` — `asc` or `desc`.
- `node_type` — optional `file` or `folder`.

Search query is limited initially to filename and supported metadata filters. Full-text content search is not part of the initial contract.

Folder creation request:

```json
{
  "parent_id": "parent_folder_id",
  "name": "Finance"
}
```

Rename request:

```json
{
  "name": "Finance-2026"
}
```

Move request:

```json
{
  "destination_parent_id": "destination_folder_id",
  "conflict_policy": "fail"
}
```

Supported conflict policies should initially be conservative: `fail` and, only where validated, `keep_both`. Server-side silent replacement should not be the default.

### 11.6 Upload sessions

File bytes should be transferred directly to object storage using short-lived, scoped upload authorization where supported.

| Method | Endpoint | Purpose |
|---|---|---|
| `POST` | `/tenants/{tenant_id}/uploads` | Create upload session and reserve metadata/quota |
| `GET` | `/tenants/{tenant_id}/uploads/{upload_id}` | Get upload status |
| `POST` | `/tenants/{tenant_id}/uploads/{upload_id}/parts/{part_number}/authorization` | Obtain short-lived authorization for a part |
| `POST` | `/tenants/{tenant_id}/uploads/{upload_id}/complete` | Complete and verify upload |
| `POST` | `/tenants/{tenant_id}/uploads/{upload_id}/abort` | Abort upload session |

Create upload request:

```json
{
  "parent_id": "folder_opaque_id",
  "name": "archive.zip",
  "size_bytes": 104857600,
  "mime_type": "application/zip",
  "content_hash": {
    "algorithm": "SHA-256",
    "value": "hex_digest_if_already_computed"
  },
  "source": "user_upload"
}
```

Create upload response:

```json
{
  "data": {
    "upload_id": "upload_opaque_id",
    "node_id": "node_opaque_id",
    "upload_mode": "multipart",
    "part_size_bytes": 8388608,
    "part_count": 13,
    "expires_at": "2026-11-14T12:00:00Z",
    "status": "created"
  }
}
```

Part authorization response:

```json
{
  "data": {
    "part_number": 1,
    "method": "PUT",
    "url": "https://object-storage.example/signed-upload-url",
    "headers": {
      "Content-Type": "application/octet-stream"
    },
    "expires_at": "2026-11-14T10:20:00Z"
  }
}
```

The signed URL above is illustrative only. Real signed URLs are secrets and must not be written into logs, analytics, crash reports, or support tickets.

Complete upload request:

```json
{
  "parts": [
    {
      "part_number": 1,
      "etag": "provider_part_etag",
      "checksum": "optional_part_checksum"
    }
  ],
  "content_hash": {
    "algorithm": "SHA-256",
    "value": "verified_content_digest"
  }
}
```

Complete response:

```json
{
  "data": {
    "upload_id": "upload_opaque_id",
    "node_id": "node_opaque_id",
    "version_id": "version_opaque_id",
    "status": "completed",
    "size_bytes": 104857600
  }
}
```

Upload rules:
- upload sessions are tenant-scoped and bound to an authenticated principal/device;
- server validates parent-folder permission and quota before issuing transfer authorization;
- signed upload authorization is short-lived and limited to the allocated object/part;
- completion verifies all required parts and content integrity;
- incomplete sessions expire and are cleaned up according to policy;
- client retries use idempotency keys;
- quota reservation is transaction-safe under concurrent uploads;
- object storage callbacks/events are not trusted until server validation completes.

### 11.7 Download authorization

| Method | Endpoint | Purpose |
|---|---|---|
| `POST` | `/tenants/{tenant_id}/nodes/{node_id}/download-grants` | Authorize download and return short-lived transfer URL |

Request:

```json
{
  "version_id": "version_opaque_id"
}
```

Response:

```json
{
  "data": {
    "download_id": "download_opaque_id",
    "method": "GET",
    "url": "https://object-storage.example/signed-download-url",
    "headers": {},
    "expires_at": "2026-11-14T10:20:00Z",
    "size_bytes": 104857600,
    "content_hash": {
      "algorithm": "SHA-256",
      "value": "hex_digest"
    }
  }
}
```

Download rules:
- API authorizes the user/device and tenant before issuing a grant.
- The grant is scoped to one object version, method, and short expiry.
- Client verifies the downloaded content hash before marking it complete where feasible.
- Expired grants require reauthorization.
- The service must avoid returning a storage URL for an unauthorized, deleted, or expired object.
- Download URL must never be persisted as long-lived local metadata.

### 11.8 Versions

| Method | Endpoint | Purpose |
|---|---|---|
| `GET` | `/tenants/{tenant_id}/nodes/{node_id}/versions` | List versions |
| `GET` | `/tenants/{tenant_id}/nodes/{node_id}/versions/{version_id}` | Get version metadata |
| `POST` | `/tenants/{tenant_id}/nodes/{node_id}/versions/{version_id}/restore` | Restore version as current |
| `POST` | `/tenants/{tenant_id}/nodes/{node_id}/versions/{version_id}/download-grants` | Download a specific version |

Versions should be immutable. Restore creates or promotes a new current state according to the versioning model; it should not mutate the historical bytes of an existing version.

### 11.9 Synchronization

| Method | Endpoint | Purpose |
|---|---|---|
| `GET` | `/tenants/{tenant_id}/sync-roots` | List configured sync roots |
| `POST` | `/tenants/{tenant_id}/sync-roots` | Create explicitly selected sync root |
| `PATCH` | `/tenants/{tenant_id}/sync-roots/{root_id}` | Pause/resume or update sync policy |
| `DELETE` | `/tenants/{tenant_id}/sync-roots/{root_id}` | Remove sync configuration |
| `POST` | `/tenants/{tenant_id}/sync-sessions` | Start a sync session |
| `GET` | `/tenants/{tenant_id}/sync-sessions/{session_id}/changes` | Fetch changes since cursor |
| `PUT` | `/tenants/{tenant_id}/sync-sessions/{session_id}/cursor` | Commit last applied server cursor |
| `POST` | `/tenants/{tenant_id}/sync-sessions/{session_id}/manifest` | Submit a bounded local manifest |
| `POST` | `/tenants/{tenant_id}/sync-sessions/{session_id}/operations` | Submit batch sync operations |
| `GET` | `/tenants/{tenant_id}/sync-conflicts` | List unresolved conflicts |
| `POST` | `/tenants/{tenant_id}/sync-conflicts/{conflict_id}/resolve` | Resolve a conflict |

#### 11.9.1 Sync root creation

```json
{
  "device_id": "device_opaque_id",
  "root_node_id": "cloud_folder_id",
  "display_name": "Work Documents",
  "policy": {
    "direction": "two_way",
    "include_patterns": [],
    "exclude_patterns": ["*.tmp", ".cache/**"],
    "versioning_enabled": true
  }
}
```

The client must obtain explicit user confirmation before creating a sync root. The server must verify membership and permission to the target cloud folder.

#### 11.9.2 Start sync session

Request:

```json
{
  "device_id": "device_opaque_id",
  "sync_root_id": "sync_root_id",
  "client_cursor": "opaque_client_cursor_or_null",
  "client_protocol_version": 1
}
```

Response:

```json
{
  "data": {
    "session_id": "sync_session_id",
    "server_cursor": "opaque_server_cursor",
    "lease_expires_at": "2026-11-14T10:45:00Z",
    "protocol_version": 1,
    "max_manifest_items": 500
  }
}
```

#### 11.9.3 Change feed

`GET .../changes?cursor={opaque_cursor}&page_size=100`

Example response:

```json
{
  "data": [
    {
      "change_id": "change_opaque_id",
      "sequence": 4812,
      "change_type": "node_updated",
      "node_id": "node_opaque_id",
      "node_revision": "rev_15",
      "occurred_at": "2026-11-14T09:30:00Z"
    }
  ],
  "page": {
    "next_cursor": "next_opaque_cursor",
    "has_more": false
  }
}
```

The client stores the cursor locally only after applying the page successfully. Cursor commitment uses `PUT .../cursor`:

```json
{
  "applied_cursor": "next_opaque_cursor"
}
```

The server validates that the cursor belongs to the active tenant and sync session. Cursors are not portable across tenants or query scopes.

#### 11.9.4 Manifest submission

Manifest entries are limited to the active sync root and use paths relative to that root, not absolute device paths.

```json
{
  "manifest_version": 1,
  "items": [
    {
      "local_item_id": "client_local_reference",
      "relative_path": "Reports/annual.pdf",
      "node_type": "file",
      "size_bytes": 320400,
      "modified_at": "2026-11-14T08:00:00Z",
      "content_hash": {
        "algorithm": "SHA-256",
        "value": "digest_hex"
      }
    }
  ]
}
```

The manifest response may classify each item as:
- `unchanged`;
- `upload_required`;
- `download_required`;
- `metadata_update_required`;
- `conflict`;
- `excluded`;
- `permission_denied`;
- `unsupported`.

Do not return or accept an unrestricted absolute local path as a cloud storage path. Manifest size and item count must be bounded.

#### 11.9.5 Batch sync operations

```json
{
  "operations": [
    {
      "operation_id": "client_generated_operation_id",
      "operation_type": "move",
      "node_id": "node_opaque_id",
      "base_revision": "rev_14",
      "destination_parent_id": "folder_opaque_id"
    },
    {
      "operation_id": "client_generated_operation_id_2",
      "operation_type": "delete",
      "node_id": "another_node_id",
      "base_revision": "rev_8"
    }
  ]
}
```

Response contains an independent result for each operation:

```json
{
  "data": [
    {
      "operation_id": "client_generated_operation_id",
      "status": "applied",
      "new_revision": "rev_15"
    },
    {
      "operation_id": "client_generated_operation_id_2",
      "status": "conflict",
      "conflict_id": "conflict_opaque_id"
    }
  ]
}
```

A batch endpoint must not imply atomic all-or-nothing behavior unless it is explicitly designed and tested as such. Per-item results are mandatory.

#### 11.9.6 Conflict resolution

```json
{
  "resolution": "keep_both",
  "expected_conflict_revision": "conflict_rev_3",
  "client_operation_id": "client_op_opaque_id"
}
```

Initial proposed resolutions:
- `keep_local_as_new_version`;
- `keep_cloud`;
- `keep_both`;
- `manual_upload`;
- `manual_download`.

The final allowed resolutions depend on file type, provider capability, current versions, and product policy. The service must preserve recoverable versions until retention policy permits cleanup.

### 11.10 Sharing and GRID Instant Share

| Method | Endpoint | Purpose |
|---|---|---|
| `POST` | `/tenants/{tenant_id}/nodes/{node_id}/shares` | Create share link |
| `GET` | `/tenants/{tenant_id}/shares` | List shares created in tenant, subject to role |
| `GET` | `/tenants/{tenant_id}/shares/{share_id}` | Get share metadata |
| `DELETE` | `/tenants/{tenant_id}/shares/{share_id}` | Revoke share |
| `POST` | `/public-shares/redeem` | Redeem public capability token and create a scoped redemption |
| `POST` | `/public-share-redemptions/{redemption_id}/download-grants` | Create short-lived download grant using the scoped redemption |

Create share request:

```json
{
  "expires_at": "2026-11-15T09:00:00Z",
  "password": null,
  "max_downloads": 5,
  "allow_preview": true,
  "recipient_restriction": null
}
```

Create share response:

```json
{
  "data": {
    "share_id": "share_opaque_id",
    "share_url": "https://share.grid.example/s/one_time_secret_token",
    "expires_at": "2026-11-15T09:00:00Z",
    "max_downloads": 5,
    "status": "active"
  }
}
```

The raw capability token is returned only at creation and must not be stored in the database in recoverable plaintext. A share link grants access only to the specified resource/action and policy. It does not grant tenant membership.

For redemption, clients should submit the token in a POST body instead of a query string to reduce leakage into URL logs and referrer data:

```json
{
  "token": "one_time_secret_token",
  "password": null
}
```

The server returns a short-lived `redemption_id` (opaque handle) bound to the specific share, permitted action, expiry, and applicable download policy; it does not return tenant access. The client then requests a download grant using that redemption handle. The redemption handle must be unguessable, revocable/expirable, and unusable for any other resource. Rate limits, expiry, download limit, password policy, and revocation must be checked server-side.

Example redemption response:

```json
{
  "data": {
    "redemption_id": "redemption_opaque_handle",
    "share_id": "share_opaque_id",
    "expires_at": "2026-11-14T10:30:00Z",
    "allowed_actions": ["download"]
  }
}
```

The download-grant endpoint must validate the redemption handle and the active share policy again. It must not accept a bare `share_id` as proof of access.

### 11.11 Audit and security events

| Method | Endpoint | Purpose |
|---|---|---|
| `GET` | `/tenants/{tenant_id}/audit-events` | List audit events for authorized administrators/owners |

Normal users must not be able to inspect privileged support records or internal security diagnostics unless policy explicitly allows it. Audit APIs must paginate, redact sensitive fields, and enforce retention/role policy.

## 12. Upload and download sequence diagrams

### 12.1 Upload

```mermaid
sequenceDiagram
    participant UI as Native UI
    participant Core as Rust Core
    participant API as GRID API
    participant Store as Object Storage

    UI->>Core: User selects file and confirms upload
    Core->>Core: Read/hash file through granted provider
    Core->>API: POST upload session
    API->>API: Authenticate, authorize tenant, reserve quota
    API-->>Core: upload_id + node_id + part size
    loop Each part
        Core->>API: Request part authorization
        API-->>Core: Short-lived signed URL
        Core->>Store: PUT part directly
        Store-->>Core: ETag/checksum
    end
    Core->>API: Complete upload with part receipts
    API->>Store: Verify object/parts
    API->>API: Commit metadata/version and usage
    API-->>Core: Completed + node/version IDs
    Core-->>UI: Show upload completed
```

### 12.2 Download

```mermaid
sequenceDiagram
    participant UI as Native UI
    participant Core as Rust Core
    participant API as GRID API
    participant Store as Object Storage

    UI->>Core: User selects download
    Core->>API: Request download grant
    API->>API: Authenticate and authorize tenant/node/version
    API-->>Core: Short-lived signed URL + checksum
    Core->>Store: GET object
    Store-->>Core: File bytes
    Core->>Core: Verify size/hash and write to selected destination
    Core-->>UI: Completed or integrity error
```

The native platform adapter must use provider-safe write semantics and must not replace an existing local file without the user's selected conflict policy.

## 13. Local Shared Core interface

### 13.1 Purpose

The native UI should call the Rust Shared Core through a narrow, versioned interface. It should not invoke arbitrary Rust internals or expose a local HTTP server only for UI-to-core communication.

### 13.2 Integration model

| Platform | Proposed binding |
|---|---|
| Windows C# / WinUI 3 | Native library through P/Invoke or generated binding |
| Linux Rust / GTK4 | Direct Rust crate/module integration |
| Android Kotlin / Compose | JNI with a narrow wrapper |
| macOS Swift / SwiftUI | C ABI bridge or reviewed Swift-compatible binding |

### 13.3 Interface requirements

- Stable C ABI for cross-language consumers.
- Opaque handles for core instances, tasks, and subscriptions.
- Explicit buffer ownership and release functions.
- UTF-8 strings with explicit length; do not assume null-terminated user filenames are safe.
- Structured error codes and diagnostic messages.
- Version negotiation at initialization.
- Cancellation for long-running work.
- Event subscription for progress and state changes.
- No raw pointer retained beyond the documented lifetime.
- No blocking work on the UI thread.
- Thread-safety rules must be documented per function.
- Filesystem permissions and provider access are supplied through platform adapters; the core cannot assume unrestricted paths.

### 13.4 Proposed function groups

The following names are illustrative and must be finalized in the FFI header.

| Function group | Example function | Purpose |
|---|---|---|
| Runtime | `grid_core_get_abi_version()` | ABI compatibility check |
| Runtime | `grid_core_create(config, out_handle)` | Create core instance |
| Runtime | `grid_core_destroy(handle)` | Destroy core instance |
| Request | `grid_core_execute(handle, request_json, out_response)` | Execute a typed operation |
| Buffer | `grid_core_buffer_free(buffer)` | Release returned buffer |
| Async task | `grid_core_task_cancel(handle, task_id)` | Cancel long-running task |
| Events | `grid_core_subscribe(handle, callback, context)` | Subscribe to progress/events |
| Events | `grid_core_unsubscribe(handle, subscription_id)` | Remove subscription |
| Health | `grid_core_get_status(handle, out_status)` | Runtime/database status |

The generic JSON request function may be useful for an initial PoC, but performance-critical APIs may later require typed functions. Do not serialize large file contents through JSON or copy file bytes unnecessarily across FFI.

### 13.5 Example internal request

```json
{
  "request_id": "local_req_001",
  "operation": "file.hash",
  "parameters": {
    "provider_id": "local_provider_id",
    "file_reference": "provider_specific_reference",
    "algorithm": "SHA-256"
  }
}
```

Example response:

```json
{
  "request_id": "local_req_001",
  "status": "succeeded",
  "result": {
    "algorithm": "SHA-256",
    "digest": "hex_digest",
    "size_bytes": 8192
  },
  "error": null
}
```

This JSON is an internal logical message format, not a requirement to transport file data as JSON.

## 14. Error code catalogue

Error codes should be stable across API versions. HTTP status and internal error code are separate concepts.

| Code | Suggested HTTP | Meaning | Retryable |
|---|---:|---|---|
| `AUTH_REQUIRED` | 401 | Missing/invalid authentication | After login/refresh |
| `AUTH_TOKEN_EXPIRED` | 401 | Access token expired | After refresh |
| `AUTH_DEVICE_REVOKED` | 403 | Device or session revoked | No |
| `TENANT_ACCESS_DENIED` | 403/404 | Caller lacks tenant access | No |
| `RESOURCE_NOT_FOUND` | 404 | Resource unavailable | Usually no |
| `RESOURCE_CONFLICT` | 409 | State conflict | After refresh/reconcile |
| `REVISION_MISMATCH` | 412 | ETag/base revision mismatch | After re-fetch |
| `VALIDATION_FAILED` | 422 | Business validation failed | After correction |
| `QUOTA_EXCEEDED` | 422/429 | Tenant quota exceeded | After quota changes |
| `UPLOAD_SESSION_EXPIRED` | 410/404 | Upload session expired | Create new session |
| `UPLOAD_PART_INVALID` | 422 | Part number/checksum/ETag invalid | Correct request |
| `CONTENT_HASH_MISMATCH` | 422 | Uploaded bytes do not match expected hash | Re-upload |
| `UNSUPPORTED_MEDIA_TYPE` | 415 | Type not accepted | No |
| `SYNC_CURSOR_INVALID` | 400 | Cursor invalid or incompatible | Start new session |
| `SYNC_CONFLICT` | 409 | Local/cloud concurrent changes | Resolve |
| `SHARE_EXPIRED` | 410 | Share expired | No |
| `SHARE_REVOKED` | 410/404 | Share revoked | No |
| `RATE_LIMITED` | 429 | Rate limit exceeded | Respect Retry-After |
| `SERVICE_UNAVAILABLE` | 503 | Temporarily unavailable | Backoff |
| `INTERNAL_ERROR` | 500 | Unexpected server error | Only if operation safe/idempotent |

Do not expose cross-tenant existence through different error messages unless the resource is intentionally public.

## 15. Rate limits and resource protection

Rate limits must be applied at appropriate combinations of:
- IP/network source;
- authenticated user;
- device;
- tenant;
- endpoint/action;
- public share token;
- upload session.

Additional controls:
- request body size limits;
- maximum page size;
- maximum manifest item count and payload size;
- maximum concurrent uploads per device/tenant;
- maximum upload size per plan;
- maximum share redemption attempts;
- upload session expiry;
- bounded worker queues;
- archive/preview resource limits;
- API request timeout and object transfer timeout.

Responses subject to throttling should include `Retry-After` when possible. Clients use exponential backoff with jitter and must not create a retry storm.

## 16. API versioning and compatibility

- Public base path begins with `/v1`.
- Non-breaking additions may be made within a major API version.
- Removing fields, changing field meaning, changing required request fields, or changing semantics is breaking.
- New response fields must be safely ignorable by older clients.
- Deprecated fields/endpoints require a published deprecation window.
- Cloud service must define a minimum supported client version and policy for obsolete clients.
- API and sync protocol versions are distinct. Sync session returns `protocol_version`.
- Breaking changes require a new major API version or an explicitly versioned migration contract.

## 17. Observability and privacy

Every API response should include or be associated with a server request ID.

Log only what is needed:
- request ID;
- endpoint/route template, not raw secret-bearing URL;
- method and status;
- latency and response size;
- tenant and user internal IDs only where required and protected;
- stable error code;
- worker/job ID where relevant.

Never log:
- access or refresh tokens;
- raw share tokens;
- signed upload/download URLs;
- passwords;
- encryption keys or KMS plaintext;
- file contents;
- unnecessary full filenames or local absolute paths.

Metrics should include request latency, error rate, upload/download throughput, quota rejection, sync conflicts, queue depth, and cross-tenant authorization denials. Security denials should be auditable without revealing protected resource details to the caller.

## 18. API security requirements

1. Authenticate all protected API requests.
2. Authorize every resource operation server-side.
3. Resolve tenant membership server-side; never trust a client-provided tenant identifier.
4. Enforce tenant scoping in database queries, RLS, cache keys, object storage, and worker jobs.
5. Use short-lived scoped signed URLs for object transfer.
6. Bind upload sessions to tenant, user/device, allocated object, and expiry.
7. Validate content size, checksums, media hints, and upload completion.
8. Use idempotency for retryable mutations and usage metering.
9. Protect against IDOR/BOLA across every resource type.
10. Apply rate limits and abuse detection.
11. Protect refresh tokens with platform secure storage.
12. Use audit trails for membership changes, share actions, deletion, restore, and privileged access.
13. Do not expose internal bucket names, database errors, storage keys, or secrets.
14. Test connection-pool tenant-context isolation if PostgreSQL RLS is used.
15. Test worker queue tenant context; never let an untrusted job payload select its own authorization scope.

## 19. OpenAPI project structure

The eventual OpenAPI contract should be maintained as machine-readable YAML/JSON and validated in CI.

Suggested structure:

```text
contracts/
└── openapi/
    ├── openapi.yaml
    ├── components/
    │   ├── schemas/
    │   │   ├── user.yaml
    │   │   ├── tenant.yaml
    │   │   ├── device.yaml
    │   │   ├── node.yaml
    │   │   ├── upload.yaml
    │   │   ├── sync.yaml
    │   │   ├── share.yaml
    │   │   └── problem.yaml
    │   ├── parameters/
    │   ├── responses/
    │   └── security-schemes/
    ├── paths/
    │   ├── me.yaml
    │   ├── tenants.yaml
    │   ├── devices.yaml
    │   ├── nodes.yaml
    │   ├── uploads.yaml
    │   ├── downloads.yaml
    │   ├── sync.yaml
    │   ├── shares.yaml
    │   └── quotas.yaml
    └── generated/
```

CI validation should include:
- OpenAPI syntax and reference validation;
- breaking-change detection;
- request/response schema tests;
- generated client compile checks;
- endpoint authorization tests;
- tenant isolation tests;
- idempotency and cursor pagination tests;
- example payload validation.

Do not hand-maintain multiple incompatible API definitions. The OpenAPI contract should become the single source of truth for the Cloud REST API after approval.

## 20. Contract testing strategy

### 20.1 Client/server contract tests

- request and response schema validation;
- required/optional/null field behavior;
- unknown-field tolerance;
- pagination cursor behavior;
- idempotency behavior and key reuse;
- ETag/If-Match concurrency behavior;
- error code and status consistency;
- API version compatibility.

### 20.2 Authentication and authorization tests

- expired, revoked, malformed, and wrong-audience tokens;
- tenant membership removed during active session;
- device revoked while offline;
- role changes;
- cross-tenant IDOR/BOLA attempts;
- resource existence concealment policy;
- unauthorized support/admin access.

### 20.3 Upload/download tests

- interrupted multipart upload;
- repeated part authorization;
- duplicate completion request;
- invalid ETag/checksum;
- hash mismatch;
- quota race with concurrent uploads;
- expired signed URL;
- signed URL leakage scan;
- interrupted download and local checksum verification.

### 20.4 Sync tests

- initial sync;
- offline client catch-up;
- duplicate/replayed operation;
- stale cursor;
- expired sync session;
- simultaneous local and cloud edits;
- rename/move during sync;
- deletion and tombstone;
- client crash before cursor commit;
- client crash after server applied operation;
- tenant mismatch in a sync operation.

### 20.5 Share tests

- expired and revoked link;
- password-protected share;
- download limit;
- brute-force and rate limiting;
- attempt to change node/tenant identifier;
- token in logs/referrer/telemetry;
- share redemption after tenant membership change (share policy applies independently).

## 21. Acceptance criteria for API readiness

The API contract is ready for implementation when:

1. Authentication and tenant authorization flow are approved.
2. Resource IDs and tenant context behavior are defined.
3. Error model, pagination, idempotency, and concurrency behavior are approved.
4. Upload/download lifecycle and object-storage authorization are tested in a PoC.
5. Sync root, change cursor, manifest, operation, and conflict semantics are finalized.
6. Cloud resource schemas match `database-design.md`.
7. All cloud operations have role/permission requirements.
8. Tenant isolation is designed for metadata, object storage, cache, search, workers, backups, and restore.
9. Local Shared Core FFI contract is versioned and tested on the target platforms.
10. OpenAPI specification passes lint, reference, and breaking-change checks.
11. Contract, security, and failure-injection test suites pass.
12. No critical or high-severity authorization issue remains unresolved for production launch.

## 22. Open decisions

1. Final API domain and environment hostnames.
2. Identity provider, OAuth scopes, MFA, refresh-token rotation, and account recovery.
3. Personal tenant versus organization tenant launch scope.
4. Final permission model and role matrix.
5. Object storage provider and multipart protocol.
6. Upload size limits, part size, signed URL TTL, and concurrency limits.
7. Whether small files use a direct API fallback or always use object storage transfer.
8. Sync protocol versioning and detailed reconciliation semantics.
9. Whether sync supports two-way, one-way upload, and one-way download at launch.
10. Conflict resolution policy and retention of both sides.
11. Share password policy, recipient restrictions, and download limits.
12. API rate limits, quota semantics, and billing events.
13. Audit retention and customer-visible audit history.
14. FFI function signatures and typed-versus-JSON request interface.
15. Minimum supported client versions and API deprecation period.
16. Public share hostname and capability-token handling.
17. Whether cloud metadata is server-readable or client-encrypted in each service tier.

---

## Appendix A — Initial endpoint implementation order

### Cloud API foundation

1. `GET /me`
2. `GET /me/tenants`
3. `POST /tenants/{tenant_id}/devices`
4. `GET /tenants/{tenant_id}/quota`
5. `GET /tenants/{tenant_id}/nodes`
6. `POST /tenants/{tenant_id}/folders`
7. `GET /tenants/{tenant_id}/nodes/{node_id}`

### Transfer and metadata

8. `POST /tenants/{tenant_id}/uploads`
9. Upload part authorization and completion
10. `POST /tenants/{tenant_id}/nodes/{node_id}/download-grants`
11. `PATCH /tenants/{tenant_id}/nodes/{node_id}`
12. Move, trash, restore, and version endpoints

### Sync and share

13. Sync roots and sessions
14. Change feed and cursor commit
15. Manifest and batch operations
16. Conflict listing and resolution
17. Share creation, redemption, revocation, and download grants

### Administrative and operational

18. Membership administration
19. Usage and audit APIs
20. Support/break-glass workflow APIs, only after governance and audit requirements are approved

## Appendix B — Key API invariants

- Local P0 file management must not call the Cloud API.
- A cloud resource ID is not authorization.
- Tenant context is resolved and enforced by the server.
- A signed object URL is short-lived and scoped to a single transfer.
- A completed upload is not accepted until integrity and metadata finalization succeed.
- Downloaded content is not marked complete before integrity validation where feasible.
- Sync cursors advance only after the client successfully applies the received changes.
- Concurrent content changes are surfaced as conflicts.
- Share tokens grant only limited access to the explicitly shared resource.
- A batch request reports each item outcome; partial completion is explicit.
- No API endpoint is required for AI functionality in the initial release.
