use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};

/// `/games` — the storefront for games made with Renzora.
///
/// Not a catalogue of its own: games are the marketplace's `games` category,
/// so uploading, releases, reviews, wallet purchases and the library all come
/// from the marketplace, and every card here opens the ordinary listing at
/// `/marketplace/asset/:slug` where it is bought or downloaded. This page only
/// chooses how to show them: an admin-picked hero and Featured shelf (the
/// `featured` flag, ordered by `sort=featured`), New and Popular shelves, and a
/// searchable grid split into free-to-play and for-sale.
///
/// Not to be confused with `/game`, the Renzora Studios title's own page.
#[component]
pub fn GamesPage() -> impl IntoView {
    view! {
        <Title text="Games — Renzora" />
        <Meta name="description" content="Play and buy indie games built with the Renzora engine. Free-to-play showcases and games for sale, paid for with your Renzora wallet. Made a game? Publish it here." />
        <Link rel="canonical" href="https://renzora.com/games" />

        <section class="min-h-[calc(100vh-3rem)] pb-20">

            // ── Hero ────────────────────────────────────────────────────────
            // The newest featured game, full-bleed behind a scrim. Until there
            // is one (or while it loads) it is a plain pitch with the same
            // height, so nothing below jumps when the art arrives.
            <div id="gs-hero" class="relative overflow-hidden h-[420px] sm:h-[500px] border-b border-white/[0.06]">
                <div id="gs-hero-art" class="absolute inset-0 bg-[radial-gradient(ellipse_at_30%_20%,rgba(147,51,234,0.25),transparent_60%),radial-gradient(ellipse_at_80%_80%,rgba(217,70,239,0.15),transparent_55%)]"></div>
                <div class="absolute inset-0 pointer-events-none"
                     style="background: linear-gradient(90deg, rgba(9,4,15,0.95) 0, rgba(9,4,15,0.75) 45%, rgba(9,4,15,0.15) 100%), linear-gradient(180deg, transparent 55%, #09040f)"></div>
                <div class="relative h-full max-w-[1376px] mx-auto px-4 sm:px-8 flex flex-col justify-center gap-4">
                    <span id="gs-hero-badge" class="self-start inline-flex items-center gap-2 h-7 px-3 rounded-full border border-fuchsia-300/35 bg-fuchsia-950/60 text-fuchsia-200 text-[11px] sm:text-xs font-semibold tracking-[0.08em]">
                        <i class="ph ph-game-controller text-sm"></i>"RENZORA GAMES"
                    </span>
                    <h1 id="gs-hero-title" class="max-w-2xl text-[40px] sm:text-6xl font-bold tracking-[-0.035em] leading-[1.02] text-zinc-50">
                        "Games made with Renzora"
                    </h1>
                    <p id="gs-hero-desc" class="max-w-xl text-sm sm:text-base text-zinc-300 leading-relaxed line-clamp-3">
                        "Play free showcases and buy indie games from the people building with the engine. Pay with your wallet, and everything you get stays in your library."
                    </p>
                    <div id="gs-hero-actions" class="flex flex-wrap items-center gap-3 mt-2">
                        <a href="#gs-browse" class="inline-flex items-center gap-2 h-11 px-5 rounded-xl bg-fuchsia-600 hover:bg-fuchsia-500 text-white text-sm font-semibold transition-colors">
                            <i class="ph ph-play text-base"></i>"Browse games"
                        </a>
                        <a href="/marketplace/upload?category=games" class="inline-flex items-center gap-2 h-11 px-5 rounded-xl border border-white/[0.12] bg-white/[0.04] hover:bg-white/[0.08] text-zinc-100 text-sm font-semibold transition-colors">
                            <i class="ph ph-upload-simple text-base"></i>"Publish your game"
                        </a>
                    </div>
                </div>
            </div>

            <div class="max-w-[1376px] mx-auto px-4 sm:px-8 flex flex-col gap-12 mt-10">

                // ── Shelves ─────────────────────────────────────────────────
                // Each hides itself when it has nothing to show.
                <div id="gs-shelf-featured" class="hidden">
                    <h2 class="flex items-center gap-2 text-xl font-bold text-zinc-50 mb-4"><i class="ph ph-star-fill text-amber-400"></i>"Featured"</h2>
                    <div class="gs-row grid grid-flow-col auto-cols-[78%] sm:auto-cols-[42%] lg:auto-cols-[30%] gap-4 overflow-x-auto snap-x snap-mandatory pb-2"></div>
                </div>
                <div id="gs-shelf-new" class="hidden">
                    <h2 class="flex items-center gap-2 text-xl font-bold text-zinc-50 mb-4"><i class="ph ph-sparkle text-fuchsia-400"></i>"New releases"</h2>
                    <div class="gs-row grid grid-flow-col auto-cols-[46%] sm:auto-cols-[30%] lg:auto-cols-[19%] gap-4 overflow-x-auto snap-x snap-mandatory pb-2"></div>
                </div>
                <div id="gs-shelf-popular" class="hidden">
                    <h2 class="flex items-center gap-2 text-xl font-bold text-zinc-50 mb-4"><i class="ph ph-fire text-orange-400"></i>"Most played"</h2>
                    <div class="gs-row grid grid-flow-col auto-cols-[46%] sm:auto-cols-[30%] lg:auto-cols-[19%] gap-4 overflow-x-auto snap-x snap-mandatory pb-2"></div>
                </div>

                // ── Browse ──────────────────────────────────────────────────
                <div id="gs-browse" class="scroll-mt-20">
                    <div class="flex flex-col sm:flex-row sm:items-center gap-3 mb-6">
                        <h2 class="text-xl font-bold text-zinc-50 mr-auto">"All games"</h2>
                        <div role="tablist" class="inline-flex p-1 rounded-xl bg-white/[0.04] border border-white/[0.08] text-sm">
                            <button type="button" data-gs-tab="all" onclick="gsSetTab('all')" class="gs-tab px-3.5 py-1.5 rounded-lg font-medium">"All"</button>
                            <button type="button" data-gs-tab="free" onclick="gsSetTab('free')" class="gs-tab px-3.5 py-1.5 rounded-lg font-medium">"Free to play"</button>
                            <button type="button" data-gs-tab="paid" onclick="gsSetTab('paid')" class="gs-tab px-3.5 py-1.5 rounded-lg font-medium">"For sale"</button>
                        </div>
                        <label class="flex items-center gap-2 h-10 px-3 rounded-xl bg-white/[0.04] border border-white/[0.08] focus-within:border-fuchsia-500/50 transition-colors">
                            <i class="ph ph-magnifying-glass text-zinc-400"></i>
                            <span class="sr-only">"Search games"</span>
                            <input id="gs-search" type="search" placeholder="Search games" oninput="gsOnSearch()"
                                   class="w-40 bg-transparent border-0 outline-none text-sm text-zinc-50 placeholder:text-zinc-500" />
                        </label>
                        <select id="gs-sort" onchange="gsLoadGrid()" aria-label="Sort games"
                                class="h-10 px-3 rounded-xl bg-[#140c22] border border-white/[0.08] text-sm text-zinc-200 outline-none">
                            <option value="featured">"Recommended"</option>
                            <option value="newest">"Newest"</option>
                            <option value="popular">"Most played"</option>
                            <option value="top_rated">"Top rated"</option>
                            <option value="price_asc">"Price: low to high"</option>
                            <option value="price_desc">"Price: high to low"</option>
                        </select>
                    </div>
                    <div id="gs-grid" class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-x-4 gap-y-7">
                        <div class="col-span-full py-16 text-center text-sm text-zinc-500">"Loading games…"</div>
                    </div>
                </div>

                // ── For developers ──────────────────────────────────────────
                <div class="grid md:grid-cols-[1.4fr_1fr] gap-6 items-center rounded-3xl border border-white/[0.08] bg-gradient-to-br from-fuchsia-500/[0.08] via-purple-600/[0.05] to-transparent p-7 sm:p-10">
                    <div>
                        <span class="text-[11px] font-semibold uppercase tracking-[0.22em] text-fuchsia-400">"For developers"</span>
                        <h2 class="mt-2 text-2xl sm:text-3xl font-bold text-zinc-50">"Made a game with Renzora? Put it here."</h2>
                        <p class="mt-3 text-sm text-zinc-300 leading-relaxed max-w-xl">
                            "Upload a build and choose how to offer it. Make it free and it is showcased for anyone to play, or set a price and sell it. Buyers pay from their Renzora wallet, the game lands in their library, and you keep 80% of every sale."
                        </p>
                    </div>
                    <div class="flex flex-col gap-3">
                        <div class="flex items-start gap-3 text-sm text-zinc-300"><i class="ph ph-gift text-lg text-fuchsia-400 mt-0.5"></i><span><b class="text-zinc-100">"Free"</b>" — showcase it on the site and grow your audience."</span></div>
                        <div class="flex items-start gap-3 text-sm text-zinc-300"><i class="ph ph-coins text-lg text-amber-400 mt-0.5"></i><span><b class="text-zinc-100">"Paid"</b>" — sell it for wallet credits; earnings go to your dashboard."</span></div>
                        <div class="flex items-start gap-3 text-sm text-zinc-300"><i class="ph ph-star text-lg text-amber-300 mt-0.5"></i><span><b class="text-zinc-100">"Featured"</b>" — standout games are picked for the top of this page."</span></div>
                        <a href="/marketplace/upload?category=games" class="mt-2 self-start inline-flex items-center gap-2 h-11 px-5 rounded-xl bg-fuchsia-600 hover:bg-fuchsia-500 text-white text-sm font-semibold transition-colors">
                            <i class="ph ph-upload-simple text-base"></i>"Publish your game"
                        </a>
                    </div>
                </div>
            </div>
        </section>

        <script>
            r#"
            (function () {
            const API = '/api/marketplace?category=games&page=1';
            const rzMoney = window.rzMoney || (cr => ((cr || 0) / 10).toLocaleString('en-US', { style: 'currency', currency: 'USD' }));
            const priceText = cr => cr === 0 ? 'Free' : rzMoney(cr);
            const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
            const href = a => '/marketplace/asset/' + encodeURIComponent(a.slug);
            let tab = 'all';
            let searchTimer = null;

            async function fetchGames(extra) {
                try {
                    const r = await fetch(API + (extra || ''));
                    if (!r.ok) return [];
                    const d = await r.json();
                    return Array.isArray(d.assets) ? d.assets : [];
                } catch (e) { return []; }
            }

            // Thumbnail, or a monogram cover in the games colour when there is none.
            function art(a, size) {
                if (a.thumbnail_url) {
                    return `<img src="${esc(a.thumbnail_url)}" alt="" loading="lazy" decoding="async" class="absolute inset-0 w-full h-full object-cover transition-transform duration-500 ease-out group-hover:scale-105" />`;
                }
                const mono = (a.name || '?').split(/\s+/).filter(Boolean).slice(0, 2).map(w => w[0]).join('').toUpperCase();
                return `<span class="absolute inset-0 flex items-center justify-center font-bold text-white/90 ${size}" style="background: radial-gradient(circle at 1px 1px, rgba(255,255,255,0.16) 1px, transparent 0) 0 0 / 14px 14px, linear-gradient(135deg, #a21caf, #0c0715)">${esc(mono)}</span>`;
            }

            function priceChip(a) {
                return a.price_credits === 0
                    ? '<span class="px-2 py-0.5 rounded-md bg-emerald-500/15 text-emerald-300 text-[11px] font-semibold">Free</span>'
                    : `<span class="px-2 py-0.5 rounded-md bg-white/[0.08] text-zinc-50 text-[11px] font-semibold">${priceText(a.price_credits)}</span>`;
            }

            function signal(a) {
                return a.rating_count > 0
                    ? `★ ${a.rating_avg.toFixed(1)} (${a.rating_count})`
                    : `${a.downloads.toLocaleString()} player${a.downloads === 1 ? '' : 's'}`;
            }

            // Portrait-ish card for shelves and the grid.
            function card(a, i) {
                return `<a href="${href(a)}" class="group snap-start flex flex-col gap-2.5 min-w-0" style="animation: gsFade 0.25s ease both; animation-delay:${Math.min(i, 30) * 15}ms">
                    <span class="relative block aspect-[4/5] rounded-2xl overflow-hidden bg-zinc-900 ring-1 ring-inset ring-white/[0.06]">
                        ${art(a, 'text-4xl')}
                        ${a.featured ? '<span class="absolute top-2 left-2 inline-flex items-center gap-1 px-2 py-0.5 rounded-md bg-black/60 backdrop-blur text-amber-300 text-[10.5px] font-semibold"><i class="ph ph-star-fill"></i>Featured</span>' : ''}
                        <span class="absolute bottom-2 right-2">${priceChip(a)}</span>
                    </span>
                    <span class="min-w-0">
                        <span class="block text-sm sm:text-[15px] font-semibold text-zinc-50 truncate group-hover:text-fuchsia-300 transition-colors">${esc(a.name)}</span>
                        <span class="block mt-0.5 text-xs text-zinc-400 truncate">${esc(a.creator_name)} · ${signal(a)}</span>
                    </span>
                </a>`;
            }

            // Wide card for the Featured shelf: art on top, blurb below.
            function wideCard(a, i) {
                return `<a href="${href(a)}" class="group snap-start flex flex-col rounded-2xl overflow-hidden border border-white/[0.08] bg-white/[0.02] hover:border-fuchsia-500/40 transition-colors" style="animation: gsFade 0.25s ease both; animation-delay:${i * 30}ms">
                    <span class="relative block aspect-video overflow-hidden bg-zinc-900">${art(a, 'text-5xl')}</span>
                    <span class="p-4 flex flex-col gap-1.5 min-w-0">
                        <span class="flex items-center gap-2 min-w-0"><span class="flex-1 truncate text-base font-semibold text-zinc-50 group-hover:text-fuchsia-300 transition-colors">${esc(a.name)}</span>${priceChip(a)}</span>
                        <span class="text-xs text-zinc-400 line-clamp-2">${esc(a.description)}</span>
                    </span>
                </a>`;
            }

            function fillShelf(id, items, render) {
                const el = document.getElementById(id);
                if (!items.length) { el.classList.add('hidden'); return; }
                el.querySelector('.gs-row').innerHTML = items.map(render).join('');
                el.classList.remove('hidden');
            }

            function fillHero(a) {
                if (!a) return;
                const artEl = document.getElementById('gs-hero-art');
                if (a.thumbnail_url) {
                    artEl.innerHTML = `<img src="${esc(a.thumbnail_url)}" alt="" fetchpriority="high" decoding="async" class="absolute inset-0 w-full h-full object-cover" />`;
                }
                document.getElementById('gs-hero-badge').innerHTML = '<i class="ph ph-star-fill text-sm text-amber-300"></i>FEATURED GAME';
                document.getElementById('gs-hero-title').textContent = a.name;
                document.getElementById('gs-hero-desc').textContent = a.description;
                document.getElementById('gs-hero-actions').innerHTML =
                    `<a href="${href(a)}" class="inline-flex items-center gap-2 h-11 px-5 rounded-xl bg-fuchsia-600 hover:bg-fuchsia-500 text-white text-sm font-semibold transition-colors">
                        <i class="ph ${a.price_credits === 0 ? 'ph-play' : 'ph-shopping-cart'} text-base"></i>${a.price_credits === 0 ? 'Play free' : 'Buy · ' + esc(priceText(a.price_credits))}
                    </a>
                    <span class="text-sm text-zinc-400">by <span class="text-zinc-200">${esc(a.creator_name)}</span> · ${signal(a)}</span>`;
            }

            async function loadShelves() {
                const [featuredSorted, newest, popular] = await Promise.all([
                    fetchGames('&sort=featured'), fetchGames('&sort=newest'), fetchGames('&sort=popular'),
                ]);
                const featured = featuredSorted.filter(a => a.featured);
                fillHero(featured[0]);
                fillShelf('gs-shelf-featured', featured.slice(0, 6), wideCard);
                // The shelves are only worth showing once there is enough to
                // make them differ from the grid below.
                if (newest.length >= 6) {
                    fillShelf('gs-shelf-new', newest.slice(0, 10), card);
                    fillShelf('gs-shelf-popular', popular.filter(a => a.downloads > 0).slice(0, 10), card);
                }
            }

            async function loadGrid() {
                const grid = document.getElementById('gs-grid');
                const q = document.getElementById('gs-search').value.trim();
                const sort = document.getElementById('gs-sort').value;
                let extra = '&sort=' + encodeURIComponent(sort);
                if (q) extra += '&q=' + encodeURIComponent(q);
                if (tab === 'free') extra += '&free=true';
                let games = await fetchGames(extra);
                // The API has a free-only filter but no paid-only one.
                if (tab === 'paid') games = games.filter(a => a.price_credits > 0);
                if (!games.length) {
                    const what = q ? 'No games match that search.' : tab === 'paid' ? 'No games for sale yet.' : tab === 'free' ? 'No free games yet.' : 'No games yet.';
                    grid.innerHTML = `<div class="col-span-full py-16 flex flex-col items-center gap-3 text-center">
                        <i class="ph ph-game-controller text-4xl text-zinc-600"></i>
                        <p class="text-sm text-zinc-400">${what}</p>
                        ${q ? '' : '<a href="/marketplace/upload?category=games" class="text-sm font-semibold text-fuchsia-400 hover:text-fuchsia-300">Be the first to publish one →</a>'}
                    </div>`;
                    return;
                }
                grid.innerHTML = games.map(card).join('');
            }

            function setTab(t) {
                tab = t;
                document.querySelectorAll('.gs-tab').forEach(b => {
                    const on = b.dataset.gsTab === t;
                    b.setAttribute('aria-selected', on ? 'true' : 'false');
                    b.className = 'gs-tab px-3.5 py-1.5 rounded-lg font-medium transition-colors ' + (on ? 'bg-fuchsia-600 text-white' : 'text-zinc-400 hover:text-white');
                });
                const url = new URL(window.location.href);
                if (t === 'all') url.searchParams.delete('filter'); else url.searchParams.set('filter', t);
                history.replaceState(null, '', url);
                loadGrid();
            }

            window.gsSetTab = setTab;
            window.gsLoadGrid = loadGrid;
            window.gsOnSearch = function () { clearTimeout(searchTimer); searchTimer = setTimeout(loadGrid, 250); };

            const initial = new URLSearchParams(window.location.search).get('filter');
            setTab(initial === 'free' || initial === 'paid' ? initial : 'all');
            loadShelves();
            })();
            "#
        </script>
        <style>
            "@keyframes gsFade { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: none; } }
             @media (prefers-reduced-motion: reduce) { #gs-grid a, .gs-row a { animation: none !important; } }
             .gs-row { scrollbar-width: thin; }"
        </style>
    }
}
