use leptos::prelude::*;

/// `/play/:slug` — the embeddable game player.
///
/// Rendered by `PlayShell` (no nav, no footer) and framable from any site, so
/// a developer can drop it into their own page with an `<iframe>`. The game
/// itself runs in a second, sandboxed iframe whose files come from
/// `/api/play/…` (see `crates/api/src/play.rs`); this page is only the cover,
/// the Play button, the purchase gate and the fullscreen control around it.
///
/// Click-to-play by default, because browsers only start audio after a user
/// gesture and a page full of embeds should not all boot at once.
/// `?autoplay=1` skips the cover.
#[component]
pub fn PlayPage() -> impl IntoView {
    view! {
        <div id="pl-root" class="relative w-full h-screen bg-black overflow-hidden select-none">
            <div id="pl-bg" class="absolute inset-0 bg-cover bg-center scale-110 blur-2xl opacity-40"></div>
            <div class="absolute inset-0 bg-gradient-to-b from-black/30 via-black/50 to-black/80"></div>

            <div id="pl-cover" class="relative z-10 h-full flex flex-col items-center justify-center gap-4 px-6 text-center">
                <div class="spinner"></div>
            </div>

            <div id="pl-stage" class="hidden absolute inset-0 z-20 bg-black"></div>

            <div id="pl-bar" class="hidden absolute z-30 bottom-3 right-3 flex items-center gap-1.5 opacity-60 hover:opacity-100 transition-opacity">
                <a id="pl-home" target="_blank" rel="noopener" title="Open on Renzora"
                   class="inline-flex items-center gap-1.5 h-8 px-2.5 rounded-lg bg-black/70 backdrop-blur border border-white/10 text-[11px] font-semibold text-zinc-200 hover:text-white">
                    <i class="ph ph-game-controller text-sm text-fuchsia-400"></i>"Renzora"
                </a>
                <button type="button" onclick="plFullscreen()" title="Fullscreen" aria-label="Fullscreen"
                        class="inline-flex items-center justify-center w-8 h-8 rounded-lg bg-black/70 backdrop-blur border border-white/10 text-zinc-200 hover:text-white">
                    <i class="ph ph-corners-out text-base"></i>
                </button>
            </div>
        </div>
        <script>
            r#"
            (function () {
            const root = document.getElementById('pl-root');
            const cover = document.getElementById('pl-cover');
            const slug = decodeURIComponent(location.pathname.replace(/\/+$/, '').split('/').pop() || '');
            const listing = location.origin + '/marketplace/asset/' + encodeURIComponent(slug);
            const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
            const money = cr => ((cr || 0) / 10).toLocaleString('en-US', { style: 'currency', currency: 'USD' });
            const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
            document.getElementById('pl-home').href = listing;

            const btn = (label, icon, attrs) =>
                `<${attrs.href ? 'a' : 'button type="button"'} ${attrs.href ? `href="${attrs.href}" target="_blank" rel="noopener"` : `onclick="${attrs.onclick}"`}
                    class="inline-flex items-center gap-2 h-12 px-6 rounded-xl bg-fuchsia-600 hover:bg-fuchsia-500 text-white text-[15px] font-semibold shadow-lg shadow-fuchsia-900/40 transition-colors">
                    <i class="ph ${icon} text-lg"></i>${label}</${attrs.href ? 'a' : 'button'}>`;

            function showCover(s, action, note) {
                if (s && s.thumbnail_url) {
                    document.getElementById('pl-bg').style.backgroundImage = `url("${encodeURI(s.thumbnail_url)}")`;
                }
                cover.innerHTML = `
                    ${s && s.thumbnail_url ? `<img src="${esc(s.thumbnail_url)}" alt="" class="w-40 sm:w-56 aspect-[4/3] object-cover rounded-2xl ring-1 ring-white/10 shadow-2xl" />` : ''}
                    <div>
                        <h1 class="text-xl sm:text-3xl font-bold text-white">${esc(s ? s.name : 'Game not found')}</h1>
                        ${s && s.creator_name ? `<p class="mt-1 text-sm text-zinc-400">by ${esc(s.creator_name)}</p>` : ''}
                    </div>
                    ${action || ''}
                    ${note ? `<p class="text-xs text-zinc-400 max-w-sm">${note}</p>` : ''}
                    <a href="${listing}" target="_blank" rel="noopener" class="text-[11px] text-zinc-500 hover:text-zinc-300">Made with Renzora Engine</a>`;
            }

            function play(url) {
                const stage = document.getElementById('pl-stage');
                const frame = document.createElement('iframe');
                frame.src = url;
                // No allow-same-origin: the build gets an opaque origin and
                // cannot reach renzora.com's storage. The server sends the same
                // sandbox as a CSP, which also covers the build opened directly.
                frame.setAttribute('sandbox', 'allow-scripts allow-pointer-lock allow-popups allow-forms allow-modals allow-downloads');
                frame.setAttribute('allow', 'fullscreen; gamepad; autoplay; clipboard-write');
                frame.setAttribute('allowfullscreen', '');
                frame.title = document.title;
                frame.className = 'w-full h-full border-0 block';
                stage.innerHTML = '';
                stage.appendChild(frame);
                stage.classList.remove('hidden');
                document.getElementById('pl-bar').classList.remove('hidden');
                frame.focus();
            }

            window.plFullscreen = function () {
                const el = root;
                if (document.fullscreenElement) document.exitFullscreen();
                else if (el.requestFullscreen) el.requestFullscreen().catch(() => {});
                else if (el.webkitRequestFullscreen) el.webkitRequestFullscreen();
            };

            (async function () {
                let s = null;
                try {
                    const res = await fetch('/api/play/' + encodeURIComponent(slug) + '/session',
                        { headers: token ? { 'Authorization': 'Bearer ' + token } : {} });
                    if (res.ok) s = await res.json();
                } catch (e) {}
                if (!s) { showCover(null, '', 'This game could not be found.'); return; }
                document.title = s.name + ' — play on Renzora';

                if (!s.playable) {
                    showCover(s, btn('View on Renzora', 'ph-arrow-square-out', { href: listing }),
                        'This game does not have a browser version. Download it from its page instead.');
                    return;
                }
                if (s.needs_purchase) {
                    showCover(s, btn('Buy · ' + esc(money(s.price_credits)), 'ph-shopping-cart', { href: listing }),
                        token ? 'Buy it with your Renzora wallet, then come back to play.'
                              : 'Sign in on Renzora and buy it with your wallet to play.');
                    return;
                }
                window.plStart = () => play(s.url);
                if (new URLSearchParams(location.search).get('autoplay') === '1') { play(s.url); return; }
                showCover(s, btn('Play', 'ph-play-fill', { onclick: 'plStart()' }));
            })();
            })();
            "#
        </script>
    }
}
