use leptos::prelude::*;

/// The downloads, as a section of the home page. `/#download` is the address
/// the docs and the `/download` redirect point at.
#[component]
pub fn DownloadSection() -> impl IntoView {
    view! {
        <section id="download" class="hm-wrap hm-section dl">
            <div class="dl-head">
                <div>
                    <h2 class="hm-display hm-h2">"Download Renzora"</h2>
                    <p class="dl-release">
                        <span id="dl-release-label">"Latest stable release: "</span>
                        <span id="dl-release-tag">"resolving…"</span>
                        <span id="dl-release-note"></span>
                    </p>
                </div>
                // Stable / nightly switch
                <div class="dl-channels" role="group" aria-label="Release channel">
                    <button type="button" id="ch-stable" aria-pressed="true" onclick="dlChannel('stable')">"Stable"</button>
                    <button type="button" id="ch-nightly" aria-pressed="false" onclick="dlChannel('nightly')">"Nightly"</button>
                </div>
            </div>

            <div class="dl-grid">
                // One row per platform; the build (architecture) is picked from
                // the row's dropdown. Which release each channel points at, and
                // which builds it has, is asked of GitHub on load (`dlResolve`),
                // never written into the page: a hard-coded stable tag kept
                // linking to r1-alpha7 after that release was withdrawn.
                // Without JS every button opens the releases list, which is
                // always there.
                <div class="dl-rows">
                    <DownloadRow platform="windows" name="Windows" icon="ph ph-windows-logo" opt_label="x64" opt_asset="windows-x64.zip" />
                    <DownloadRow platform="macos" name="macOS" icon="ph ph-apple-logo" opt_label="Apple Silicon" opt_asset="macos-arm64.zip" />
                    <DownloadRow platform="linux" name="Linux" icon="ph ph-linux-logo" opt_label="x64" opt_asset="linux-x64.zip" />
                    <DownloadRow platform="web" name="Web" icon="ph ph-globe" opt_label="wasm32" opt_asset="web-wasm32.zip" />
                    <p class="dl-foot">
                        "On a computer, unzip it and run it. The web build is for hosting on your own server. Older versions are on the "
                        <a href="https://github.com/renzora/engine/releases" target="_blank" rel="noopener noreferrer">"releases page"</a>"."
                    </p>
                </div>

                <div class="dl-source">
                    <h3>"Or build it from source"</h3>
                    <p>"You need git, a Rust toolchain, about 16 GB of RAM and 100 GB of free disk. The first build is slow, and the ones after it are incremental."</p>
                    <pre id="dl-commands" tabindex="0" aria-label="Build commands"><code>"git clone https://github.com/renzora/engine.git\ncd engine\ncargo renzora"</code></pre>
                    <div class="dl-source-actions">
                        <button type="button" class="hm-btn hm-copy" onclick="dlCopy(this)"><i class="ph ph-copy"></i><span>"Copy commands"</span></button>
                        <a class="hm-btn" href="https://github.com/renzora/engine" target="_blank" rel="noopener noreferrer"><i class="ph ph-github-logo"></i>"View on GitHub"</a>
                    </div>
                </div>
            </div>
        </section>

        // ── Post-download signup prompt (revealed after a download starts) ──
        <div id="dl-modal" class="hidden fixed inset-0 z-[100] items-center justify-center p-4" role="dialog" aria-modal="true" aria-labelledby="dl-modal-title">
            <div class="absolute inset-0 bg-black/70 backdrop-blur-sm" onclick="dlClose()"></div>
            <div class="relative w-full max-w-md bg-surface-card border border-white/[0.08] rounded-2xl shadow-2xl shadow-black/60 p-6 max-h-[90vh] overflow-y-auto">
                <button onclick="dlClose()" class="absolute top-3 right-3 w-8 h-8 rounded-full bg-white/[0.05] hover:bg-white/[0.1] text-zinc-400 hover:text-white flex items-center justify-center transition-all" aria-label="Close">
                    <i class="ph ph-x"></i>
                </button>
                <div class="text-center">
                    <div class="w-14 h-14 rounded-2xl bg-emerald-500/10 border border-emerald-500/20 flex items-center justify-center mx-auto mb-4">
                        <i class="ph ph-check-circle text-3xl text-emerald-400"></i>
                    </div>
                    <h2 id="dl-modal-title" class="text-xl font-bold">"Your download is starting"</h2>
                    <p class="text-zinc-400 mt-2 text-sm">"Create a free account to get the most out of Renzora."</p>
                </div>
                <ul class="mt-6 space-y-3.5">
                    <li class="flex items-start gap-3">
                        <div class="w-8 h-8 rounded-lg bg-teal-500/10 flex items-center justify-center shrink-0"><i class="ph ph-storefront text-teal-400"></i></div>
                        <p class="text-sm text-zinc-300 leading-snug">"Download free assets, models and plugins from the marketplace"</p>
                    </li>
                    <li class="flex items-start gap-3">
                        <div class="w-8 h-8 rounded-lg bg-accent/10 flex items-center justify-center shrink-0"><i class="ph ph-upload-simple text-accent"></i></div>
                        <p class="text-sm text-zinc-300 leading-snug">"Publish and sell your own creations"</p>
                    </li>
                    <li class="flex items-start gap-3">
                        <div class="w-8 h-8 rounded-lg bg-sky-500/10 flex items-center justify-center shrink-0"><i class="ph ph-books text-sky-400"></i></div>
                        <p class="text-sm text-zinc-300 leading-snug">"Keep every purchase in your library, ready to re-download"</p>
                    </li>
                    <li class="flex items-start gap-3">
                        <div class="w-8 h-8 rounded-lg bg-amber-500/10 flex items-center justify-center shrink-0"><i class="ph ph-trophy text-amber-400"></i></div>
                        <p class="text-sm text-zinc-300 leading-snug">"Earn XP, level up, and unlock perks"</p>
                    </li>
                </ul>
                <a href="/register" class="mt-6 block text-center px-6 py-3 rounded-xl text-sm font-semibold bg-purple-600 text-white hover:bg-purple-500 transition-all">"Create your free account"</a>
                <div class="mt-3 flex items-center justify-center gap-3 text-xs">
                    <a href="/login" class="text-zinc-400 hover:text-white transition-colors">"Sign in"</a>
                    <span class="text-zinc-700">"·"</span>
                    <a href="/donate" class="text-rose-400 hover:text-rose-300 transition-colors inline-flex items-center gap-1"><i class="ph ph-heart"></i>"Donate"</a>
                    <span class="text-zinc-700">"·"</span>
                    <button onclick="dlClose()" class="text-zinc-500 hover:text-zinc-300 transition-colors">"Maybe later"</button>
                </div>
            </div>
        </div>

        // ── Post-download prompt logic ──
        <script>
            r#"
            // Record the download. Nothing here blocks the click: the link still
            // navigates to GitHub whether or not this lands, and keepalive lets the
            // request outlive the page unload.
            function dlTrack(el) {
                try {
                    const asset = (el.getAttribute('href') || '').split('/').pop() || '';
                    const platform = /windows/i.test(asset) ? 'windows'
                        : /macos/i.test(asset) ? 'macos'
                        : /linux/i.test(asset) ? 'linux'
                        : /wasm|web/i.test(asset) ? 'web'
                        : 'unknown';
                    const tag = DL_TAGS[dlChannelName] || '';
                    fetch('/api/launcher/download', {
                        method: 'POST',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({ platform: platform, version: tag, source: 'website' }),
                        keepalive: true
                    }).catch(function() {});
                } catch (e) {}
            }

            function dlPrompt() {
                // Skip the signup prompt for people who are already logged in.
                if (document.cookie.match(/(^|;)\s*user\s*=/)) return;
                const m = document.getElementById('dl-modal');
                if (!m) return;
                m.classList.remove('hidden');
                m.classList.add('flex');
                document.body.style.overflow = 'hidden';
            }
            function dlClose() {
                const m = document.getElementById('dl-modal');
                if (!m) return;
                m.classList.add('hidden');
                m.classList.remove('flex');
                document.body.style.overflow = '';
            }
            document.addEventListener('keydown', function(e) { if (e.key === 'Escape') dlClose(); });

            function dlCopy(btn) {
                var label = btn.querySelector('span');
                var say = function(text) {
                    label.textContent = text;
                    setTimeout(function() { label.textContent = 'Copy commands'; }, 2000);
                };
                var pre = document.getElementById('dl-commands');
                if (!navigator.clipboard) { getSelection().selectAllChildren(pre); return say('Selected, press Ctrl+C'); }
                navigator.clipboard.writeText(pre.textContent.trim()).then(
                    function() { say('Copied'); },
                    function() { getSelection().selectAllChildren(pre); say('Selected, press Ctrl+C'); }
                );
            }

            // ── Download channel + per-platform build picker ──
            // Every build a release may carry, per platform: [asset, label]. A
            // channel shows only the ones its release actually has, read from
            // the release's asset list, so a release that skipped a platform
            // never offers a dead link.
            //
            // Editors only: the runtimes (`renzora-runtime-*`) are the export
            // templates, and the editor fetches the one it needs when it exports
            // a game, so nobody has to download them by hand. macOS is a
            // .zip like the rest (the signed app, zipped); it was once a .dmg.
            var DL_BUILDS = {
                windows: [
                    ['windows-x64.zip', 'x64'],
                    ['windows-arm64.zip', 'ARM64']
                ],
                macos: [
                    ['macos-arm64.zip', 'Apple Silicon'],
                    ['macos-x64.zip', 'Intel']
                ],
                linux: [
                    ['linux-x64.zip', 'x64'],
                    ['linux-arm64.zip', 'ARM64']
                ],
                web: [
                    ['web-wasm32.zip', 'wasm32'],
                    ['engine-source.zip', 'Engine source']
                ]
            };
            var DL_RELEASES = 'https://github.com/renzora/engine/releases';
            // Per channel, once resolved: { tag, assets: [names] }, or null when
            // GitHub has no such release (no stable has been published yet, or
            // the lookup failed).
            var DL_REL = { stable: null, nightly: null };
            var DL_TAGS = { stable: null, nightly: null };
            var dlChannelName = 'stable';
            var dlResolved = false;

            function dlAssetUrl(asset) {
                var tag = DL_TAGS[dlChannelName];
                if (!tag || !asset) return DL_RELEASES;
                return DL_RELEASES + '/download/' + tag + '/' + asset;
            }

            function dlBuildsFor(ch) {
                var rel = DL_REL[ch];
                var out = {};
                Object.keys(DL_BUILDS).forEach(function(p) {
                    out[p] = rel ? DL_BUILDS[p].filter(function(b) { return rel.assets.indexOf(b[0]) >= 0; }) : [];
                });
                return out;
            }

            // Keep a row's button in step with its dropdown.
            function dlPick(sel) {
                var platform = sel.getAttribute('data-dl-select');
                var btn = document.querySelector('[data-dl-button="' + platform + '"]');
                if (btn) btn.href = dlAssetUrl(sel.value);
            }

            // The button at the top of the page downloads straight away where
            // one build is the obvious answer. A Mac is not such a place: the
            // browser reports Intel on Apple Silicon too, so there it leads to
            // the picker, as it does on a phone.
            function dlHero() {
                var btn = document.getElementById('hero-download');
                var label = document.getElementById('hero-download-label');
                var rel = document.getElementById('hero-release');
                if (!btn || !label) return;
                var ua = navigator.userAgent;
                var os = /Android|iPhone|iPad|CrOS/.test(ua) ? '' : /Windows/.test(ua) ? 'Windows'
                    : /Macintosh/.test(ua) ? 'macOS' : /Linux/.test(ua) ? 'Linux' : '';
                var asset = os === 'Windows' ? 'windows-x64.zip'
                    : os === 'Linux' && !/aarch64|arm/i.test(ua) ? 'linux-x64.zip' : '';
                var has = DL_REL[dlChannelName];
                if (!has || has.assets.indexOf(asset) < 0) asset = '';
                label.textContent = os ? 'Download for ' + os : 'Download Renzora';
                btn.href = asset ? dlAssetUrl(asset) : '#download';
                if (asset) btn.dataset.asset = asset; else delete btn.dataset.asset;
                if (rel && DL_TAGS[dlChannelName]) rel.textContent = DL_TAGS[dlChannelName] + ' is an early alpha';
            }

            function dlRender() {
                // Before the lookup answers, leave the server-rendered rows
                // (which link to the releases list) as they are.
                if (!dlResolved) return;
                var builds = dlBuildsFor(dlChannelName);
                document.querySelectorAll('[data-dl-select]').forEach(function(sel) {
                    var platform = sel.getAttribute('data-dl-select');
                    var opts = builds[platform] || [];
                    var card = document.querySelector('[data-dl-card="' + platform + '"]');
                    var btn = document.querySelector('[data-dl-button="' + platform + '"]');
                    var prev = sel.value;

                    sel.innerHTML = '';
                    if (!opts.length) {
                        var none = document.createElement('option');
                        none.value = '';
                        none.textContent = 'Not in this release';
                        sel.appendChild(none);
                        sel.disabled = true;
                        if (card) card.classList.add('opacity-40');
                        if (btn) btn.href = DL_RELEASES;
                        return;
                    }

                    sel.disabled = false;
                    if (card) card.classList.remove('opacity-40');
                    opts.forEach(function(o) {
                        var el = document.createElement('option');
                        el.value = o[0];
                        el.textContent = o[1];
                        sel.appendChild(el);
                    });
                    // Keep the visitor's pick across a channel switch when that
                    // build exists on the new channel too.
                    sel.value = opts.some(function(o) { return o[0] === prev; }) ? prev : opts[0][0];
                    if (btn) btn.href = dlAssetUrl(sel.value);
                });
                dlHero();
            }

            function dlChannel(ch) {
                dlChannelName = ch;
                var nightly = ch === 'nightly';
                [['ch-stable', !nightly], ['ch-nightly', nightly]].forEach(function(pair) {
                    var btn = document.getElementById(pair[0]);
                    if (btn) btn.setAttribute('aria-pressed', pair[1] ? 'true' : 'false');
                });

                var label = document.getElementById('dl-release-label');
                var tagEl = document.getElementById('dl-release-tag');
                var note = document.getElementById('dl-release-note');
                var shown = dlResolved ? (DL_TAGS[ch] || 'see all releases') : 'resolving…';
                if (nightly) {
                    if (label) label.textContent = 'Latest nightly: ';
                    if (note) note.textContent = ', built from main, expect breakage';
                } else {
                    if (label) label.textContent = 'Latest stable release: ';
                    if (note) note.textContent = '';
                }
                if (tagEl) tagEl.textContent = shown;
                dlRender();
            }

            // Both channels' releases from one lookup, cached in the tab for ten
            // minutes. It used to be cached for the tab's whole life, so a tab
            // open since before r1-alpha8 kept saying there was no stable
            // release, through every reload. The newest published full release is
            // stable, the newest pre-release is
            // nightly. With no usable stable release on GitHub (none published
            // yet, or the last one withdrawn) the Stable button is disabled and the page
            // opens on the nightly, rather than offering links that 404.
            async function dlResolve() {
                var data = null;
                try {
                    var cached = JSON.parse(sessionStorage.getItem('renzora_releases_v3') || 'null');
                    if (cached && Date.now() - cached.at < 10 * 60 * 1000) data = cached.data;
                } catch (e) {}
                if (!data) {
                    try {
                        var res = await fetch('https://api.github.com/repos/renzora/engine/releases?per_page=30');
                        if (!res.ok) throw new Error('releases lookup failed');
                        var list = (await res.json()) || [];
                        // A release counts only when it carries an editor we
                        // offer: a withdrawn release can stay on GitHub with its
                        // files deleted (r1-alpha7 did), and must be skipped.
                        var known = [];
                        Object.keys(DL_BUILDS).forEach(function(p) {
                            DL_BUILDS[p].forEach(function(b) { known.push(b[0]); });
                        });
                        var usable = function(r) {
                            return (r.assets || []).some(function(a) { return known.indexOf(a.name) >= 0; });
                        };
                        var pick = function(pre) {
                            var r = list.find(function(r) { return !r.draft && !!r.prerelease === pre && usable(r); });
                            return r ? { tag: r.tag_name, assets: (r.assets || []).map(function(a) { return a.name; }) } : null;
                        };
                        data = { stable: pick(false), nightly: pick(true) };
                        // Stable must be current: the nightly's own version or
                        // the one just before it (r1-alpha8 while nightlies are
                        // r1-alpha8 or r1-alpha9). Anything older is not offered,
                        // even when it is the newest release that has files:
                        // with r1-alpha7 withdrawn that was r1-alpha6, and
                        // nobody should be handed an engine two versions behind.
                        var ver = function(tag) {
                            var m = /^r(\d+)-alpha(\d+)/.exec(tag || '');
                            return m ? Number(m[1]) * 1000 + Number(m[2]) : null;
                        };
                        if (data.stable && data.nightly) {
                            var s = ver(data.stable.tag), n = ver(data.nightly.tag);
                            if (s !== null && n !== null && s < n - 1) data.stable = null;
                        }
                        try { sessionStorage.setItem('renzora_releases_v3', JSON.stringify({ at: Date.now(), data: data })); } catch (e) {}
                    } catch (e) {
                        var t = document.getElementById('dl-release-tag');
                        if (t) t.textContent = 'see all releases';
                        return;
                    }
                }
                DL_REL = data;
                DL_TAGS = { stable: data.stable && data.stable.tag, nightly: data.nightly && data.nightly.tag };
                dlResolved = true;
                var stableBtn = document.getElementById('ch-stable');
                if (!data.stable && stableBtn) {
                    stableBtn.disabled = true;
                    stableBtn.title = 'No stable release yet';
                }
                dlChannel(data.stable ? 'stable' : 'nightly');
            }
            dlResolve();
            "#
        </script>

        <style>
            r#"
            .dl{scroll-margin-top:0}
            .dl-head{display:flex;flex-wrap:wrap;align-items:end;justify-content:space-between;gap:1.25rem}
            .dl-release{margin-top:.7rem;color:#c3c1cf;font-size:.95rem}
            #dl-release-tag{color:#fff}
            .dl-channels{display:flex;gap:.2rem;padding:.25rem;border-radius:.5rem;background:#141721;border:1px solid #2b3040}
            .dl-channels button{padding:.5rem 1.1rem;border-radius:.35rem;font-size:.9rem;font-weight:600;color:#a9afc0}
            .dl-channels button:hover{color:#fff}
            .dl-channels button[aria-pressed=true]{background:#33467c;color:#fff}
            .dl-channels button:disabled{opacity:.45;cursor:not-allowed}
            .dl-channels button:focus-visible{outline:2px solid #8fb0ff;outline-offset:1px}
            .dl-grid{display:grid;grid-template-columns:1.35fr 1fr;gap:3rem 4rem;margin-top:2rem}
            .dl-row{display:grid;grid-template-columns:2rem 1fr 11.5rem auto;gap:1rem;align-items:center;padding:1rem 0;border-bottom:1px solid rgba(255,255,255,.1)}
            .dl-row>i{font-size:1.6rem;color:#dcdae6}
            .dl-row h3{font-weight:600;font-size:1.1rem}
            .dl-row select{width:100%;padding:.62rem 2rem .62rem .8rem;border-radius:.4rem;border:1px solid #453a63;font-size:.9rem}
            .dl-foot{margin-top:1.1rem;font-size:.9rem;color:#b4b2c1}
            .dl-foot a{color:#d6b8ff;text-decoration:underline;text-underline-offset:.22em}
            .dl-source h3{font-weight:650;font-size:1.1rem;padding-top:1.1rem}
            .dl-source p{margin-top:.5rem;color:#c3c1cf;font-size:.95rem;line-height:1.6}
            .dl-source pre{margin-top:1.1rem;padding:1rem 1.1rem;border-radius:.5rem;background:#141721;border:1px solid #2b3040;overflow-x:auto;font-size:.84rem;line-height:1.8;color:#d5d9e4}
            .dl-source-actions{display:flex;flex-wrap:wrap;gap:.6rem;margin-top:.9rem}
            .dl-source-actions .hm-btn{padding:.6rem 1rem;font-size:.88rem}
            @media (max-width:960px){.dl-grid{grid-template-columns:minmax(0,1fr)}}
            @media (max-width:560px){
                .dl-row{grid-template-columns:1.8rem 1fr auto;gap:.7rem}
                .dl-row select{grid-column:1/-1;grid-row:2}
            }
            "#
        </style>
    }
}

/// One platform's downloads. `opt_label`/`opt_asset` seed the dropdown with
/// the platform's usual build for the first paint; `dlRender` replaces the
/// options once GitHub has said which release each channel is and what it
/// carries. Until then (and without JS) the button opens the releases list,
/// since no tag written here can be trusted to still exist.
#[component]
fn DownloadRow(
    platform: &'static str,
    name: &'static str,
    icon: &'static str,
    opt_label: &'static str,
    opt_asset: &'static str,
) -> impl IntoView {
    view! {
        <div data-dl-card=platform class="dl-row">
            <i class=icon aria-hidden="true"></i>
            <h3>{name}</h3>
            <select data-dl-select=platform onchange="dlPick(this)" aria-label=format!("{name} build")>
                <option value=opt_asset>{opt_label}</option>
            </select>
            <a
                data-dl-button=platform
                href="https://github.com/renzora/engine/releases"
                target="_blank"
                rel="noopener noreferrer"
                onclick="dlTrack(this);dlPrompt()"
                class="hm-btn hm-btn-main"
                aria-label=format!("Download for {name}")
            >
                "Download"
            </a>
        </div>
    }
}
