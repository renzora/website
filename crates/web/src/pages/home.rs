//! The site root: what Renzora is, shown with the editor's own screens, then
//! what it can do, then the downloads (`download::DownloadSection`).
//!
//! The centrepiece is the editor's workspace bar rebuilt in HTML over real
//! screenshots. Each screenshot (`assets/previews/home-*.webp`) is cropped just
//! below the bar in the app, so the two read as one window and choosing a tab
//! does what it does in the editor. Replacing one means cropping it the same
//! way: 1600x790, starting under the top bar.

use std::sync::LazyLock;

use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};

use super::download::DownloadSection;

/// `/docs/<current version>`, read from the same file the docs server uses, so
/// links here move to a new version with the docs instead of being edited.
static DOCS_BASE: LazyLock<String> = LazyLock::new(|| {
    std::fs::read_to_string("docs/_versions.json")
        .ok()
        .and_then(|raw| {
            let after = raw.split("\"default\"").nth(1)?;
            after.split('"').nth(1).map(|v| format!("/docs/{v}"))
        })
        // Without a version the docs page redirects to the current one itself.
        .unwrap_or_else(|| "/docs".to_string())
});

fn docs(slug: &str) -> String {
    format!("{}/{slug}", *DOCS_BASE)
}

struct Workspace {
    id: &'static str,
    tab: &'static str,
    icon: &'static str,
    alt: &'static str,
    title: &'static str,
    text: &'static str,
    link: &'static str,
    slug: &'static str,
}

const WORKSPACES: &[Workspace] = &[
    Workspace {
        id: "scene",
        tab: "3D scene",
        icon: "ph ph-cube",
        alt: "A street corner cafe open in the editor's 3D viewport, with the hierarchy and inspector beside it",
        title: "Build the world in place",
        text: "Place models, lights and cameras in a live viewport. It is the engine itself running, so the scene looks the same here as it does in the finished game.",
        link: "Tour the editor",
        slug: "getting-started/editor-tour",
    },
    Workspace {
        id: "2d",
        tab: "2D scene",
        icon: "ph ph-grid-four",
        alt: "An isometric pixel-art room in the editor's 2D view with a sofa selected",
        title: "A real 2D view",
        text: "Square, isometric and hexagonal grids, with rulers, guides and snapping. Paint levels from a tileset, or lay sprites out by hand.",
        link: "Read about 2D games",
        slug: "world/2d",
    },
    Workspace {
        id: "particles",
        tab: "Particles",
        icon: "ph ph-fire",
        alt: "A fire effect previewed next to the node graph that drives it",
        title: "Wire up fire, smoke and sparks",
        text: "Build an effect as a graph and watch it play as you connect it. Every copy in your game uses the same file, so one fix improves them all.",
        link: "Read about particles",
        slug: "world/particles",
    },
    Workspace {
        id: "scripting",
        tab: "Scripting",
        icon: "ph ph-code",
        alt: "A Rust script in the code editor, with the crate it spins shown in the viewport",
        title: "Write Rust next to the scene",
        text: "Save a script and the editor compiles it in the background. There is no project to set up and no build command to run.",
        link: "Write your first script",
        slug: "gameplay/rust-scripts",
    },
    Workspace {
        id: "terrain",
        tab: "Terrain",
        icon: "ph ph-mountains",
        alt: "A sculpted hill in the viewport with the terrain tools in the inspector",
        title: "Sculpt the ground",
        text: "Raise hills, erode cliffs, paint ground textures and brush on grass that follows the land when you reshape it later.",
        link: "Read about terrain",
        slug: "world/terrain",
    },
    Workspace {
        id: "ui",
        tab: "Game UI",
        icon: "ph ph-layout",
        alt: "A game's main menu being laid out in the UI workspace",
        title: "Menus and HUDs",
        text: "Lay out health bars, menus and pop-ups as small HTML templates, then bring them to life from a script.",
        link: "Read about game UI",
        slug: "gameplay/game-ui",
    },
    Workspace {
        id: "materials",
        tab: "Materials",
        icon: "ph ph-palette",
        alt: "A material previewed on a sphere beside its node graph",
        title: "Materials as graphs",
        text: "Connect nodes to decide how a surface looks. Change the material once and every object wearing it changes with it.",
        link: "Read about materials",
        slug: "world/materials",
    },
];

/// (name, what it does, docs page)
type Feature = (&'static str, &'static str, &'static str);

struct Group {
    name: &'static str,
    icon: &'static str,
    /// The colour the editor's Add Entity window gives this kind of thing.
    color: &'static str,
    items: &'static [Feature],
}

const FEATURES: &[Group] = &[
    Group {
        name: "Rendering",
        icon: "ph ph-lightbulb",
        color: "#f0b84f",
        items: &[
            ("Ray-traced lighting", "Direct and bounce light in real time, with nothing to bake", "rendering/solari"),
            ("Virtual geometry", "Dense models drawn at the detail each view needs", "rendering/virtual-geometry"),
            ("DLSS", "Upscaling and denoising on NVIDIA cards", "rendering/dlss"),
            ("Planar reflections", "True mirrors, shop windows and still water", "rendering/planar-reflections"),
            ("Volumetric fog", "Light shafts and lamps that glow in the haze", "rendering/volumetric-fog"),
            ("Post-processing", "A camera effect is one shader file you drop on a camera", "extending/post-processing"),
        ],
    },
    Group {
        name: "Worlds",
        icon: "ph ph-mountains",
        color: "#62cf8b",
        items: &[
            ("Sky and weather", "Sun, moon, clouds and fog on one entity", "world/environment"),
            ("Terrain", "Sculpt, erode and paint the ground", "world/terrain"),
            ("Foliage", "Brush on thousands of blades of grass", "world/foliage"),
            ("Large worlds", "Levels load around the camera as it moves", "world/large-worlds"),
            ("Model import", "Drag files in and place them, or block out with shapes", "world/models"),
        ],
    },
    Group {
        name: "2D",
        icon: "ph ph-grid-four",
        color: "#6fa8ff",
        items: &[
            ("2D editor", "Its own camera, rulers, guides and snapping", "world/2d"),
            ("Tilemaps", "Square, isometric and hexagonal grids", "world/tilemaps"),
            ("Sprite animation", "Turn sprite sheets into clips by clicking frames", "animation/sprite-animation"),
        ],
    },
    Group {
        name: "Animation",
        icon: "ph ph-film-strip",
        color: "#f27fb8",
        items: &[
            ("Timeline", "Key bones, lights, cameras or any number on any component", "animation/animating"),
            ("Animator", "State machines and blend trees", "animation/animator"),
            ("Rigging", "Give a model a skeleton or a face rig, then pose it", "animation/rigging"),
        ],
    },
    Group {
        name: "Gameplay",
        icon: "ph ph-game-controller",
        color: "#f28d55",
        items: &[
            ("Rust scripts", "Saved, compiled and running without leaving the editor", "gameplay/rust-scripts"),
            ("Physics", "Built in, for both 3D and 2D", "gameplay/physics"),
            ("Navigation", "Characters find their own way around a level", "gameplay/navigation"),
            ("Input actions", "Keyboard, mouse and gamepad behind named controls", "gameplay/input"),
            ("Game UI", "Menus and HUDs from HTML templates", "gameplay/game-ui"),
            ("Saved games", "Named values and save slots", "gameplay/saving"),
        ],
    },
    Group {
        name: "Sound and effects",
        icon: "ph ph-music-notes",
        color: "#58c8dc",
        items: &[
            ("Audio mixer", "Balance music against effects, in and out of play", "world/audio"),
            ("Particles", "Fire, smoke and magic for 3D and 2D scenes", "world/particles"),
        ],
    },
    Group {
        name: "Multiplayer",
        icon: "ph ph-users",
        color: "#b896ff",
        items: &[
            ("Networking", "One copy is the server and the engine keeps the rest in step", "gameplay/multiplayer"),
        ],
    },
    Group {
        name: "Sharing and shipping",
        icon: "ph ph-package",
        color: "#e3e6ee",
        items: &[
            ("Play mode", "Press F5 to run the real game", "editor/play-mode"),
            ("Export", "Windows, macOS, Linux and the web. Android and iOS are experimental", "shipping/platforms"),
            ("Native plugins", "Ordinary Bevy plugins, shipped as Rust source", "extending/native-plugins"),
            ("Marketplace", "Install models, sounds and plugins from inside the editor", "marketplace/marketplace"),
        ],
    },
];

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <Title text="Renzora: Free Open Source Bevy Editor for 3D & 2D Games" />
        <Meta name="description" content="Renzora is a free, open source Bevy editor and game engine. Build 3D and 2D scenes visually, script them in Rust and export your game. For Windows, macOS and Linux." />
        <Meta property="og:url" content="https://renzora.com/" />
        <Link rel="canonical" href="https://renzora.com/" />
        <Link rel="preload" href="/assets/fonts/archivo-display.woff2" as_="font" crossorigin="anonymous" />
        <HomeStyle />

        <section class="hm-wrap hm-hero">
            <h1 class="hm-display hm-h1">"The Bevy editor for 3D and 2D games"</h1>
            <div class="hm-lead">
                <p>
                    "Renzora is a free, open source visual editor and game engine, built in Rust on Bevy 0.20. Build the scene, script it, press Play, then export it for the people you made it for."
                </p>
                <div class="hm-actions">
                    // Points at the download section until `dlHero` knows the
                    // visitor's system and the release has a build for it.
                    <a id="hero-download" href="#download" class="hm-btn hm-btn-main" onclick="if(this.dataset.asset){dlTrack(this);dlPrompt()}">
                        <i class="ph ph-download-simple"></i><span id="hero-download-label">"Download Renzora"</span>
                    </a>
                    <a href=docs("getting-started/first-scene") class="hm-btn">"Build your first scene"</a>
                </div>
                <p class="hm-fine">
                    <span id="hero-release">"Early alpha"</span>", so expect bugs. "
                    <a href="#download">"All platforms and nightly builds"</a>
                </p>
            </div>
        </section>

        <section class="hm-stage" aria-label="Editor workspaces">
            <div class="hm-window">
                <div class="hm-bar" role="tablist" aria-label="Workspaces">
                    {WORKSPACES.iter().enumerate().map(|(i, w)| view! {
                        <button
                            type="button"
                            role="tab"
                            id=format!("ws-tab-{}", w.id)
                            aria-controls=format!("ws-{}", w.id)
                            aria-selected=if i == 0 { "true" } else { "false" }
                            tabindex=if i == 0 { "0" } else { "-1" }
                            class="hm-tab"
                        >
                            <i class=w.icon aria-hidden="true"></i>{w.tab}
                        </button>
                    }).collect_view()}
                </div>
                {WORKSPACES.iter().enumerate().map(|(i, w)| {
                    let set = |ext: &str| format!(
                        "/assets/previews/home-{0}-640.{ext} 640w, /assets/previews/home-{0}-1024.{ext} 1024w, /assets/previews/home-{0}.{ext} 1600w",
                        w.id
                    );
                    // On a phone the shot is cropped to a taller frame, so it
                    // is drawn wider than the screen.
                    let sizes = "(max-width: 700px) 160vw, (max-width: 1400px) 96vw, 1340px";
                    view! {
                        <div
                            role="tabpanel"
                            id=format!("ws-{}", w.id)
                            aria-labelledby=format!("ws-tab-{}", w.id)
                            hidden=i != 0
                        >
                            <picture>
                                <source type="image/avif" sizes=sizes srcset=set("avif") />
                                <source type="image/webp" sizes=sizes srcset=set("webp") />
                                <img
                                    class="hm-shot"
                                    src=format!("/assets/previews/home-{}-1024.webp", w.id)
                                    alt=w.alt
                                    width="1600"
                                    height="790"
                                    loading=if i == 0 { "eager" } else { "lazy" }
                                    fetchpriority=if i == 0 { "high" } else { "auto" }
                                    decoding="async"
                                />
                            </picture>
                            <div class="hm-caption">
                                <h2>{w.title}</h2>
                                <p>{w.text}</p>
                                <a href=docs(w.slug)>{w.link}</a>
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </section>

        <section id="features" class="hm-wrap hm-section">
            <div class="hm-features-head">
                <div>
                    <h2 class="hm-display hm-h2">"What comes in the box"</h2>
                    <p class="hm-sub">"Each one opens its page in the docs."</p>
                </div>
                <label class="hm-search">
                    <i class="ph ph-magnifying-glass" aria-hidden="true"></i>
                    <input id="feature-search" type="search" placeholder="Search features" aria-label="Search features" autocomplete="off" />
                </label>
            </div>
            <div id="feature-groups" class="hm-groups">
                {FEATURES.iter().map(|g| view! {
                    <div class="hm-group" data-group=g.name style=format!("--c:{}", g.color)>
                        <h3><i class=g.icon aria-hidden="true"></i>{g.name}</h3>
                        <ul>
                            {g.items.iter().map(|(name, text, slug)| view! {
                                <li>
                                    <a href=docs(slug)>
                                        <strong>{*name}</strong>
                                        <span>{*text}</span>
                                    </a>
                                </li>
                            }).collect_view()}
                        </ul>
                    </div>
                }).collect_view()}
            </div>
            <p id="feature-empty" class="hm-empty" role="status" hidden=true>
                "Nothing here matches that. Try a shorter word, or "<a href="/docs">"search the docs"</a>"."
            </p>
        </section>

        <section class="hm-wrap hm-section hm-script">
            <div>
                <h2 class="hm-display hm-h2">"This is a whole script"</h2>
                <p class="hm-sub">
                    "Drop it on a crate and the crate spins. Scripts are plain Rust and Bevy, with the whole game world in reach, so nothing you learn here stops at the edge of the engine."
                </p>
                <p class="hm-links">
                    <a href=docs("gameplay/rust-scripts")>"Learn Rust scripts"</a>
                    <a href=docs("extending/native-plugins")>"Write a plugin"</a>
                </p>
            </div>
            <pre class="hm-code" tabindex="0" aria-label="spin.rs"><code>
                <b>"use"</b>" bevy::prelude::*;\n"
                <b>"use"</b>" renzora::ScriptCtx;\n\n"
                <em>"/// How fast the crate turns, in turns per second.\n"</em>
                <b>"const"</b>" SPEED: "<i>"f32"</i>" = "<u>"0.25"</u>";\n\n"
                <b>"fn"</b>" update(ctx: &"<b>"mut"</b>" "<i>"ScriptCtx"</i>") {\n"
                "    "<b>"let"</b>" dt = ctx.delta();\n"
                "    "<b>"if let"</b>" "<i>"Some"</i>"("<b>"mut"</b>" transform) = ctx.get_mut::<"<i>"Transform"</i>">() {\n"
                "        transform.rotate_y(SPEED * std::f32::consts::TAU * dt);\n"
                "    }\n"
                "}\n\n"
                "renzora::script!(update);"
            </code></pre>
        </section>

        <DownloadSection />

        <section class="hm-wrap hm-section hm-support">
            <picture>
                <source type="image/avif" srcset="/assets/previews/hazel.avif" />
                <img src="/assets/previews/hazel.webp" alt="Hazel, the Renzora mascot" width="112" height="112" loading="lazy" />
            </picture>
            <div>
                <h2>"Renzora is free, and it always will be"</h2>
                <p>"It is built in the open. If it has helped you make something, a donation of any size keeps the engine growing."</p>
            </div>
            <a href="/donate" class="hm-btn"><i class="ph ph-heart"></i>"Support Renzora"</a>
        </section>

        <script>
            r#"
            (function () {
                // Workspace tabs: click, or arrow keys once one has focus.
                var tabs = Array.prototype.slice.call(document.querySelectorAll('.hm-tab'));
                function show(tab, focus) {
                    tabs.forEach(function (t) {
                        var on = t === tab;
                        t.setAttribute('aria-selected', on ? 'true' : 'false');
                        t.tabIndex = on ? 0 : -1;
                        document.getElementById(t.getAttribute('aria-controls')).hidden = !on;
                    });
                    // Scroll the bar only; scrollIntoView would move the page.
                    var bar = tab.parentNode;
                    bar.scrollLeft = tab.offsetLeft - (bar.clientWidth - tab.offsetWidth) / 2;
                    if (focus) tab.focus({ preventScroll: true });
                }
                tabs.forEach(function (tab, i) {
                    tab.addEventListener('click', function () { show(tab, false); });
                    tab.addEventListener('keydown', function (e) {
                        var to = e.key === 'ArrowRight' ? i + 1 : e.key === 'ArrowLeft' ? i - 1
                            : e.key === 'Home' ? 0 : e.key === 'End' ? tabs.length - 1 : null;
                        if (to === null) return;
                        e.preventDefault();
                        show(tabs[(to + tabs.length) % tabs.length], true);
                    });
                });

                // Feature search: every word has to appear in the feature's
                // name, its description or its group's name.
                var input = document.getElementById('feature-search');
                var groups = Array.prototype.slice.call(document.querySelectorAll('.hm-group'));
                function filter() {
                    var words = input.value.toLowerCase().split(/\s+/).filter(Boolean);
                    var any = false;
                    groups.forEach(function (g) {
                        var shown = 0;
                        g.querySelectorAll('li').forEach(function (li) {
                            var text = (g.dataset.group + ' ' + li.textContent).toLowerCase();
                            var hit = words.every(function (w) { return text.indexOf(w) >= 0; });
                            li.hidden = !hit;
                            if (hit) shown++;
                        });
                        g.hidden = !shown;
                        if (shown) any = true;
                    });
                    document.getElementById('feature-empty').hidden = any;
                }
                input.addEventListener('input', filter);
                // A browser restores the field's text on Back without an event.
                if (input.value) filter();
            })();
            "#
        </script>
    }
}

/// The page's own CSS. Scoped by the `hm-` prefix because the stylesheet is
/// shared by every page.
#[component]
fn HomeStyle() -> impl IntoView {
    view! {
        <style>
            r#"
            @font-face{font-family:"Archivo Display";src:url("/assets/fonts/archivo-display.woff2") format("woff2");font-weight:700;font-display:swap}
            .hm-display{font-family:"Archivo Display",-apple-system,"Segoe UI",Roboto,sans-serif;font-weight:700;letter-spacing:-.025em;text-wrap:balance}
            .hm-wrap{max-width:1340px;margin:0 auto;padding-left:1.5rem;padding-right:1.5rem}
            .hm-section{padding-top:7rem}
            .hm-h1{font-size:clamp(2.35rem,5.4vw,4.6rem);line-height:1.02}
            .hm-h2{font-size:clamp(1.7rem,3vw,2.5rem);line-height:1.1}
            .hm-sub{margin-top:.8rem;color:#c3c1cf;line-height:1.6;max-width:34rem}
            .hm-wrap a:focus-visible,.hm-window a:focus-visible,.hm-tab:focus-visible,.hm-code:focus-visible,.hm-copy:focus-visible{outline:2px solid #8fb0ff;outline-offset:2px}

            .hm-hero{display:grid;grid-template-columns:1.25fr 1fr;gap:2rem 4rem;align-items:end;padding-top:4.5rem;padding-bottom:3rem}
            .hm-lead>p:first-child{font-size:1.1rem;line-height:1.6;color:#dcdae6}
            .hm-actions{display:flex;flex-wrap:wrap;gap:.75rem;margin-top:1.5rem}
            .hm-btn{display:inline-flex;align-items:center;justify-content:center;gap:.55rem;padding:.75rem 1.25rem;border-radius:.5rem;font-size:.95rem;font-weight:600;color:#f4f4f5;background:rgba(255,255,255,.08);transition:background .15s;white-space:nowrap}
            .hm-btn:hover{background:rgba(255,255,255,.14)}
            .hm-btn i{font-size:1.15em}
            .hm-btn-main{background:#9333ea;color:#fff}
            .hm-btn-main:hover{background:#a34bf0}
            .hm-fine{margin-top:1rem;font-size:.85rem;color:#a8a8b3}
            .hm-fine a,.hm-empty a,.hm-links a,.hm-caption a{color:#d6b8ff;text-decoration:underline;text-decoration-color:rgba(214,184,255,.4);text-underline-offset:.22em}
            .hm-fine a:hover,.hm-empty a:hover,.hm-links a:hover,.hm-caption a:hover{text-decoration-color:currentColor}

            .hm-stage{max-width:1388px;margin:0 auto;padding:0 1.5rem}
            .hm-window{background:#141721;border:1px solid #2b3040;border-radius:.6rem;overflow:hidden;box-shadow:0 40px 90px -30px rgba(0,0,0,.75)}
            .hm-bar{position:relative;display:flex;gap:.25rem;padding:.4rem;overflow-x:auto;scrollbar-width:none;background:#181c27;border-bottom:1px solid #0d0f16}
            .hm-bar::-webkit-scrollbar{display:none}
            .hm-tab{display:inline-flex;align-items:center;gap:.45rem;padding:.45rem .85rem;border-radius:.35rem;font-size:.88rem;font-weight:500;color:#a9afc0;white-space:nowrap}
            .hm-tab i{font-size:1.05rem}
            .hm-tab:hover{color:#fff;background:#232938}
            .hm-tab[aria-selected=true]{color:#fff;background:#33467c}
            .hm-tab:focus-visible{outline-offset:-2px}
            .hm-shot{width:100%;aspect-ratio:1600/790;object-fit:cover;background:#10131b}
            .hm-caption{display:grid;grid-template-columns:minmax(12rem,1fr) 2.4fr auto;gap:.5rem 2rem;align-items:baseline;padding:1.2rem 1.4rem;border-top:1px solid #2b3040}
            .hm-caption h2{font-weight:650;font-size:1.05rem}
            .hm-caption p{color:#c0c5d3;font-size:.95rem;line-height:1.55;max-width:44rem}
            .hm-caption a{font-size:.92rem;white-space:nowrap}

            .hm-features-head{display:flex;flex-wrap:wrap;align-items:end;justify-content:space-between;gap:1.5rem}
            .hm-search{position:relative;display:block;width:min(100%,22rem)}
            .hm-search i{position:absolute;left:.85rem;top:50%;transform:translateY(-50%);color:#a9afc0}
            .hm-search input{width:100%;padding:.7rem .9rem .7rem 2.4rem;border-radius:.4rem;background:#141721;border:1px solid #363c50;color:#fff;font-size:.95rem}
            .hm-search input::placeholder{color:#a9afc0}
            .hm-search input:focus{outline:2px solid #5b84e6;outline-offset:-1px}
            .hm-groups{columns:3;column-gap:2.5rem;margin-top:2.5rem}
            .hm-group{break-inside:avoid;padding-bottom:2.25rem}
            .hm-group h3{display:flex;align-items:center;gap:.6rem;font-weight:650;font-size:1.05rem;color:var(--c);margin-bottom:.4rem}
            .hm-group h3 i{font-size:1.2rem}
            .hm-group a{display:block;margin:0 -.65rem;padding:.5rem .65rem;border-radius:.4rem}
            .hm-group a:hover{background:rgba(255,255,255,.06)}
            .hm-group strong{display:block;font-weight:600;font-size:.97rem;color:#f4f4f5}
            .hm-group span{display:block;font-size:.88rem;line-height:1.45;color:#b4b2c1}
            .hm-empty{margin-top:2.5rem;color:#c3c1cf}
            .hm-wrap [hidden],.hm-window [hidden]{display:none}

            .hm-script{display:grid;grid-template-columns:1fr 1.35fr;gap:2.5rem 4rem;align-items:center}
            .hm-links{display:flex;flex-wrap:wrap;gap:.5rem 1.5rem;margin-top:1.4rem}
            .hm-code{background:#141721;border:1px solid #2b3040;border-radius:.6rem;padding:1.5rem;overflow-x:auto;font-size:.86rem;line-height:1.7;color:#d5d9e4}
            .hm-code b{font-weight:400;color:#f0736d}
            .hm-code i{font-style:normal;color:#f0b84f}
            .hm-code u{text-decoration:none;color:#7fb2ff}
            .hm-code em{font-style:normal;color:#8d94a8}

            .hm-support{display:grid;grid-template-columns:auto 1fr auto;gap:1.75rem;align-items:center;padding-bottom:6rem}
            .hm-support img{width:6rem;height:6rem;border-radius:.6rem;object-fit:cover}
            .hm-support h2{font-weight:650;font-size:1.25rem}
            .hm-support p{margin-top:.35rem;color:#c3c1cf;line-height:1.6;max-width:38rem}
            .hm-support .ph-heart{color:#fb7185}

            @media (max-width:1050px){
                .hm-groups{columns:2}
                .hm-caption{grid-template-columns:1fr}
            }
            @media (max-width:860px){
                .hm-hero,.hm-script{grid-template-columns:minmax(0,1fr)}
                .hm-hero{padding-top:2.5rem;padding-bottom:2rem;gap:1.25rem}
                .hm-section{padding-top:5rem}
                .hm-support{grid-template-columns:auto 1fr}
                .hm-support .hm-btn{grid-column:1/-1}
            }
            @media (max-width:700px){
                .hm-groups{columns:1}
                .hm-wrap{padding-left:1.1rem;padding-right:1.1rem}
                /* Edge to edge: a phone has no width to spend on a frame. */
                .hm-stage{padding:0}
                .hm-window{border-radius:0;border-left:0;border-right:0}
                .hm-shot{aspect-ratio:5/4;object-position:30% 50%}
                .hm-actions .hm-btn{flex:1 1 auto}
                .hm-code{font-size:.76rem;padding:1.1rem}
                .hm-support img{width:4.5rem;height:4.5rem;align-self:start}
            }
            "#
        </style>
    }
}
