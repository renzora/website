// Attaching an asset's file to a publish form, however large it is.
//
// Cloudflare refuses a request over about 100 MB, so a large file is sent to
// storage first, in parts, and the form carries its `upload_id` instead. The
// protocol is described in crates/api/src/direct_upload.rs.
(function () {
    const API = '/api/marketplace/uploads';
    // Below this a file goes in the form as it always has: one request instead
    // of four, and well clear of the limit.
    const DIRECT_FROM = 20 * 1024 * 1024;
    const PARTS_AT_ONCE = 3;
    const TRIES = 5;

    // Finished uploads by File, so fixing a mistake in the form and pressing
    // Publish again does not send the whole file a second time.
    const finished = new WeakMap();

    const wait = (ms) => new Promise((done) => setTimeout(done, ms));

    async function api(token, method, path, body) {
        const res = await fetch(API + path, {
            method,
            headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
            body: body && JSON.stringify(body)
        });
        const data = await res.json().catch(() => ({}));
        if (!res.ok) {
            const error = new Error(data.error || 'The upload failed (' + res.status + ')');
            error.status = res.status;
            throw error;
        }
        return data;
    }

    // XMLHttpRequest, because fetch cannot report how much has been sent.
    function putPart(url, blob, onSent) {
        return new Promise((resolve, reject) => {
            const xhr = new XMLHttpRequest();
            xhr.open('PUT', url);
            xhr.upload.onprogress = (e) => onSent(e.loaded);
            xhr.onload = () => {
                const etag = xhr.getResponseHeader('ETag');
                if (xhr.status === 200 && etag) resolve(etag);
                else reject(new Error('Storage refused part of the file (' + xhr.status + ')'));
            };
            xhr.onerror = () => reject(new Error('The connection to storage was lost. Check your internet and try again.'));
            xhr.send(blob);
        });
    }

    async function sendParts(upload, file, onProgress) {
        const sent = {};
        const report = () => onProgress(Object.values(sent).reduce((a, b) => a + b, 0) / file.size);
        const queue = upload.parts.slice();
        const done = [];
        let failed = false;

        async function worker() {
            while (queue.length && !failed) {
                const part = queue.shift();
                const from = (part.number - 1) * upload.part_size;
                const blob = file.slice(from, from + upload.part_size);
                for (let attempt = 1; ; attempt++) {
                    try {
                        const etag = await putPart(part.url, blob, (n) => { sent[part.number] = n; report(); });
                        done.push({ number: part.number, etag });
                        break;
                    } catch (e) {
                        sent[part.number] = 0;
                        if (failed || attempt === TRIES) { failed = true; throw e; }
                        await wait(1000 * 2 ** (attempt - 1));
                    }
                }
            }
        }
        await Promise.all(Array.from({ length: PARTS_AT_ONCE }, worker));
        return done;
    }

    // Wait for the server to check the file. A failed poll is not a failed
    // upload, so a few in a row are allowed.
    async function untilReady(token, id) {
        for (let misses = 0; ;) {
            await wait(1500);
            let state;
            try {
                state = await api(token, 'GET', '/' + id);
                misses = 0;
            } catch (e) {
                if (e.status === 404 || ++misses === TRIES) throw e;
                continue;
            }
            if (state.status === 'ready') return;
            if (state.status === 'failed') throw new Error(state.error || 'The server could not read the file');
        }
    }

    async function upload(token, file, onStatus) {
        const earlier = finished.get(file);
        if (earlier) {
            const state = await api(token, 'GET', '/' + earlier).catch(() => ({}));
            if (state.status === 'ready') return earlier;
        }

        const started = await api(token, 'POST', '', { filename: file.name, size: file.size });
        try {
            const parts = await sendParts(started, file, (share) =>
                onStatus('Uploading ' + Math.min(99, Math.floor(share * 100)) + '%'));
            onStatus('Checking the file...');
            await api(token, 'POST', '/' + started.id + '/complete', { parts });
            await untilReady(token, started.id);
        } catch (e) {
            // Best effort: anything left is removed after a day.
            api(token, 'DELETE', '/' + started.id).catch(() => {});
            throw e;
        }
        finished.set(file, started.id);
        return started.id;
    }

    // Add `file` to a publish form. `onStatus` gets text to show while a large
    // one is sent.
    window.attachAssetFile = async function (form, file, token, onStatus) {
        if (file.size >= DIRECT_FROM) {
            try {
                form.append('upload_id', await upload(token, file, onStatus));
                return;
            } catch (e) {
                // 404 on starting means this server has no object storage, as
                // in local development. Send the file in the form.
                if (e.status !== 404) throw e;
            }
        }
        form.append('file', file, file.name);
    };
})();
