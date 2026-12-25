# V3 practical HTTP requests and uploads

Status: implemented; final validation evidence is recorded in `PROGRESS.md`.
Decision #161 selected the surface and ownership model, Decision #162 approved
the direct `url` dependency, and Decision #163 records the completed result.

## Public surface

The ordinary API is URL-first in the user sense and policy-light:

```solveig
response <- std.http.get url
response <- std.http.postWith
    (std.http.withJsonBody payload std.http.defaultOptions)
    url
response <- std.http.getWith
    (std.http.withHeader "Accept" "application/json" $
        std.http.withQuery [("q", "a phrase"), ("tag", "one"), ("tag", "two")]
            std.http.defaultOptions)
    url
```

`get`, `head`, `post`, `put`, `patch`, `delete`, and `options` accept a URL
string directly. Their `With` forms accept immutable `HttpOptions` before the
URL. `request method url` and `requestWith options method url` support dynamic
method selection. The former `Request` builder and limits-first execution API
were migrated rather than retained as compatibility aliases.

`HttpOptions` is reusable data, never a live client. It contains headers,
ordered query pairs, a closed request-body choice, `Duration`, redirects,
replay permission, and response policy. Header setters use strings and validate
before host work. Last setting wins case-insensitively. Query and form pairs
retain order and duplicate keys; the host URL library performs UTF-8 encoding.
`Host`, `Content-Length`, and `Transfer-Encoding` remain transport-owned.

The default whole-buffer cap is 8 MiB. Scoped responses have no total quota by
default, but every pull is at most 32 KiB. `withMaximumResponseBytes (Just n)`
adds a cumulative quota. Headers remain bounded to 64 KiB, the whole-request
deadline is 15 seconds, and at most five redirects are followed by default.
Limits are optional advanced setters, not the primary user-facing shape.

Body options cover strict `Bytes`, UTF-8 text, retained `BytesBuilder` chunks,
`Path`, `Json`, and form pairs. Text, JSON, and form bodies supply a default
content type only when the caller did not set one. Builder upload does not
concatenate one packed body. File upload opens once, reads incrementally, and
rewinds the same file for permitted replay. JSON uses the existing renderer and
retains structured `JsonError` in `RequestJsonError`.

Scoped input stays a separate `Stream scope HttpError Bytes` argument rather
than being stored in `HttpOptions`. `requestStream[With]` buffers the response;
`withStreamResponse[With]` exposes the response through the completed rank-2
download callback. `ensureSuccess` opts into 4xx/5xx rejection; transport calls
continue returning those statuses normally.

## Host boundary and redirects

`HttpRequestBody` distinguishes empty, bytes, chunks, file, form, pending
stream, and attached one-shot reader states. VM payloads use existing typed
tuples/lists/Maybe values and are decoded once. No VM value or heap reference
crosses the host boundary. File paths resolve against the runtime-local cwd
before host work.

One manual redirect loop wraps ureq's maintained framing/TLS transport. The
	direct `url` 2.5.9 dependency owns absolute parsing, relative `Location`
resolution, origin comparison, and query/form encoding. One original deadline
covers all attempts. A 303 changes non-HEAD to GET; 301/302 change POST to GET;
307/308 preserve method and body. Cross-origin redirects remove Authorization,
Cookie, and Proxy-Authorization while retaining ordinary headers.

`ReplayableBodies` permits strict, builder, form, JSON/text, and file replay.
`NoReplay` rejects body replay. Scoped streams are always one-shot and fail as
`BodyReplayError`; they are never buffered implicitly. There are no automatic
retries, ambient sessions, cookies, disabled certificate verification, or a
second HTTP client.

## Scoped upload bridge

Ureq is synchronous and cannot execute a Solveig stream pull from its host
reader. Each live upload therefore owns one explicit joined host thread. This
is a resource analogous to a live child process, not a scheduler, async
runtime, timer, pool, or second stream protocol.

The resource uses a one-slot Rust command channel and the existing completion
channel/request table. A host `Read` emits one demand completion; the VM then
pulls exactly one Solveig chunk and supplies it or EOF. Empty chunks are skipped
in std. At most one supplied chunk is buffered and the VM remains the only
executor of upstream effects.

The same monotonic `HandleId` identifies upload and eventual response-body
ownership. Once response headers arrive, the owner thread enters a response
read loop over the existing `HttpBody`, so no response body crosses thread
ownership. Raw start/continue events return `(Handle, Maybe responseInfo)`;
Nothing is demand and Just transfers status, headers, and the handle.

Bracket release handles normal return, source failure, response failure,
defect, cancellation, early response exit, and interrupted close. It wakes a
reader waiting for source data, discards a late response, and joins the owner
unconditionally. A network syscall already inside ureq remains bounded by the
original request deadline rather than a duplicate timer.

## Acceptance

Hermetic loopback tests cover URL-only verbs, ordered duplicate/Unicode query
and form encoding, content-type defaults and override, builder/file bodies,
repeatable and forbidden redirects, cross-origin credential stripping, framing
header rejection, strict and scoped stream responses, empty chunks, producer
failure, direct cancellation after host demand, one-shot replay refusal, and
continued requests after cleanup. Existing framing, TLS, timeout, redirect
bounds, body/header bounds, early response return, error, defect, cancellation,
and blocked-read tests remain green.

Public/inferred type snapshots, API-doc assertions, diagnostics, examples,
tutorials, and the formatter corpus are migrated. Runtime changes require the
workspace, focused HTTP, VM GC-stress, HTTP GC-stress, formatter, rustfmt,
clippy, diff, and no-`.snap.new` gates. No benchmark is needed because this
milestone makes no performance claim. DNS/TLS/TCP/UDP gaps are the next V3
network slice, not part of this HTTP completion.
