use leptos::prelude::*;
use leptos_meta::MetaTags;

use crate::app::App;
use crate::pages::embed::EmbedPreviewPage;
use crate::pages::play::PlayPage;

/// Site-wide structured data (JSON-LD). `{SITE}` is replaced with the runtime
/// site URL and `{VERSION}` with the current docs version. Describes Renzora as a SoftwareApplication (a Bevy editor / game
/// engine), the WebSite (with marketplace search), and the Organization, this
/// helps search engines understand the entity and enables rich results.
const JSON_LD: &str = r#"{"@context":"https://schema.org","@graph":[{"@type":"SoftwareApplication","name":"Renzora","alternateName":"Renzora Engine","applicationCategory":"DeveloperApplication","applicationSubCategory":"Game Engine","operatingSystem":"Windows, macOS, Linux, Web","description":"Renzora is a free, open-source Bevy editor and game engine with a full visual editor for 3D and 2D scenes, Rust scripting, a plugin system, physics and real-time rendering, built in Rust on Bevy.","url":"{SITE}","downloadUrl":"{SITE}","softwareVersion":"{VERSION}","offers":{"@type":"Offer","price":"0","priceCurrency":"USD"},"isAccessibleForFree":true,"license":["https://opensource.org/licenses/MIT","https://www.apache.org/licenses/LICENSE-2.0"],"sameAs":["https://github.com/renzora/engine"]},{"@type":"WebSite","name":"Renzora","url":"{SITE}","potentialAction":{"@type":"SearchAction","target":{"@type":"EntryPoint","urlTemplate":"{SITE}/marketplace?q={search_term_string}"},"query-input":"required name=search_term_string"}},{"@type":"Organization","name":"Renzora","url":"{SITE}","logo":"{SITE}/assets/previews/logo.png","sameAs":["https://github.com/renzora","https://www.youtube.com/@RenzoraGame"]}]}"#;

/// Speculation Rules (Chromium): make internal navigation feel instant by
/// resolving the destination *before* the click.
///   • `prerender` (moderate = hover/pointerdown intent) fully renders the next
///     page in a hidden context; the click becomes a compositor swap, ~0ms.
///     Scoped to read-only routes only.
///   • `prefetch` is the universal fallback; where both rules match a URL the
///     browser upgrades to prerender. Detail routes that count a view via their
///     client JS (`/marketplace/asset/:slug`) are excluded
///     from prerender and only prefetched, prefetch fetches the HTML but does
///     NOT execute page JS, so a hover can't inflate view counts, while a real
///     click still loads from cache (zero network) and counts once.
/// Links can opt out with `data-no-prefetch`; `target="_blank"` and cross-origin
/// links are never speculated. Non-Chromium browsers ignore this block and use
/// the hover-prefetch fallback script instead.
const SPEC_RULES: &str = r#"{"prerender":[{"where":{"and":[{"href_matches":"/*"},{"not":{"href_matches":"/marketplace/asset/*"}},{"not":{"href_matches":"/login"}},{"not":{"href_matches":"/register"}},{"not":{"selector_matches":"[data-no-prefetch]"}},{"not":{"selector_matches":"[target=\"_blank\"]"}}]},"eagerness":"moderate"}],"prefetch":[{"where":{"and":[{"href_matches":"/*"},{"not":{"selector_matches":"[data-no-prefetch]"}},{"not":{"selector_matches":"[target=\"_blank\"]"}}]},"eagerness":"moderate"}]}"#;

/// Extract the `scheme://host[:port]` origin from a URL, or `None` if it has no
/// scheme (used to turn `S3_PUBLIC_URL` into a `preconnect` target).
fn origin_of(url: &str) -> Option<String> {
    let u = url.trim();
    let after = u.find("://")? + 3;
    let end = u[after..].find('/').map(|i| after + i).unwrap_or(u.len());
    let origin = &u[..end];
    (end > after).then(|| origin.to_string())
}

/// The compiled CSS bundles, read once per process and inlined into every SSR
/// `<head>` so the first paint isn't render-blocked on two extra round trips
/// (PSI measured ~420ms on mobile for the external sheets). The CSS is baked
/// into the image at build time and never changes while the server runs; the
/// inlined bytes ride along in the (edge-cached) HTML and are always in sync.
fn read_css(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}
static MAIN_CSS: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| read_css("assets/style/main.css"));
static PHOSPHOR_CSS: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| read_css("assets/style/phosphor.css"));

/// The HTML shell that wraps the entire application for SSR.
#[component]
pub fn Shell() -> impl IntoView {
    // Runtime site URL drives absolute URLs in OG/JSON-LD. Set SITE_URL to the
    // production origin (e.g. https://renzora.com) in the deployment env.
    let site = std::env::var("SITE_URL")
        .unwrap_or_else(|_| "https://renzora.com".into())
        .trim_end_matches('/')
        .to_string();
    let og_image = format!("{site}/assets/previews/og.jpg");
    let json_ld = JSON_LD
        .replace("{SITE}", &site)
        .replace("{VERSION}", &renzora_common::docs::default_version());

    // Marketplace/asset thumbnails come from S3_PUBLIC_URL. When that's a distinct
    // origin, resolve its DNS early. Only a dns-prefetch (not a preconnect): pages
    // without those images — e.g. the docs pages — otherwise open an unused TLS
    // connection, which PSI flags. Emitted only when cross-origin.
    let asset_hint = origin_of(&std::env::var("S3_PUBLIC_URL").unwrap_or_default())
        .filter(|o| *o != site)
        .map(|o| view! { <link rel="dns-prefetch" href=o /> });

    view! {
        <!DOCTYPE html>
        <html lang="en" class="dark">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <link rel="icon" type="image/x-icon" href="/assets/favicon.ico" />

                // Warm the cross-origin asset/CDN connection as early as possible.
                {asset_hint}

                // ── SEO: discoverability + social + structured data ──
                <meta name="keywords" content="Bevy editor, Bevy game engine, Bevy editor download, 2D and 3D Bevy editor, Rust game engine, open source game engine, Renzora, Renzora Engine, Bevy tools, game editor" />
                <meta name="robots" content="index, follow, max-image-preview:large, max-snippet:-1" />
                <meta name="author" content="Renzora" />
                <meta name="theme-color" content="#0b0617" />
                <meta name="twitter:card" content="summary_large_image" />
                <meta name="twitter:title" content="Renzora, Open Source Bevy Editor & Game Engine" />
                <meta name="twitter:description" content="A free, open-source Bevy editor and game engine, built in Rust on Bevy 0.20." />
                <meta name="twitter:image" content=og_image />
                <script type="application/ld+json" inner_html=json_ld></script>

                // CSS inlined into <head> so the first paint isn't render-blocked
                // on external sheets (self-hosted Phosphor icon subset + Tailwind).
                <style inner_html=PHOSPHOR_CSS.as_str()></style>
                <style inner_html=MAIN_CSS.as_str()></style>

                // Instant navigation: prerender/prefetch internal links on hover
                // intent (Chromium via Speculation Rules; others via the fallback
                // below). A click then resolves from local memory, no network.
                <script type="speculationrules" inner_html=SPEC_RULES></script>
                <script>
                    r#"
                    (function(){
                      // Chromium handles hover prefetch/prerender via the
                      // speculationrules block above, don't double up there.
                      if (window.HTMLScriptElement && HTMLScriptElement.supports && HTMLScriptElement.supports('speculationrules')) return;
                      var seen = new Set();
                      function prefetch(href){
                        if (seen.has(href)) return; seen.add(href);
                        var l = document.createElement('link');
                        l.rel = 'prefetch'; l.href = href; document.head.appendChild(l);
                      }
                      function onIntent(e){
                        var a = e.target && e.target.closest && e.target.closest('a[href]');
                        if (!a || a.origin !== location.origin) return;
                        if (a.target === '_blank' || a.hasAttribute('data-no-prefetch')) return;
                        if (a.hash && a.pathname === location.pathname) return; // same-page anchor
                        prefetch(a.href);
                      }
                      ['pointerover','focusin','touchstart'].forEach(function(ev){
                        document.addEventListener(ev, onIntent, { passive: true });
                      });
                    })();
                    "#
                </script>

                // Register the service worker (offline fallback; network-first so
                // it never serves a stale page while online).
                <script>
                    r#"if ('serviceWorker' in navigator) { addEventListener('load', function(){ navigator.serviceWorker.register('/sw.js').catch(function(){}); }); }"#
                </script>

                <style>
                    "body{background:radial-gradient(1200px 620px at 15% -8%,rgba(168,85,247,0.14),transparent 60%),radial-gradient(1000px 520px at 100% 0%,rgba(34,211,238,0.08),transparent 55%),#15102a;background-attachment:fixed;min-height:100vh}

                    /* ── The muted text ramp ──────────────────────────────────
                       Tailwind's zinc 500-700 are picked for a white page. On a
                       near-black one they land around 2-3:1 against the
                       background, under the 4.5:1 body text needs, which is
                       where secondary text stops being quiet and starts being
                       unreadable.

                       Remapped here once rather than at the call sites: there
                       are about 490 of them and they are not 490 mistakes, they
                       are one ramp set too dark. A page asking for
                       `text-zinc-500` is asking for 'quieter than body text',
                       and that intent still holds; only the value it resolves
                       to moves.

                       This block loads after main.css, so it wins on source
                       order at equal specificity. */
                    .text-zinc-500{color:#a8a8b3}
                    .text-zinc-600{color:#94949f}
                    .text-zinc-700{color:#7c7c87}

                    /* Card surfaces and hairlines, lifted for the same reason:
                       a 2% white fill on #09040f was invisible, and the panels
                       it draws were only findable by their contents. */
                    .bg-white\\/\\[0\\.01\\]{background-color:rgba(255,255,255,0.03)}
                    .bg-white\\/\\[0\\.02\\]{background-color:rgba(255,255,255,0.05)}
                    .bg-white\\/\\[0\\.03\\]{background-color:rgba(255,255,255,0.06)}
                    .border-zinc-800\\/50{border-color:rgba(113,113,122,0.35)}

                    html,body{scrollbar-width:thin;scrollbar-color:#3a2d55 #15102a}
                    *{scrollbar-width:thin;scrollbar-color:#3a2d55 #15102a}
                    ::-webkit-scrollbar{width:8px!important;height:8px!important}
                    ::-webkit-scrollbar-track{background:#15102a!important}
                    ::-webkit-scrollbar-thumb{background:#3a2d55!important;border-radius:4px!important}
                    ::-webkit-scrollbar-thumb:hover{background:#4c3c6e!important}
                    ::-webkit-scrollbar-corner{background:#15102a!important}
                    select,select option{background-color:#241a3d!important;color:#fafafa!important}
                    select option:checked{background-color:#33254f!important}
                    select{-webkit-appearance:none;-moz-appearance:none;appearance:none;background-image:url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' viewBox='0 0 24 24' fill='none' stroke='%2371717a' stroke-width='2'%3E%3Cpath d='M6 9l6 6 6-6'/%3E%3C/svg%3E\");background-repeat:no-repeat;background-position:right 8px center;padding-right:28px}

                    /* Site-wide base font size (bumped from the 16px browser default;
                       rem-based Tailwind sizes scale with it). */
                    html{font-size:17px}
                    /* ── App shell layout: top header, full-width content ──
                       There was a fixed 248px sidebar on the right holding the
                       mobile nav and three promo cards. It is gone, so the page
                       is no longer pushed off-centre by a column of promos, and
                       the header can align to the same centred measure as the
                       content beneath it rather than to the window. */
                    :root{--header-h:60px}
                    .app-main{padding-top:var(--header-h);min-height:100vh}
                    #app-header{position:fixed;top:0;left:0;right:0;height:var(--header-h);z-index:62;background:rgba(11,6,23,0.78);backdrop-filter:blur(18px);-webkit-backdrop-filter:blur(18px);border-bottom:1px solid rgba(255,255,255,0.06)}
                    /* Full width, contents included. The bar always spanned the
                       window, but its contents rode a 1600px centred container,
                       so past that width the logo and the account controls drifted
                       inward and left a growing empty margin inside a bar that
                       still reached the edges. The chrome is the window's, not the
                       page's: it belongs at the corners. */
                    .header-inner{width:100%;height:100%;padding:0 1.5rem;display:flex;align-items:center;gap:1rem}
                    @media (min-width:1024px){#sidebar-burger{display:none}}
                    /* Sidebar nav links */
                    .side-link{position:relative;display:flex;align-items:center;gap:.7rem;padding:.55rem .7rem;border-radius:.6rem;font-size:.9rem;color:#a1a1aa;transition:all .15s}
                    .side-link:hover{color:#f4f4f5;background:rgba(255,255,255,0.05)}
                    .side-link.active{color:#fff;background:linear-gradient(90deg,rgba(168,85,247,0.22),rgba(168,85,247,0.06))}
                    .side-link.active::before{content:'';position:absolute;left:-.7rem;top:50%;transform:translateY(-50%);width:3px;height:60%;border-radius:0 3px 3px 0;background:linear-gradient(180deg,#a855f7,#22d3ee)}
                    .side-link.donate{color:#f87171}
                    .side-link.donate:hover{color:#fca5a5;background:rgba(248,113,113,0.08)}
                    .side-link.donate.active{color:#fff;background:linear-gradient(90deg,rgba(248,113,113,0.22),rgba(248,113,113,0.06))}
                    .side-link.donate.active::before{background:linear-gradient(180deg,#f87171,#fb7185)}
                    .top-link{position:relative;display:inline-flex;align-items:center;gap:.4rem;padding:.4rem .7rem;border-radius:.5rem;font-size:.85rem;font-weight:500;color:#a1a1aa;transition:all .15s;white-space:nowrap}
                    .top-link:hover{color:#f4f4f5;background:rgba(255,255,255,0.05)}
                    .top-link.active{color:#fff;background:linear-gradient(180deg,rgba(168,85,247,0.22),rgba(168,85,247,0.06))}
                    .top-link.donate{color:#f87171}
                    .top-link.donate:hover{color:#fca5a5;background:rgba(248,113,113,0.08)}
                    .top-link.donate.active{color:#fff;background:linear-gradient(180deg,rgba(248,113,113,0.22),rgba(248,113,113,0.06))}
                    .menu-item{display:flex;align-items:center;gap:.625rem;width:100%;padding:.375rem .5rem;border-radius:.5rem;font-size:.875rem;line-height:1.25rem;color:#d4d4d8;text-align:left;transition:background-color .15s,color .15s}
                    .menu-item:hover{background:rgba(255,255,255,0.04)}
                    .menu-item.active{background:rgba(168,85,247,0.15);color:#a855f7}
                    .menu-item i{color:#71717a;transition:color .15s}
                    .menu-item.active i{color:#a855f7}
                    .menu-label{margin-bottom:.5rem;padding:0 .5rem;font-size:.6875rem;font-weight:600;text-transform:uppercase;letter-spacing:.08em;color:#71717a}"
                </style>
                <MetaTags />
            </head>
            <body class="text-zinc-50 antialiased">
                <App />
            </body>
        </html>
    }
}

/// Minimal shell for embed pages, no nav, no footer, no app wrapper.
#[component]
pub fn EmbedShell() -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en" class="dark">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <style inner_html=PHOSPHOR_CSS.as_str()></style>
                <style inner_html=MAIN_CSS.as_str()></style>
                <style>
                    "body { margin: 0; padding: 0; background: #060608; overflow: hidden; }
                    * { box-sizing: border-box; }
                    .spinner { width: 24px; height: 24px; border: 2px solid #27272a; border-top-color: #6366f1; border-radius: 50%; animation: spin .6s linear infinite; }
                    @keyframes spin { to { transform: rotate(360deg); } }"
                </style>
            </head>
            <body class="text-zinc-50">
                <EmbedPreviewPage />
            </body>
        </html>
    }
}

/// Shell for the embeddable game player at `/play/:slug`: like `EmbedShell`,
/// nothing but the page, because it is meant to sit inside someone else's.
#[component]
pub fn PlayShell() -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en" class="dark">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="robots" content="noindex" />
                <title>"Play — Renzora"</title>
                <style inner_html=PHOSPHOR_CSS.as_str()></style>
                <style inner_html=MAIN_CSS.as_str()></style>
                <style>
                    "html, body { margin: 0; padding: 0; height: 100%; background: #000; overflow: hidden; }
                    * { box-sizing: border-box; }
                    .spinner { width: 24px; height: 24px; border: 2px solid #27272a; border-top-color: #c026d3; border-radius: 50%; animation: spin .6s linear infinite; }
                    @keyframes spin { to { transform: rotate(360deg); } }"
                </style>
            </head>
            <body class="text-zinc-50">
                <PlayPage />
            </body>
        </html>
    }
}
