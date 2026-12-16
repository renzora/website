            function parseDate(s) {
                if (!s) return null;
                // The hour can be a single digit (OffsetDateTime's Display
                // writes "9:02:50", not "09:02:50"), so pad it before parsing.
                const iso = s.replace(/^(\d{4}-\d{2}-\d{2})\s+(\d{1,2}):(\d{2}):(\d{2}).*?\s+([+-]\d{2}):(\d{2}).*$/,
                    (_, d, h, mi, sec, oh, om) => `${d}T${h.padStart(2, '0')}:${mi}:${sec}${oh}:${om}`);
                const d = new Date(iso);
                return isNaN(d.getTime()) ? null : d;
            }
            function fmtDate(s) {
                const d = parseDate(s);
                if (!d) return 'Unknown';
                return d.toLocaleDateString('en-US', { month: 'short', day: 'numeric', year: 'numeric' });
            }

            // Prices come from the API in credits (1 credit = $0.10); show dollars.
            // Named apart from rzMoney: this file shares the global scope with the
            // marketplace page's own `const rzMoney`, and a clash would throw.
            function detailMoney(cr) { return ((cr || 0) / 10).toLocaleString('en-US', { style: 'currency', currency: 'USD' }); }

            let galleryItems = [];
            let activeGalleryIndex = 0;

            // Render one listing into `rootEl`.
            //
            // Both surfaces call this: the standalone page at
            // /marketplace/asset/<slug>, and the quick-look overlay on the
            // marketplace grid. It used to read the slug off the URL and write
            // into a hardcoded #asset-detail, which is exactly the coupling that
            // made a second surface impossible. Nothing else changed in the
            // move, so the overlay cannot drift from the page.
            //
            // Deliberately a classic script and not a module: every button this
            // renders uses an inline onclick, which resolves against the global
            // scope, so these declarations have to stay global.
            window.renderAssetDetail = async function(slug, rootEl) {
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                const userCookie = document.cookie.match('(^|;)\\s*user\\s*=\\s*([^;]+)')?.pop();
                let currentUserId = null;
                let myRole = '';
                if (userCookie) { try { const u = JSON.parse(decodeURIComponent(userCookie)); currentUserId = u.id; myRole = u.role; } catch(e) {} }

                const fetchHeaders = token ? { 'Authorization': 'Bearer ' + token } : {};
                // Served from the hover prefetch when the grid warmed this one,
                // which is the whole point of prefetching: the overlay opens on
                // data that is already in hand instead of a spinner.
                const res = await (window.assetDetailPrefetch?.take(slug)
                    ?? fetch('/api/marketplace/detail/' + slug, { headers: fetchHeaders }));
                if (!res.ok) { rootEl.innerHTML = '<p class="text-center text-zinc-500 py-20">Asset not found.</p>'; return; }
                const a = await res.json();
                const isCreator = currentUserId && a.creator && a.creator.id === currentUserId;

                const [revRes, comRes, mediaRes] = await Promise.all([
                    fetch('/api/marketplace/' + a.id + '/reviews'),
                    fetch('/api/marketplace/' + a.id + '/comments'),
                    fetch('/api/marketplace/' + a.id + '/media'),
                ]);

                const reviewsData = revRes.ok ? await revRes.json() : { reviews: [], rating_avg: 0, rating_count: 0 };
                const commentsData = comRes.ok ? await comRes.json() : { comments: [] };
                const mediaData = mediaRes.ok ? await mediaRes.json() : [];

                // Build gallery: thumbnail first, then uploaded media
                // If there's audio + image, merge them into a combined audio-with-artwork item
                galleryItems = [];
                const audioItems = mediaData.filter(m => m.media_type === 'audio');
                const otherItems = mediaData.filter(m => m.media_type !== 'audio');
                const coverImg = a.thumbnail_url || otherItems.find(m => m.media_type === 'image')?.url || '';

                if (audioItems.length > 0 && coverImg) {
                    // Combine: each audio track gets the cover image as background
                    audioItems.forEach(m => galleryItems.push({ type: 'audio', url: m.url, cover: coverImg }));
                    // Add remaining non-audio media
                    otherItems.forEach(m => galleryItems.push({ type: m.media_type, url: m.url, thumb: m.thumbnail_url }));
                } else {
                    if (a.thumbnail_url) galleryItems.push({ type: 'image', url: a.thumbnail_url });
                    mediaData.forEach(m => galleryItems.push({ type: m.media_type, url: m.url, thumb: m.thumbnail_url }));
                }
                if (!galleryItems.length) galleryItems.push({ type: 'placeholder' });

                const ratingAvg = reviewsData.rating_avg || 0;
                const ratingCount = reviewsData.rating_count || 0;
                const fullStars = Math.round(ratingAvg);
                const starsHtml = `<span class="text-amber-400">${'★'.repeat(fullStars)}</span><span class="text-zinc-700">${'☆'.repeat(5 - fullStars)}</span>`;
                const ratingLabel = `${ratingCount > 0 ? ratingAvg.toFixed(1) + ' ' : ''}(${ratingCount})`;

                // Reviews HTML
                let reviewsHtml = '';
                if (reviewsData.reviews?.length) {
                    reviewsHtml = reviewsData.reviews.map(r => {
                        const stars = '★'.repeat(r.rating) + '☆'.repeat(5 - r.rating);
                        return `
                        <div class="p-5 bg-white/[0.02] border border-zinc-800/50 rounded-xl">
                            <div class="flex justify-between items-start mb-2">
                                <div>
                                    <span class="text-amber-400 text-base">${stars}</span>
                                    ${r.title ? `<span class="text-base font-semibold ml-2">${r.title}</span>` : ''}
                                </div>
                                <div class="flex items-center gap-2 text-xs">
                                    <span class="text-accent font-medium">${r.author_name}</span>
                                    <span class="text-zinc-600">${fmtDate(r.created_at)}</span>
                                </div>
                            </div>
                            ${r.content ? `<p class="text-sm text-zinc-400 leading-relaxed">${r.content}</p>` : ''}
                            <div class="flex items-center gap-4 mt-3">
                                ${token ? `<button onclick="markHelpful('${a.id}','${r.id}')" class="text-xs text-zinc-500 hover:text-zinc-300 transition-colors"><i class="ph ph-thumbs-up"></i> Helpful (${r.helpful_count})</button>` : `<span class="text-xs text-zinc-600"><i class="ph ph-thumbs-up"></i> ${r.helpful_count}</span>`}
                                ${token ? `<button onclick="flagReview('${a.id}','${r.id}')" class="text-xs text-zinc-600 hover:text-red-400 transition-colors"><i class="ph ph-flag"></i> Report</button>` : ''}
                            </div>
                        </div>`;
                    }).join('');
                } else {
                    reviewsHtml = '<p class="text-sm text-zinc-600">No reviews yet. Be the first!</p>';
                }

                // Comments HTML
                let commentsHtml = '';
                if (commentsData.comments?.length) {
                    commentsHtml = commentsData.comments.map(c => {
                        const canDelete = currentUserId && (currentUserId === c.author_id || currentUserId === a.creator.id || myRole === 'admin');
                        return `
                        <div class="p-4 bg-white/[0.02] border border-zinc-800/50 rounded-xl">
                            <div class="flex justify-between items-start">
                                <div class="flex items-center gap-2">
                                    <span class="text-sm text-accent font-medium">${c.author_name}</span>
                                    <span class="text-xs text-zinc-600">${fmtDate(c.created_at)}</span>
                                </div>
                                ${canDelete ? `<button onclick="deleteComment('${c.id}','${a.id}')" class="text-xs text-red-400/60 hover:text-red-400 transition-colors"><i class="ph ph-trash"></i></button>` : ''}
                            </div>
                            <p class="text-sm text-zinc-300 mt-2 leading-relaxed">${c.content}</p>
                        </div>`;
                    }).join('');
                } else {
                    commentsHtml = '<p class="text-sm text-zinc-600">No comments yet.</p>';
                }

                // Gallery HTML
                const mainMedia = galleryItems[0];
                const mainPreviewHtml = renderMainPreview(mainMedia);
                const thumbsHtml = galleryItems.length > 1 ? `
                    <div class="flex gap-2 mt-3 overflow-x-auto pb-1" id="gallery-thumbs">
                        ${galleryItems.map((item, i) => {
                            const isVideo = item.type === 'video';
                            const isAudio = item.type === 'audio';
                            const thumbSrc = item.thumb || item.url;
                            return `<button onclick="setGalleryItem(${i})" class="gallery-thumb shrink-0 w-20 h-14 rounded-lg border-2 overflow-hidden relative transition-all ${i === 0 ? 'border-accent' : 'border-zinc-800/50 hover:border-zinc-600'}" data-index="${i}">
                                ${item.type === 'placeholder' ? '<div class="w-full h-full bg-zinc-800 flex items-center justify-center"><i class="ph ph-image text-zinc-600"></i></div>' :
                                  isAudio ? `<div class="w-full h-full bg-zinc-900 flex items-center justify-center"><i class="ph ph-music-note text-xl text-accent"></i></div>` :
                                  isVideo ? `<div class="w-full h-full bg-zinc-900 flex items-center justify-center"><i class="ph ph-play-circle text-xl text-zinc-400"></i></div>` :
                                  `<img src="${thumbSrc}" class="w-full h-full object-cover" />`}
                                ${isVideo ? '<div class="absolute bottom-0.5 right-0.5 bg-black/70 rounded px-1 text-[8px] text-white">VIDEO</div>' : ''}
                                ${isAudio ? '<div class="absolute bottom-0.5 right-0.5 bg-accent/80 rounded px-1 text-[8px] text-white">AUDIO</div>' : ''}
                            </button>`;
                        }).join('')}
                    </div>` : '';

                // Blurred hero background from thumbnail
                const heroImg = a.thumbnail_url || (galleryItems[0]?.type === 'image' ? galleryItems[0].url : '');

                // Inject blurred thumbnail into the background layer
                if (heroImg) {
                    const thumbBg = document.getElementById('asset-thumb-bg');
                    if (thumbBg) {
                        thumbBg.innerHTML = `
                            <div class="absolute inset-0 bg-cover bg-center blur-2xl scale-150 opacity-15" style="background-image:url('${heroImg}')"></div>
                            <div class="absolute inset-0 bg-gradient-to-b from-transparent via-[#060608]/60 to-[#060608]"></div>
                        `;
                    }
                }

                // The listing's facts, over the bottom of the cover (`overlay`)
                // or as a strip under a live preview. One block for what used to
                // be the sidebar's fact table: they describe the picture, and
                // beside it the rail is free for the download. The engine
                // requirement is filled in by fillReleasePicker once the
                // releases arrive, since it belongs to the release shown.
                function coverInfoHtml(overlay, hidden) {
                    const chip = 'px-2.5 py-1 rounded-full text-xs';
                    const tags = (a.tags || []).map(t => `<span class="${chip} bg-accent text-white font-medium">${treeEsc(t)}</span>`).join('');
                    const credit = a.credit_name
                        ? `<span>Credit: ${a.credit_url ? `<a href="${a.credit_url}" target="_blank" class="text-indigo-200 hover:underline">${treeEsc(a.credit_name)}</a>` : treeEsc(a.credit_name)}</span>`
                        : '';
                    const body = `
                        <div class="flex flex-wrap items-center gap-2">
                            <span id="detail-engine-badge" class="hidden"></span>
                            <span class="${chip} bg-zinc-700 text-white font-medium">${treeEsc(a.category)}</span>
                            ${tags}
                        </div>
                        <div class="flex flex-wrap items-center gap-x-5 gap-y-1 text-xs sm:text-[13px] text-zinc-300">
                            <span>${starsHtml} <span class="text-zinc-300">${ratingCount > 0 ? ratingAvg.toFixed(1) + ' (' + ratingCount + ')' : 'No ratings yet'}</span></span>
                            <span>${a.downloads.toLocaleString()} downloads</span>
                            <span>${a.views.toLocaleString()} views</span>
                            <span>${(commentsData.comments?.length || 0).toLocaleString()} comments</span>
                            <span>Published ${fmtDate(a.created_at)}</span>
                            <span>Updated ${fmtDate(a.updated_at)}</span>
                            ${credit}
                        </div>`;
                    if (!overlay) {
                        return `<div class="mt-3 p-4 rounded-xl bg-white/[0.02] border border-zinc-800/50 flex flex-col gap-3">${body}</div>`;
                    }
                    return `<div id="cover-info" class="${hidden ? 'hidden ' : ''}absolute inset-x-0 bottom-0 px-4 sm:px-6 pb-4 sm:pb-5 pt-16 flex flex-col gap-3 pointer-events-none bg-gradient-to-b from-transparent via-[#09090b]/80 to-[#09090b]/95">
                        <div class="flex flex-col gap-3 pointer-events-auto">${body}</div>
                    </div>`;
                }

                const el = rootEl;
                el.innerHTML = `

                    <!-- Hidden in the overlay, which has its own close affordance
                         and is already sitting on the grid this would navigate
                         to. On the standalone page it is the only way back. -->
                    <a href="/marketplace" class="detail-back inline-flex items-center gap-1.5 text-sm text-zinc-500 hover:text-zinc-300 transition-colors mb-6">
                        <i class="ph ph-arrow-left"></i> Back to Marketplace
                    </a>

                    <!-- Preview + Sidebar.
                         The preview is the left column's content, at whatever
                         size the column gives it, and everything that says what
                         the listing IS lives in the right-hand rail beside it.

                         This replaces a header card that sat above the file
                         tree, holding a shrunken cover next to the name. That
                         card kept reading as out of place for a reason worth
                         writing down: the panel around it was a bordered box,
                         the card was a second bordered box inside it, and the
                         cover was a third inside that. Three rounds of the same
                         chrome, wrapping a picture too small to be worth it.

                         A listing is one image and one column of facts. Nothing
                         in that needs a box of its own. -->
                    <div class="flex flex-col lg:flex-row gap-8">
                        <div class="flex-1 min-w-0">
                                <!-- Full width. The earlier cap existed because
                                     the name and the buttons sat underneath, so
                                     a tall image pushed them off the first
                                     screen. They are beside it now, so height
                                     costs nothing and the artwork can be the
                                     size it deserves. -->
                                <div class="w-full">
                            ${(() => {
                                const cat = (a.category || '').toLowerCase();
                                // 3D models are deliberately NOT in this list.
                                // They show their cover image like everything
                                // else: a model's uploaded artwork is framed,
                                // lit and posed by the person who made it, and a
                                // turntable of the raw mesh on a default light
                                // rig is a worse picture of the same thing while
                                // costing a wasm download and a GLB fetch to say
                                // so. The embed widget still offers the live
                                // model view for anyone who wants it.
                                const previewable = ['animations', 'materials & shaders', 'textures & hdris', 'particle effects'];
                                const hasLivePreview = previewable.some(c => cat.includes(c.split(' ')[0]));
                                // The container owns the ratio, and caps it.
                                //
                                // 16:9 across a full-width column is about 600px
                                // tall on a desktop, which put the asset's name,
                                // 16:9 of whatever the column is, with no cap.
                                // The cap was there to stop the image pushing
                                // the name and buttons below the fold, and they
                                // no longer sit underneath it.
                                // The listing's facts lie over the bottom of the cover. They
                // are a sibling of #main-preview, not inside it, because
                // switching the gallery item rewrites that element; and they
                // hide over audio and video, whose controls sit in the same
                // place (see setGalleryItem).
                if (!hasLivePreview) return '<div class="rounded-2xl overflow-hidden border border-zinc-800/50 bg-zinc-900 relative aspect-video w-full">'
                    + '<div class="absolute inset-0 group/preview" id="main-preview">' + mainPreviewHtml + '</div>'
                    + coverInfoHtml(true, mainMedia && (mainMedia.type === 'audio' || mainMedia.type === 'video'))
                    + '</div>' + thumbsHtml;

                                // No 'model' branch: that category returns above,
                                // so it could only ever be dead code here. The
                                // mode itself still exists for the embed widget.
                                let previewMode = 'shader';
                                if (cat.includes('anim')) previewMode = 'animation';
                                else if (cat.includes('material') || cat.includes('shader')) previewMode = 'shader';
                                else if (cat.includes('texture') || cat.includes('hdri')) previewMode = 'texture';
                                else if (cat.includes('particle')) previewMode = 'particle';

                                // Stash preview config for post-render init
                                // Use proxy endpoint to avoid CORS issues with CDN
                                window.__previewConfig = { mode: previewMode, fileUrl: '/api/marketplace/' + a.id + '/preview-file', category: cat };

                                const meshBtns = ['sphere','cube','plane','torus'].map(s =>
                                    '<button onclick="previewSetMesh(this.dataset.mesh)" class="px-2 py-0.5 rounded text-[11px] ' +
                                    (s === 'cube' ? 'bg-accent/20 text-accent' : 'text-zinc-500 hover:text-zinc-300') +
                                    ' transition-colors" data-mesh="' + s + '">' + s[0].toUpperCase() + s.slice(1) + '</button>'
                                ).join('');

                                return '<div class="mt-4" id="live-preview-section">' +
                                    '<div class="flex items-center justify-between mb-2">' +
                                        '<div class="flex items-center gap-2">' +
                                            '<i class="ph ph-play-circle text-accent"></i>' +
                                            '<span class="text-sm font-medium text-zinc-300">Live Preview</span>' +
                                            '<span class="px-1.5 py-0.5 rounded bg-accent/10 border border-accent/20 text-[10px] text-accent font-medium">BETA</span>' +
                                        '</div>' +
                                        '<div class="flex items-center gap-1.5" id="preview-mesh-controls" style="display:' +
                                            (previewMode === 'shader' || previewMode === 'material' ? '' : 'none') + '">' +
                                            '<span class="text-[11px] text-zinc-600 mr-1">Mesh:</span>' +
                                            meshBtns +
                                        '</div>' +
                                    '</div>' +
                                    '<div class="rounded-2xl overflow-hidden border border-zinc-800/50 bg-[#0f0f13] relative w-full" style="aspect-ratio:16/9" id="preview-container">' +
                                        '<canvas id="preview-canvas" class="w-full h-full" style="pointer-events:none"></canvas>' +
                                        '<div id="preview-loading" class="absolute inset-0 flex items-center justify-center bg-[#0f0f13]">' +
                                            '<div class="text-center">' +
                                                '<div class="inline-block animate-spin w-5 h-5 border-2 border-zinc-700 border-t-accent rounded-full mb-2"></div>' +
                                                '<p class="text-xs text-zinc-600">Loading preview engine...</p>' +
                                            '</div>' +
                                        '</div>' +
                                    '</div>' +
                                    '<div id="preview-params" class="mt-2"></div>' +
                                    // A live preview has controls across its
                                    // canvas, so the facts go under it instead.
                                    coverInfoHtml(false, false) +
                                '</div>';
                            })()}
                                </div>

                            <!--
                                The name, the author and the release picker used
                                to sit here beside the cover. They are in the rail
                                now, above the download, because that is where
                                somebody looking at the picture is already
                                looking when they want to know what it is and
                                whether to take it.

                                The description stays out of the page body. Every
                                plugin ships a README, rendered further down, and
                                the description is its first line reworded: the
                                reader met the same sentence twice before reaching
                                anything new. The field is untouched and still
                                edited on the listing page, because it is what the
                                editor's in-app browser and search have to go on,
                                and it is still the page's meta description.
                            -->

                            <!-- Tabs. Files, Docs and Releases are filled in
                                 after render and their tabs stay hidden until
                                 there is something in them; Reviews and
                                 Comments always show. -->
                            <div id="asset-tabs" role="tablist" class="mt-5 flex items-center gap-1 shadow-[inset_0_-1px_0_rgba(39,39,42,0.6)] overflow-x-auto overflow-y-hidden ![scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
                                ${[
                                    ['files', 'ph-folder-simple', 'Files', true],
                                    ['docs', 'ph-book-open', 'Docs', true],
                                    ['releases', 'ph-tag', 'Releases', true],
                                    ['reviews', 'ph-star', 'Reviews <span class="text-zinc-600 font-normal">(' + ratingCount + ')</span>', false],
                                    ['comments', 'ph-chat-circle', 'Comments <span class="text-zinc-600 font-normal">(' + (commentsData.comments?.length || 0) + ')</span>', false],
                                ].map(([key, icon, label, hidden]) => `
                                    <button type="button" role="tab" data-asset-tab="${key}" onclick="selectAssetTab('${key}', true)" class="${hidden ? 'hidden ' : ''}asset-tab shrink-0 px-4 py-2.5 text-sm font-medium border-b-2 border-transparent text-zinc-400 hover:text-zinc-100 transition-colors whitespace-nowrap flex items-center gap-1.5"><i class="ph ${icon}"></i>${label}</button>
                                `).join('')}
                            </div>

                            <div data-asset-panel="files" class="hidden"><div id="asset-tree-section"></div></div>
                            <div data-asset-panel="docs" class="hidden"><div id="asset-readme-section"></div></div>
                            <div data-asset-panel="releases" class="hidden"><div id="asset-releases-section"></div></div>

                            <!-- Reviews -->
                            <div data-asset-panel="reviews" class="hidden mt-6" id="reviews">
                                <div class="flex items-center justify-between mb-6">
                                    <h2 class="text-lg font-semibold">Reviews</h2>
                                    ${true ? `
                                        <div class="flex items-center gap-2">
                                            <span class="text-lg">${starsHtml}</span>
                                            <span class="text-sm text-zinc-400">${ratingCount > 0 ? ratingAvg.toFixed(1) + ' out of 5' : 'No ratings yet'}</span>
                                            <span class="text-sm text-zinc-600">(${ratingCount})</span>
                                        </div>
                                    ` : ''}
                                </div>
                                <div class="space-y-3 mb-6">${reviewsHtml}</div>

                                ${(token && !isCreator && (a.owned || a.price_credits === 0)) ? `
                                    <div class="p-6 bg-white/[0.02] border border-zinc-800/50 rounded-xl">
                                        <h3 class="text-base font-semibold mb-4">Write a Review</h3>
                                        <div class="flex items-center gap-2 mb-4" id="star-picker">
                                            ${[1,2,3,4,5].map(i => `<button onclick="setRating(${i})" class="text-4xl text-zinc-600 hover:text-amber-400 hover:scale-110 transition-all cursor-pointer" id="star-${i}">★</button>`).join('')}
                                            <span class="text-sm text-zinc-500 ml-3" id="rating-label">Select a rating</span>
                                        </div>
                                        <input type="text" id="review-title" placeholder="Review title (optional)" maxlength="128" class="w-full px-4 py-3 bg-white/[0.02] border border-zinc-800/50 rounded-xl text-sm text-zinc-50 outline-none focus:border-accent/50 mb-3" />
                                        <textarea id="review-content" rows="4" placeholder="Share your experience..." class="w-full px-4 py-3 bg-white/[0.02] border border-zinc-800/50 rounded-xl text-sm text-zinc-50 outline-none focus:border-accent/50 resize-y mb-3"></textarea>
                                        <button onclick="submitReview('${a.id}')" class="px-5 py-2.5 rounded-xl text-sm font-medium bg-accent text-white hover:bg-accent-hover transition-all hover:shadow-[0_0_20px_rgba(99,102,241,0.2)]">Submit Review</button>
                                    </div>
                                ` : (!token ? `<p class="text-sm text-zinc-600"><a href="/login" class="text-accent">Sign in</a>${a.price_credits === 0 ? '' : ' and purchase'} to review.</p>` : '')}
                            </div>

                            <!-- Comments -->
                            <div data-asset-panel="comments" class="hidden mt-6" id="comments">
                                <div class="space-y-3 mb-6">${commentsHtml}</div>
                                ${(token && (a.owned || isCreator || a.price_credits === 0)) ? `
                                    <div class="flex gap-3">
                                        <textarea id="comment-input" rows="2" placeholder="Leave a comment..." class="flex-1 px-4 py-3 bg-white/[0.02] border border-zinc-800/50 rounded-xl text-sm text-zinc-50 outline-none focus:border-accent/50 resize-y"></textarea>
                                        <button onclick="postComment('${a.id}')" class="px-5 py-2.5 rounded-xl text-sm font-medium bg-accent text-white hover:bg-accent-hover transition-all self-end">Post</button>
                                    </div>
                                ` : (!token ? `<p class="text-sm text-zinc-600"><a href="/login" class="text-accent">Sign in</a>${a.price_credits === 0 ? '' : ' and purchase'} to comment.</p>` : (!a.owned && !isCreator ? '<p class="text-sm text-zinc-600">Purchase this asset to leave a comment.</p>' : ''))}
                            </div>
                        </div>

                        <!-- Sidebar -->
                        <div class="w-full lg:w-80 shrink-0">
                            <div class="bg-white/[0.02] border border-zinc-800/50 rounded-2xl p-6 sticky top-20">

                                <!-- Identity, at the top of the rail and above
                                     the action. Reading order is the point: what
                                     is this, who made it, which release am I
                                     looking at, do I want it. -->
                                <a href="/shop/${a.creator.username}" class="inline-flex items-center gap-2 text-sm font-medium text-accent hover:text-accent-hover transition-colors">
                                    <div class="w-6 h-6 rounded-full bg-accent/10 flex items-center justify-center shrink-0"><i class="ph ph-user text-xs text-accent"></i></div>
                                    <span class="truncate">${a.creator.username}</span>
                                </a>

                                <h1 class="mt-2 text-2xl font-bold leading-tight break-words">${a.name}</h1>

                                ${a.playable ? `
                                    <!-- A game with a web build: play it here, or
                                         embed the player on another site. -->
                                    <div class="mt-5 flex gap-2">
                                        ${(isCreator || a.owned || a.price_credits === 0) ? `
                                            <a href="/play/${a.slug}" target="_blank" rel="noopener" class="flex-1 px-4 py-3 rounded-xl text-sm font-semibold bg-fuchsia-600 text-white hover:bg-fuchsia-500 transition-colors flex items-center justify-center gap-2"><i class="ph ph-play-fill text-lg"></i>Play in browser</a>
                                        ` : `
                                            <span class="flex-1 px-4 py-3 rounded-xl text-sm font-medium bg-white/[0.03] border border-zinc-800/50 text-zinc-400 flex items-center justify-center gap-2"><i class="ph ph-game-controller text-lg"></i>Playable in browser after purchase</span>
                                        `}
                                        <button type="button" onclick="toggleEmbedCode()" title="Embed this game on your site" class="px-3.5 py-3 rounded-xl text-sm font-medium bg-white/[0.03] border border-zinc-800/50 text-zinc-300 hover:border-zinc-600 hover:text-white transition-colors flex items-center gap-1.5"><i class="ph ph-code text-lg"></i>Embed</button>
                                    </div>
                                    <div id="embed-code-box" class="hidden mt-2">
                                        <textarea id="embed-code" readonly rows="3" onclick="this.select()" class="w-full px-3 py-2 bg-black/30 border border-zinc-800/60 rounded-lg text-[11px] font-mono text-zinc-300 outline-none resize-none">&lt;iframe src="${location.origin}/play/${a.slug}" width="960" height="600" allow="fullscreen; gamepad; autoplay" allowfullscreen style="border:0;max-width:100%"&gt;&lt;/iframe&gt;</textarea>
                                        <button type="button" onclick="copyEmbedCode(this)" class="mt-1 text-xs text-accent hover:underline"><i class="ph ph-copy"></i> Copy</button>
                                        ${a.price_credits > 0 ? '<p class="mt-1 text-[11px] text-zinc-500">Visitors who have not bought it see a link to buy it here.</p>' : ''}
                                    </div>
                                ` : ''}
                                ${(isCreator && a.show_source === false) ? `
                                    <p class="mt-4 text-xs text-zinc-500 flex items-start gap-1.5"><i class="ph ph-eye-slash mt-0.5"></i><span>Your files are hidden on the marketplace; only the README shows. Change it in <a href="/marketplace/asset/${a.slug}/edit" class="text-accent hover:underline">Edit</a>.</span></p>
                                ` : ''}

                                <!-- Download: which release, then (for a plugin
                                     with prebuilt binaries) which platform and
                                     engine build, then the button. The version is
                                     the first choice because it decides the rest:
                                     it reloads the page at that release, so the
                                     README, files and engine requirement on the
                                     cover follow it too. -->
                                <div class="mt-5 pt-5 border-t border-zinc-800/50">
                                    <p class="text-[15px] font-semibold">Download</p>
                                    <label for="detail-release-select" class="block mt-3 mb-1.5 text-xs text-zinc-400">Version</label>
                                    <select id="detail-release-select" onchange="goToRelease(this.value)"
                                        class="w-full px-3 py-2 bg-white/[0.05] border border-zinc-700/60 rounded-lg text-zinc-100 text-sm outline-none focus:border-accent/50 transition-all">
                                        <option value="">v${a.version}</option>
                                    </select>

                                    <!-- Platform, architecture, engine build and
                                         "Download plugin", filled by loadPrebuilts
                                         for a plugin that has binaries. -->
                                    <div id="asset-prebuilts"></div>
                                </div>

                                ${(isCreator || a.owned || a.price_credits === 0) ? `
                                    <button id="detail-source-download" onclick="openOrDownload(this, '${a.slug}', () => downloadAsset('${a.id}'))" class="w-full mt-4 px-4 py-3 rounded-xl text-sm font-semibold bg-green-600 text-white hover:bg-green-500 transition-all hover:shadow-[0_0_20px_rgba(22,163,74,0.2)] flex items-center justify-center gap-2"><i class="ph ph-download-simple text-lg"></i>Download</button>
                                    ${isCreator ? `
                                        <p class="text-xs text-zinc-500 text-center mt-2">This is your asset</p>
                                    ` : a.owned ? `
                                        <a href="/library" class="w-full mt-2 px-4 py-2.5 rounded-xl text-sm font-medium bg-white/[0.03] border border-zinc-800/50 text-zinc-300 hover:border-zinc-600 hover:text-white transition-all flex items-center justify-center gap-2"><i class="ph ph-books text-lg"></i>Show in Library</a>
                                        <p class="text-xs text-green-400 text-center mt-2"><i class="ph ph-check-circle"></i> You own this asset</p>
                                    ` : `
                                        <p class="text-xs text-zinc-500 text-center mt-2">Free ${token ? '' : '&middot; no account needed'}</p>
                                    `}
                                ` : token ? `
                                    <div class="mt-4 flex gap-2">
                                        <input type="text" id="promo-input" placeholder="Promo code" maxlength="32" class="flex-1 px-3 py-2.5 bg-white/[0.02] border border-zinc-800/50 rounded-xl text-xs text-zinc-50 outline-none focus:border-accent/50 uppercase" />
                                    </div>
                                    <button onclick="purchaseAsset('${a.id}')" class="w-full mt-2 px-4 py-3 rounded-xl text-sm font-semibold bg-accent text-white hover:bg-accent-hover transition-all hover:shadow-[0_0_20px_rgba(99,102,241,0.2)] flex items-center justify-center gap-2"><i class="ph ph-shopping-cart text-lg"></i>Buy for ${detailMoney(a.price_credits)}</button>
                                    <p class="text-xs text-zinc-500 text-center mt-2">Paid from your <a href="/wallet" class="text-accent hover:underline">balance</a></p>
                                ` : `
                                    <a href="/login" class="block w-full mt-4 px-4 py-3 rounded-xl text-sm font-semibold bg-accent text-white hover:bg-accent-hover transition-all text-center">Sign in to purchase</a>
                                `}

                                <!-- Asset Files List -->
                                <div id="asset-files-list" class="mt-4"></div>

                                ${isCreator ? `
                                <!-- The owner's tools, under the action rather
                                     than beside the title: things one person can
                                     do do not belong in the first line everybody
                                     reads.

                                     One row. "Edit" rather than "Edit listing"
                                     is what buys the space for it, and the page
                                     it opens says what it covers. -->
                                <div class="mt-5 pt-5 border-t border-zinc-800/50 flex items-center gap-2">
                                    <a href="/marketplace/asset/${a.slug}/releases/new" class="flex-1 px-3 py-2 rounded-xl text-sm font-medium bg-accent/15 border border-accent/40 text-accent hover:bg-accent/25 transition-colors flex items-center justify-center gap-1.5 whitespace-nowrap"><i class="ph ph-rocket-launch"></i>New release</a>
                                    <a href="/marketplace/asset/${a.slug}/edit" class="px-3 py-2 rounded-xl text-sm font-medium bg-white/[0.05] border border-zinc-700/60 text-zinc-200 hover:border-zinc-500 hover:text-white transition-colors flex items-center justify-center gap-1.5 whitespace-nowrap" title="Edit the listing and its releases"><i class="ph ph-pencil-simple"></i>Edit</a>
                                    <button onclick="deleteAsset('${a.id}')" aria-label="Delete this listing" title="Delete this listing" class="px-2.5 py-2 rounded-xl text-red-400 hover:text-red-300 hover:bg-red-950/30 border border-transparent hover:border-red-900/50 transition-colors shrink-0"><i class="ph ph-trash"></i></button>
                                </div>` : ''}

                                <!-- The fact table that stood here (rating,
                                     downloads, category, tags, dates) is on the
                                     cover now (coverInfoHtml): it describes the
                                     picture, and the rail is left to the download.

                                     Activity over time, the history of the views
                                     and downloads shown on the cover. Mounted
                                     once this HTML is in the DOM (see below). -->
                                <div id="asset-activity" class="relative mt-6 pt-6 border-t border-zinc-800/50"></div>

                                <!-- Rate this asset -->
                                ${token && !isCreator ? `
                                <div class="mt-6 pt-6 border-t border-zinc-800/50">
                                    <p class="text-xs text-zinc-500 mb-2">Rate this asset</p>
                                    <div class="flex gap-1" id="rate-stars">
                                        ${[1,2,3,4,5].map(n => `<button onclick="rateAsset('${a.id}',${n})" class="rate-star text-2xl text-zinc-700 hover:text-amber-400 transition-colors cursor-pointer" data-n="${n}" onmouseenter="hoverStar(${n})" onmouseleave="resetStars()">☆</button>`).join('')}
                                    </div>
                                </div>` : ''}

                                <div class="mt-6 pt-6 border-t border-zinc-800/50">
                                    <a href="/shop/${a.creator.username}" class="flex items-center gap-3 group">
                                        <div class="w-10 h-10 rounded-full bg-accent/10 flex items-center justify-center">
                                            <i class="ph ph-user text-accent"></i>
                                        </div>
                                        <div>
                                            <div class="text-sm font-medium group-hover:text-accent transition-colors">${a.creator.username}</div>
                                            <div class="text-xs text-zinc-600">${a.creator.role}</div>
                                        </div>
                                    </a>
                                </div>

                                <!-- Share & Embed -->
                                <div class="mt-6 pt-6 border-t border-zinc-800/50">
                                    <p class="text-xs text-zinc-500 mb-3">Share</p>
                                    <div class="flex gap-2 mb-3">
                                        <a href="https://twitter.com/intent/tweet?text=${encodeURIComponent(a.name + ' on Renzora')}&url=${encodeURIComponent('https://renzora.com/marketplace/asset/' + a.slug)}" target="_blank" class="flex-1 px-3 py-2 rounded-lg bg-white/[0.03] border border-zinc-800/50 text-xs text-zinc-400 hover:text-white hover:border-zinc-600 transition-all flex items-center justify-center gap-1.5"><i class="ph ph-x-logo"></i>Post</a>
                                        <a href="https://www.reddit.com/submit?url=${encodeURIComponent('https://renzora.com/marketplace/asset/' + a.slug)}&title=${encodeURIComponent(a.name)}" target="_blank" class="flex-1 px-3 py-2 rounded-lg bg-white/[0.03] border border-zinc-800/50 text-xs text-zinc-400 hover:text-white hover:border-zinc-600 transition-all flex items-center justify-center gap-1.5"><i class="ph ph-reddit-logo"></i>Reddit</a>
                                        <button onclick="navigator.clipboard.writeText('https://renzora.com/marketplace/asset/${a.slug}');this.textContent='Copied!';setTimeout(()=>this.innerHTML='<i class=\\'ph ph-link\\'></i>Link',1500)" class="flex-1 px-3 py-2 rounded-lg bg-white/[0.03] border border-zinc-800/50 text-xs text-zinc-400 hover:text-white hover:border-zinc-600 transition-all flex items-center justify-center gap-1.5"><i class="ph ph-link"></i>Link</button>
                                    </div>
                                    <button onclick="toggleEmbed()" class="w-full px-3 py-2 rounded-lg bg-white/[0.03] border border-zinc-800/50 text-xs text-zinc-400 hover:text-white hover:border-zinc-600 transition-all flex items-center justify-center gap-1.5"><i class="ph ph-code"></i>Embed Preview</button>
                                    <div id="embed-code" class="hidden mt-2">
                                        <textarea readonly onclick="this.select()" class="w-full px-3 py-2 bg-zinc-900 border border-zinc-800 rounded-lg text-[10px] text-zinc-400 font-mono resize-none h-16">&lt;iframe src="https://renzora.com/embed/preview/${a.slug}" width="640" height="360" frameborder="0" allowfullscreen&gt;&lt;/iframe&gt;</textarea>
                                    </div>
                                </div>

                                </div>
                            </div>
                        </div>
                    </div>
                `;

                // `?tab=` (library "Review" links, new-release notifications)
                // picks the tab and scrolls to it. Without one, Files shows
                // first; if the listing turns out to have no files, the first
                // tab that does have content takes over once the loaders finish.
                const requestedTab = new URLSearchParams(window.location.search).get('tab');
                assetTabChosen = false;
                selectAssetTab(ASSET_TABS.includes(requestedTab) ? requestedTab : 'files', false);
                if (ASSET_TABS.includes(requestedTab)) {
                    document.getElementById('asset-tabs')?.scrollIntoView({ behavior: 'smooth' });
                }

                // Initialize live preview if section exists
                if (window.__previewConfig && document.getElementById('live-preview-section')) {
                    initLivePreview(window.__previewConfig);
                }

                // Fetch and render asset files list
                loadAssetFiles(a.id, a.owned || isCreator || a.price_credits === 0);
                if (a.category === 'plugins' || a.category === 'plugin') {
                    loadPrebuilts(a.id, a.owned || isCreator || a.price_credits === 0, a.version, a.slug);
                }

                // Repository view: file tree, rendered README, release history
                Promise.allSettled([loadAssetTree(a), loadAssetReleases(a, isCreator)]).then(() => {
                    if (ASSET_TABS.includes(requestedTab) && !assetTabButton(requestedTab)?.classList.contains('hidden')) return;
                    // Asked-for tab (or the Files default) never got content:
                    // hand over to the first one that did, unless the visitor
                    // has already picked one themselves.
                    if (assetTabChosen) return;
                    const first = ASSET_TABS.find(t => !assetTabButton(t)?.classList.contains('hidden'));
                    if (first && first !== assetTabActive) selectAssetTab(first, false);
                });

                // Activity over time. Public, like the totals above it: the same
                // numbers, told as a history instead of as two running counts.
                window.renzoraStatsChart?.mount({
                    el: document.getElementById('asset-activity'),
                    title: 'Activity',
                    compact: true,
                    endpoint: (range) => '/api/marketplace/' + a.id + '/stats?range=' + range,
                });
            };


            // ── Tabs ──────────────────────────────────────────────────────
            // Files, Docs (the README), Releases, Reviews and Comments share
            // one strip under the preview, one panel showing at a time.
            const ASSET_TABS = ['files', 'docs', 'releases', 'reviews', 'comments'];
            let assetTabActive = null;
            let assetTabChosen = false; // the visitor clicked a tab

            function assetTabButton(key) {
                return document.querySelector('[data-asset-tab="' + key + '"]');
            }

            // A loader calls this once its panel has something in it.
            function showAssetTab(key) {
                assetTabButton(key)?.classList.remove('hidden');
            }

            function selectAssetTab(key, byVisitor) {
                if (byVisitor) assetTabChosen = true;
                assetTabActive = key;
                document.querySelectorAll('[data-asset-tab]').forEach(b => {
                    const on = b.dataset.assetTab === key;
                    b.setAttribute('aria-selected', on ? 'true' : 'false');
                    b.classList.toggle('border-accent', on);
                    b.classList.toggle('text-zinc-50', on);
                    b.classList.toggle('border-transparent', !on);
                    b.classList.toggle('text-zinc-400', !on);
                });
                document.querySelectorAll('[data-asset-panel]').forEach(p =>
                    p.classList.toggle('hidden', p.dataset.assetPanel !== key));
                // Keep the choice in the address so it survives a reload and
                // can be shared, without adding a history entry per click.
                if (byVisitor) {
                    const url = new URL(window.location.href);
                    url.searchParams.set('tab', key);
                    history.replaceState(history.state, '', url);
                }
            }
            window.selectAssetTab = selectAssetTab;

            // ── Repository view ───────────────────────────────────────────
            // The asset page doubles as a repo landing: the root of the file
            // tree, then the README rendered underneath it, then the release
            // history. The tree is public; contents are gated by the API.

            function treeEsc(s) {
                return String(s ?? '').replace(/[&<>"']/g, c =>
                    ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
            }

            function treeIcon(e) {
                if (e.kind === 'dir') return 'ph-folder-simple text-accent';
                if (e.is_doc) return 'ph-book-open text-cyan-400';
                if (e.mime_type.startsWith('image/')) return 'ph-image text-purple-400';
                if (e.mime_type.startsWith('audio/')) return 'ph-music-note text-pink-400';
                if (e.mime_type.startsWith('video/')) return 'ph-video text-pink-400';
                if (/\.(lua|rhai|rs|js|ts|py|wgsl|wesl|glsl|json|toml|ron|ya?ml)$/i.test(e.name))
                    return 'ph-file-code text-zinc-500';
                return 'ph-file text-zinc-600';
            }

            async function loadAssetTree(a) {
                const treeEl = document.getElementById('asset-tree-section');
                const readmeEl = document.getElementById('asset-readme-section');
                if (!treeEl) return;

                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                const headers = token ? { 'Authorization': 'Bearer ' + token } : {};

                // The tree and the README belong to a RELEASE, not to the
                // listing. Without this the picker changed the version shown at
                // the top while the files and the README underneath stayed on
                // whatever the default release was, which is worse than not
                // offering the choice: the page claimed to be showing one
                // version and was showing another's contents.
                const rel = new URLSearchParams(window.location.search).get('release');
                const q = rel ? '?release=' + encodeURIComponent(rel) : '';
                // Carried onto the links out of here too, so following one from
                // an older release does not silently land on the newest.
                const fq = rel ? '?release=' + encodeURIComponent(rel) : '';

                const res = await fetch('/api/marketplace/' + a.id + '/tree' + q, { headers });
                if (!res.ok) return; // no browsable files (legacy single-URL asset)
                const tree = await res.json();

                const entries = tree.entries || [];
                const root = entries.filter(e => !e.path.includes('/'));
                const fileCount = entries.filter(e => e.kind === 'file').length;

                if (root.length) {
                    // Only the first handful, with a link through to the full
                    // browser — the asset page shouldn't become a file manager.
                    const shown = root.slice(0, 12);
                    const rows = shown.map(e => `
                        <a href="/marketplace/asset/${a.slug}/files/${encodeURI(e.path)}${fq}" class="flex items-center gap-2.5 px-4 py-2 hover:bg-white/[0.02] transition-colors border-b border-zinc-800/50 last:border-0 group">
                            <i class="ph ${treeIcon(e)}"></i>
                            <span class="flex-1 text-sm text-zinc-300 group-hover:text-accent transition-colors truncate">${treeEsc(e.name)}</span>
                            ${e.is_doc ? '<span class="px-1.5 py-0.5 rounded bg-cyan-500/10 border border-cyan-500/20 text-[10px] text-cyan-400">docs</span>' : ''}
                            ${(!tree.has_access && e.kind === 'file' && !e.is_doc) ? '<i class="ph ph-lock-simple text-xs text-zinc-600" title="Purchase to view"></i>' : ''}
                            <span class="text-xs text-zinc-600 tabular-nums w-16 text-right">${e.kind === 'dir' ? '' : fmtFileSize(e.size)}</span>
                        </a>`).join('');

                    const more = root.length > shown.length
                        ? `<a href="/marketplace/asset/${a.slug}/files${fq}" class="block px-4 py-2 text-xs text-accent hover:underline border-t border-zinc-800/50">${root.length - shown.length} more…</a>`
                        : '';

                    showAssetTab('files');
                    treeEl.innerHTML = `
                        <div class="mt-6">
                            <div class="flex items-center justify-between mb-4">
                                <h2 class="text-lg font-semibold">Files</h2>
                                <a href="/marketplace/asset/${a.slug}/files${fq}" class="text-xs text-accent hover:underline flex items-center gap-1">
                                    Browse all ${fileCount} files <i class="ph ph-arrow-right"></i>
                                </a>
                            </div>
                            <div class="border border-zinc-800/50 rounded-2xl overflow-hidden bg-white/[0.01]">
                                <div class="flex items-center gap-2 px-4 py-2 border-b border-zinc-800/50 bg-white/[0.02]">
                                    <i class="ph ph-tag text-zinc-600 text-xs"></i>
                                    <span class="text-[11px] text-zinc-500">v${treeEsc(tree.release.version)} · ${fmtFileSize(tree.release.total_size)}</span>
                                </div>
                                ${rows}${more}
                            </div>
                        </div>`;
                }

                if (tree.readme && readmeEl) {
                    showAssetTab('docs');
                    readmeEl.innerHTML = `
                        <div class="mt-6">
                            <div class="border border-zinc-800/50 rounded-2xl overflow-hidden bg-white/[0.01]">
                                <div class="flex items-center gap-2 px-4 py-2.5 border-b border-zinc-800/50 bg-white/[0.02]">
                                    <i class="ph ph-book-open text-cyan-400"></i>
                                    <span class="text-xs font-medium text-zinc-300">${treeEsc(tree.readme.path)}</span>
                                    <span class="flex-1"></span>
                                    <a href="/marketplace/asset/${a.slug}/files/${encodeURI(tree.readme.path)}${fq}" class="text-[11px] text-zinc-500 hover:text-accent transition-colors">Open</a>
                                </div>
                                <div class="doc-body px-6 py-6">${tree.readme.html}</div>
                            </div>
                        </div>`;

                    // A README image inside a paid asset 403s until you own it;
                    // show that rather than a broken-image icon.
                    readmeEl.querySelectorAll('.doc-body img').forEach(img => {
                        img.addEventListener('error', () => {
                            const note = document.createElement('span');
                            note.className = 'inline-flex items-center gap-1.5 px-3 py-2 my-2 rounded-lg bg-white/[0.02] border border-zinc-800/50 text-xs text-zinc-500';
                            note.innerHTML = '<i class="ph ph-lock-simple"></i>' +
                                (img.alt ? treeEsc(img.alt) + ' — ' : '') + 'image available after purchase';
                            img.replaceWith(note);
                        }, { once: true });
                    });
                }
            }

            async function loadAssetReleases(a, isCreator) {
                const el = document.getElementById('asset-releases-section');
                if (!el) return;

                const res = await fetch('/api/marketplace/' + a.id + '/releases');
                if (!res.ok) return;
                const releases = await res.json();
                if (!releases.length) return;

                const canDownload = a.owned || isCreator || a.price_credits === 0;

                const cards = releases.map(r => `
                    <div class="border border-zinc-800/50 rounded-2xl bg-white/[0.01] p-5">
                        <div class="flex items-center gap-3 flex-wrap">
                            <span class="text-lg font-semibold text-zinc-50">v${treeEsc(r.version)}</span>
                            ${r.is_current ? '<span class="px-2.5 py-1 rounded-full bg-green-500/15 border border-green-500/40 text-xs text-green-300 font-medium">Latest</span>' : ''}
                            ${r.min_engine_version
                                ? `<span class="px-2.5 py-1 rounded-full bg-cyan-500/15 border border-cyan-500/40 text-xs text-cyan-200 font-medium" title="Runs on ${treeEsc(r.min_engine_version)} and newer. Older engines are offered the newest release that still works for them."><i class="ph ph-engine"></i> ${treeEsc(r.min_engine_version)} and newer</span>`
                                : '<span class="px-2.5 py-1 rounded-full bg-white/[0.05] border border-zinc-700/60 text-xs text-zinc-300 font-medium">Any engine</span>'}
                            <span class="text-sm text-zinc-400">${fmtDate(r.created_at)}</span>
                            <span class="flex-1"></span>
                            <a href="/marketplace/asset/${a.slug}/files?release=${encodeURIComponent(r.version)}" class="text-xs text-zinc-500 hover:text-accent transition-colors"><i class="ph ph-folder-open"></i> Files</a>
                            ${canDownload
                                ? `<button onclick="downloadRelease('${a.id}','${treeEsc(r.version)}')" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium bg-white/[0.03] border border-zinc-800/50 text-zinc-300 hover:border-zinc-600 hover:text-white transition-colors"><i class="ph ph-download-simple"></i>Download</button>`
                                : ''}
                        </div>
                        <div class="mt-2 text-xs text-zinc-600">${r.file_count} file${r.file_count === 1 ? '' : 's'} · ${fmtFileSize(r.total_size)}</div>
                        ${r.notes_html ? `<div class="doc-body mt-4 pt-4 border-t border-zinc-800/50 text-sm">${r.notes_html}</div>` : ''}
                    </div>`).join('');

                showAssetTab('releases');
                el.innerHTML = `
                    <div class="mt-6" id="releases">
                        <div class="flex items-center justify-between mb-4">
                            <h2 class="text-lg font-semibold">Releases <span class="text-zinc-600 font-normal">(${releases.length})</span></h2>
                            ${isCreator ? `<a href="/marketplace/asset/${a.slug}/releases/new" class="text-xs text-accent hover:underline flex items-center gap-1"><i class="ph ph-plus"></i> New release</a>` : ''}
                        </div>
                        <div class="space-y-3">${cards}</div>
                    </div>`;

                // The sidebar picker and the header badge describe one release,
                // and both are filled from this same list rather than from a
                // second request, so they can never disagree with the cards.
                fillReleasePicker(releases);
            }

            /// Which release the page is showing, and what engine it needs.
            function fillReleasePicker(releases) {
                const selected = new URLSearchParams(window.location.search).get('release') || '';
                const current = releases.find(r => r.version === selected)
                    || releases.find(r => r.is_current)
                    || releases[0];

                const sel = document.getElementById('detail-release-select');
                if (sel) {
                    sel.innerHTML = releases.map(r =>
                        `<option value="${treeEsc(r.version)}"${r === current ? ' selected' : ''}>v${treeEsc(r.version)}${
                            r.is_current ? ' · latest' : ''
                        }</option>`).join('');
                }

                // One place only: on the cover, first among the facts, for the
                // release the page is showing. Choosing another release reloads
                // the page at it, so this always agrees with the picker.
                const engine = current?.min_engine_version || '';
                const badge = document.getElementById('detail-engine-badge');
                if (badge) {
                    badge.className = engine
                        ? 'px-2.5 py-1 rounded-full bg-cyan-600 text-xs font-semibold text-white'
                        : 'px-2.5 py-1 rounded-full bg-zinc-700 text-xs font-medium text-white';
                    badge.textContent = engine ? 'Requires ' + engine + ' or newer' : 'Any engine';
                    badge.title = engine
                        ? 'Runs on ' + engine + ' and newer. Older engines are offered the newest release that still works for them.'
                        : 'Runs on any engine.';
                }
            }

            // Reload at the chosen release. A query parameter rather than
            // client-side state, so the address bar names what is on screen and
            // the link can be sent to somebody.
            function goToRelease(version) {
                const url = new URL(window.location.href);
                if (version) { url.searchParams.set('release', version); }
                else { url.searchParams.delete('release'); }
                // In the overlay a navigation would throw the grid away and land
                // on a full page load, so the host re-renders in place instead
                // and returns true to say it handled it. Nothing else offers
                // that, and a plain page load is the right fallback.
                if (window.quickLookRerender && window.quickLookRerender(url)) return;
                window.location.href = url.toString();
            }

            // Download a specific version rather than whatever is newest.
            async function downloadRelease(assetId, version) {
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) { window.location.href = '/login'; return; }

                const res = await fetch('/api/marketplace/' + assetId + '/download?release=' + encodeURIComponent(version), {
                    headers: { 'Authorization': 'Bearer ' + token }
                });
                if (!res.ok) { alert('Download failed'); return; }
                const data = await res.json();
                window.location.href = data.download_url;
            }

            function fmtFileSize(bytes) {
                if (!bytes) return '';
                if (bytes > 1e9) return (bytes / 1e9).toFixed(1) + ' GB';
                if (bytes > 1e6) return (bytes / 1e6).toFixed(1) + ' MB';
                if (bytes >= 1e3) return (bytes / 1e3).toFixed(1) + ' KB';
                return bytes + ' B';
            }

            function fileIcon(mime) {
                if (mime.startsWith('audio/')) return 'ph-music-note';
                if (mime.startsWith('image/')) return 'ph-image';
                if (mime.startsWith('video/')) return 'ph-video-camera';
                if (mime.includes('zip')) return 'ph-file-zip';
                if (mime.includes('gltf') || mime.includes('model')) return 'ph-cube';
                return 'ph-file';
            }

            // ── Open in the editor ───────────────────────────────────────
            // With the engine installed, a download button opens the listing
            // in the editor's Marketplace instead, through the
            // `renzora://marketplace/<slug>` link every editor registers on
            // launch. The editor installs the right build for itself, which a
            // zip in the downloads folder cannot do.
            //
            // A page cannot ask whether a scheme has a handler, so it tries and
            // watches: the browser's "Open Renzora?" prompt, or the editor
            // coming forward, takes focus from the page. No blur within the
            // wait means nothing answered, and the download goes ahead. A
            // false "opened" (the visitor switched tabs, or cancelled the
            // prompt) leaves a note under the button with the plain download.
            const ENGINE_LINK_WAIT_MS = 1500;
            const ENGINE_ABSENT_KEY = 'renzora-engine-link-absent';

            function tryOpenInEngine(slug) {
                // Only Windows and Linux editors take links so far (a Mac hands
                // them over as an event the editor cannot hear yet), and Safari
                // answers an unhandled scheme with an alert that would read as
                // a hand-off. Phones have no editor at all.
                const ua = navigator.userAgent || '';
                if (!/Windows|Linux/.test(ua) || /Android/.test(ua)) return Promise.resolve(false);
                // Once nothing answered, later clicks this session skip the wait.
                try { if (sessionStorage.getItem(ENGINE_ABSENT_KEY)) return Promise.resolve(false); } catch (_) {}
                return new Promise(resolve => {
                    let done = false;
                    const onBlur = () => finish(true);
                    const onHide = () => { if (document.hidden) finish(true); };
                    const timer = setTimeout(() => finish(false), ENGINE_LINK_WAIT_MS);
                    function finish(opened) {
                        if (done) return;
                        done = true;
                        clearTimeout(timer);
                        window.removeEventListener('blur', onBlur);
                        document.removeEventListener('visibilitychange', onHide);
                        if (!opened) { try { sessionStorage.setItem(ENGINE_ABSENT_KEY, '1'); } catch (_) {} }
                        resolve(opened);
                    }
                    window.addEventListener('blur', onBlur);
                    document.addEventListener('visibilitychange', onHide);
                    const url = 'renzora://marketplace/' + encodeURIComponent(slug);
                    // Firefox replaces the page with an error for a scheme
                    // nothing handles, unless the attempt is in a frame. Other
                    // browsers ignore it quietly, and some will not launch a
                    // handler from a frame at all.
                    if (/firefox/i.test(navigator.userAgent)) {
                        const frame = document.createElement('iframe');
                        frame.style.display = 'none';
                        frame.src = url;
                        document.body.appendChild(frame);
                        setTimeout(() => frame.remove(), ENGINE_LINK_WAIT_MS + 500);
                    } else {
                        window.location.href = url;
                    }
                });
            }

            // The note shown after a hand-off, beside the button that made it.
            function engineOpenedNote(button, download) {
                const old = button.parentElement?.querySelector('.engine-opened-note');
                if (old) old.remove();
                const note = document.createElement('p');
                note.className = 'engine-opened-note mt-2 text-xs leading-relaxed text-zinc-400';
                note.innerHTML = '<i class="ph ph-arrow-square-out"></i> Opened in Renzora. Nothing happened? <button type="button" class="text-accent hover:underline">Download it here</button>';
                note.querySelector('button').addEventListener('click', () => { note.remove(); download(); });
                button.insertAdjacentElement('afterend', note);
            }

            // Every download button on the listing goes through this: the
            // editor if it answers, else `download`. Called straight from the
            // click, before anything is awaited, so the browser still counts
            // the attempt as the visitor's own.
            async function openOrDownload(button, slug, download) {
                if (button.dataset.busy) return;
                button.dataset.busy = '1';
                try {
                    if (slug && await tryOpenInEngine(slug)) engineOpenedNote(button, download);
                    else await download();
                } finally {
                    delete button.dataset.busy;
                }
            }

            // ── Prebuilt plugin binaries ─────────────────────────────────
            // The engine's CI compiles first-party plugins for each nightly and
            // release. The editor picks the binary for its exact build itself;
            // this section is for someone fetching one by hand, so it leads
            // with the visitor's own platform.
            const PLATFORM_LABELS = {
                'windows-x64': 'Windows', 'windows-arm64': 'Windows (ARM)',
                'macos-arm64': 'macOS (Apple Silicon)', 'macos-x64': 'macOS (Intel)',
                'linux-x64': 'Linux', 'linux-arm64': 'Linux (ARM)',
            };

            // The visitor's platform in the engine's naming. A browser does not
            // say a Mac's chip outright, so a Mac without the high-entropy hint
            // is taken to be Apple Silicon, which every Mac since 2020 is.
            async function detectPlatform() {
                const ua = navigator.userAgent || '';
                const hint = navigator.userAgentData;
                const name = ((hint && hint.platform) || navigator.platform || '').toLowerCase();
                let os = null;
                if (name.includes('win') || ua.includes('Windows')) os = 'windows';
                else if (name.includes('mac') || ua.includes('Mac OS')) os = 'macos';
                else if (name.includes('linux') || ua.includes('Linux')) os = 'linux';
                if (!os) return null;
                let arch = /arm|aarch64/i.test(ua) ? 'arm64' : 'x64';
                if (hint && hint.getHighEntropyValues) {
                    try {
                        const v = await hint.getHighEntropyValues(['architecture']);
                        if (v.architecture) arch = v.architecture.startsWith('arm') ? 'arm64' : 'x64';
                    } catch (_) {}
                } else if (os === 'macos') {
                    arch = 'arm64';
                }
                return os + '-' + arch;
            }

            // An engine build's tag as a person reads it:
            // `r1-alpha8-nightly-23nov26` is "r1-alpha8 nightly · 23 Nov 2026",
            // a release tag stays as it is. Anything unexpected is shown raw.
            function engineLabel(tag) {
                const m = /^(.+)-nightly-(\d{1,2})([a-z]{3})(\d{2})$/i.exec(tag || '');
                if (!m) return tag || '';
                const month = m[3].charAt(0).toUpperCase() + m[3].slice(1).toLowerCase();
                return m[1] + ' nightly · ' + Number(m[2]) + ' ' + month + ' 20' + m[4];
            }

            // The download section's prebuilt half: platform, architecture,
            // engine channel and build, then "Download plugin".
            //
            // A plugin version is rebuilt for every engine nightly and release,
            // and a binary runs only on the build it was made for, so one
            // version has a binary per build and the visitor picks theirs.
            // The version is the page's own (the picker above reloads the page
            // at another release), and every list here is that version's.
            // The editor picks for itself; this is for fetching one by hand.
            const OS_LABELS = { windows: 'Windows', macos: 'macOS', linux: 'Linux' };
            // Each OS names its chips its own way.
            function archLabel(os, arch) {
                if (os === 'macos') return arch === 'arm64' ? 'Apple Silicon' : 'Intel';
                return arch === 'arm64' ? 'ARM64' : 'x64';
            }
            const isNightlyTag = t => /-nightly-/i.test(t || '');

            async function loadPrebuilts(assetId, hasAccess, pageVersion, slug) {
                const container = document.getElementById('asset-prebuilts');
                if (!container || !hasAccess) return;
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                const headers = token ? { 'Authorization': 'Bearer ' + token } : {};
                const base = '/api/prebuilt-plugins/' + assetId;
                const version = new URLSearchParams(window.location.search).get('release') || pageVersion || '';
                const vq = version ? 'version=' + encodeURIComponent(version) : '';

                const engineRes = await fetch(base + '/engine-builds' + (vq ? '?' + vq : ''), { headers });
                const engines = engineRes.ok ? await engineRes.json() : [];
                if (!engines.length) {
                    // No binaries at all: say so only when the engine's CI tried
                    // and failed, which is something the reader can act on.
                    const st = await fetch(base + '/builds', { headers });
                    const failures = (st.ok ? await st.json() : []).filter(r => !r.ok);
                    if (failures.length) container.innerHTML = buildFailuresHtml(failures);
                    return;
                }

                // With binaries, the source becomes the second choice, named
                // for what it is, below the plugin's own button.
                const src = document.getElementById('detail-source-download');
                if (src) {
                    src.className = 'w-full mt-2 px-4 py-2.5 rounded-xl text-sm font-medium bg-white/[0.04] border border-zinc-700/60 text-zinc-200 hover:border-zinc-500 hover:text-white transition-all flex items-center justify-center gap-2';
                    src.innerHTML = '<i class="ph ph-file-zip"></i>Download v' + treeEsc(version) + ' source';
                }

                const mine = (await detectPlatform()) || 'windows-x64';
                const s = {
                    os: mine.split('-')[0],
                    arch: mine.split('-')[1],
                    channel: engines.some(e => isNightlyTag(e.engine_tag)) ? 'nightly' : 'stable',
                    tag: '',
                    binaries: [],
                    failures: [],
                };
                const inChannel = () => engines.filter(e => isNightlyTag(e.engine_tag) === (s.channel === 'nightly'));

                async function loadTag() {
                    s.binaries = []; s.failures = [];
                    if (!s.tag) return;
                    const q = '?engine_tag=' + encodeURIComponent(s.tag) + (vq ? '&' + vq : '');
                    const [binRes, resultRes] = await Promise.all([
                        fetch(base + '/latest' + q, { headers }),
                        fetch(base + '/builds' + q, { headers }),
                    ]);
                    s.binaries = binRes.ok ? await binRes.json() : [];
                    s.failures = (resultRes.ok ? await resultRes.json() : []).filter(r => !r.ok);
                }

                const seg = on => 'min-h-[36px] rounded-md text-[13px] font-semibold transition-colors '
                    + (on ? 'bg-indigo-600 text-white' : 'text-zinc-400 hover:text-zinc-100 disabled:opacity-40 disabled:hover:text-zinc-400');
                const small = on => 'min-h-[32px] rounded-md text-xs font-medium border transition-colors '
                    + (on ? 'bg-indigo-500/20 border-indigo-500 text-indigo-100' : 'border-zinc-700/70 text-zinc-400 hover:text-zinc-100');
                const box = cols => 'grid ' + cols + ' gap-1 p-1 rounded-lg bg-white/[0.04] border border-zinc-800/60';

                function render() {
                    const has = p => s.binaries.some(b => b.platform === p);
                    const archesFor = os => ['x64', 'arm64'].filter(a => has(os + '-' + a));
                    // Keep the visitor's architecture when this build has it,
                    // else the one it does have.
                    const arches = archesFor(s.os);
                    if (arches.length && !arches.includes(s.arch)) s.arch = arches[0];
                    const builds = inChannel();
                    const binary = s.binaries.find(b => b.platform === s.os + '-' + s.arch);

                    let h = '<p id="dl-os-label" class="mt-4 mb-1.5 text-xs text-zinc-400">Platform</p>'
                        + '<div role="group" aria-labelledby="dl-os-label" class="' + box('grid-cols-3') + '">'
                        + ['windows', 'macos', 'linux'].map(os =>
                            '<button type="button" data-os="' + os + '" class="' + seg(os === s.os) + '"'
                            + (archesFor(os).length || !s.tag ? '' : ' disabled title="Not built for ' + OS_LABELS[os] + ' on this engine build"')
                            + '>' + OS_LABELS[os] + '</button>').join('')
                        + '</div>';
                    if (arches.length > 1) {
                        h += '<div role="group" aria-label="Architecture" class="mt-1.5 grid grid-cols-2 gap-1">'
                            + arches.map(a => '<button type="button" data-arch="' + a + '" class="' + small(a === s.arch) + '">' + archLabel(s.os, a) + '</button>').join('')
                            + '</div>';
                    }

                    h += '<p id="dl-channel-label" class="mt-4 mb-1.5 text-xs text-zinc-400">Engine</p>'
                        + '<div role="group" aria-labelledby="dl-channel-label" class="' + box('grid-cols-2') + '">'
                        + ['nightly', 'stable'].map(c =>
                            '<button type="button" data-channel="' + c + '" class="' + seg(c === s.channel) + '">' + (c === 'nightly' ? 'Nightly' : 'Stable') + '</button>').join('')
                        + '</div>';
                    if (builds.length) {
                        h += '<label for="dl-build" class="sr-only">Engine build</label>'
                            + '<select id="dl-build" class="mt-1.5 w-full px-3 py-2 bg-white/[0.05] border border-zinc-700/60 rounded-lg text-zinc-100 text-sm outline-none focus:border-accent/50 transition-all">'
                            + builds.map((e, i) => '<option value="' + treeEsc(e.engine_tag) + '"' + (e.engine_tag === s.tag ? ' selected' : '') + '>'
                                + treeEsc(engineLabel(e.engine_tag)) + (i === 0 ? ' · latest' : '') + '</option>').join('')
                            + '</select>';
                    } else {
                        h += '<p class="mt-1.5 p-3 rounded-lg border border-dashed border-zinc-700 text-xs leading-relaxed text-zinc-400">'
                            + 'No ' + s.channel + ' engine build has v' + treeEsc(version) + ' yet. '
                            + (s.channel === 'stable' ? 'Use a nightly, or download the source.' : 'Use a stable release, or download the source.')
                            + '</p>';
                    }

                    if (builds.length && binary) {
                        h += '<a id="dl-plugin" href="' + binary.download_url + '" class="w-full mt-4 px-4 py-3.5 rounded-xl text-sm font-semibold bg-green-600 text-white hover:bg-green-500 transition-all hover:shadow-[0_0_20px_rgba(22,163,74,0.2)] flex items-center justify-center gap-2">'
                            + '<i class="ph ph-download-simple text-lg"></i>Download plugin</a>';
                    } else if (builds.length) {
                        h += '<button type="button" disabled class="w-full mt-4 px-4 py-3.5 rounded-xl text-sm font-semibold bg-white/[0.04] border border-zinc-800 text-zinc-500 cursor-not-allowed">'
                            + 'Not built for ' + OS_LABELS[s.os] + ' on this build</button>';
                    }
                    if (s.failures.length) h += buildFailuresHtml(s.failures);
                    h += '<p class="mt-2 text-xs leading-relaxed text-zinc-400">Installing from the editor picks the right build for you.</p>';
                    container.innerHTML = h;

                    // The link stays a real link (copyable, and right for a
                    // modified click); a plain click tries the editor first.
                    const pluginLink = container.querySelector('#dl-plugin');
                    pluginLink?.addEventListener('click', e => {
                        if (e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
                        e.preventDefault();
                        openOrDownload(pluginLink, slug, () => { window.location.href = pluginLink.href; });
                    });

                    container.querySelectorAll('[data-os]').forEach(b => b.addEventListener('click', () => { s.os = b.dataset.os; render(); }));
                    container.querySelectorAll('[data-arch]').forEach(b => b.addEventListener('click', () => { s.arch = b.dataset.arch; render(); }));
                    container.querySelectorAll('[data-channel]').forEach(b => b.addEventListener('click', async () => {
                        if (s.channel === b.dataset.channel) return;
                        s.channel = b.dataset.channel;
                        s.tag = inChannel()[0]?.engine_tag || '';
                        await loadTag();
                        render();
                    }));
                    container.querySelector('#dl-build')?.addEventListener('change', async e => {
                        s.tag = e.target.value;
                        await loadTag();
                        render();
                    });
                }

                s.tag = inChannel()[0]?.engine_tag || '';
                await loadTag();
                render();
            }

            // Platforms the engine's CI could not compile this plugin on. Everyone
            // sees which; the compiler's output comes back only for the plugin's
            // creator (and admins), so it is shown when present.
            function buildFailuresHtml(failures) {
                const esc = treeEsc;
                const label = p => PLATFORM_LABELS[p] || p;
                let html = '<div class="mt-2 p-3 rounded-xl bg-red-500/[0.04] border border-red-500/20">';
                html += '<p class="text-xs font-semibold text-red-300 flex items-center gap-1.5"><i class="ph ph-warning"></i>Does not compile on '
                    + esc(engineLabel(failures[0].engine_tag) || 'the latest engine build') + '</p>';
                for (const f of failures) {
                    html += '<p class="text-[11px] text-zinc-400 mt-1.5"><span class="text-zinc-200">' + esc(label(f.platform)) + '</span>'
                        + ' (v' + esc(f.plugin_version) + ')' + (f.summary ? ': ' + esc(f.summary) : '') + '</p>';
                    if (f.log) {
                        html += '<details class="mt-1"><summary class="text-[11px] text-zinc-500 cursor-pointer hover:text-zinc-300">Compiler output</summary>'
                            + '<pre class="mt-1 p-2 rounded bg-black/40 text-[10px] text-zinc-300 overflow-x-auto max-h-64 whitespace-pre-wrap">' + esc(f.log) + '</pre></details>';
                    }
                }
                html += '<p class="text-[11px] text-zinc-500 mt-2">Installing it on that engine build compiles it from source, which is expected to fail the same way.</p></div>';
                return html;
            }

            async function loadAssetFiles(assetId, hasAccess) {
                const container = document.getElementById('asset-files-list');
                if (!container) return;

                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                const headers = token ? { 'Authorization': 'Bearer ' + token } : {};
                const res = await fetch('/api/marketplace/' + assetId + '/asset-files', { headers });
                if (!res.ok) return;

                const files = await res.json();
                if (!files || files.length <= 1) return; // Don't show for single-file assets

                const audioFiles = files.filter(f => f.mime_type.startsWith('audio/'));
                const otherFiles = files.filter(f => !f.mime_type.startsWith('audio/'));

                let html = '<div class="border-t border-zinc-800/50 pt-4 mt-4">';
                html += '<p class="text-xs text-zinc-500 mb-3 font-medium">' + files.length + ' files in this asset</p>';

                // Audio track list
                if (audioFiles.length > 0) {
                    html += '<div class="space-y-1.5 mb-3">';
                    audioFiles.forEach((f, i) => {
                        const src = hasAccess ? f.download_url : f.preview_url;
                        const name = f.original_filename.replace(/\.[^.]+$/, '');
                        html += '<div class="flex items-center gap-2 px-3 py-2 bg-white/[0.02] rounded-lg group">';
                        if (src) {
                            html += '<button onclick="toggleFileAudio(this, \'' + src + '\')" class="w-6 h-6 rounded-full bg-accent/10 flex items-center justify-center shrink-0 hover:bg-accent/20 transition-colors">';
                            html += '<i class="ph ph-play text-xs text-accent file-play-icon"></i>';
                            html += '</button>';
                        } else {
                            html += '<div class="w-6 h-6 rounded-full bg-zinc-800 flex items-center justify-center shrink-0"><i class="ph ph-lock text-xs text-zinc-600"></i></div>';
                        }
                        html += '<span class="text-xs text-zinc-300 flex-1 truncate">' + name + '</span>';
                        html += '<span class="text-[10px] text-zinc-600">' + fmtFileSize(f.file_size) + '</span>';
                        if (!hasAccess && f.preview_url) {
                            html += '<span class="text-[9px] text-amber-400/60 px-1.5 py-0.5 rounded bg-amber-400/5">PREVIEW</span>';
                        }
                        if (hasAccess && f.download_url) {
                            html += '<a href="' + f.download_url + '" download="' + f.original_filename + '" class="text-zinc-600 hover:text-accent transition-colors" title="Download"><i class="ph ph-download-simple text-xs"></i></a>';
                        }
                        html += '</div>';
                    });
                    html += '</div>';
                }

                // Other files list
                if (otherFiles.length > 0) {
                    html += '<div class="space-y-1.5">';
                    otherFiles.forEach(f => {
                        html += '<div class="flex items-center gap-2 px-3 py-2 bg-white/[0.02] rounded-lg">';
                        html += '<i class="ph ' + fileIcon(f.mime_type) + ' text-xs text-zinc-500"></i>';
                        html += '<span class="text-xs text-zinc-300 flex-1 truncate">' + f.original_filename + '</span>';
                        html += '<span class="text-[10px] text-zinc-600">' + fmtFileSize(f.file_size) + '</span>';
                        if (hasAccess && f.download_url) {
                            html += '<a href="' + f.download_url + '" download="' + f.original_filename + '" class="text-zinc-600 hover:text-accent transition-colors" title="Download"><i class="ph ph-download-simple text-xs"></i></a>';
                        } else {
                            html += '<i class="ph ph-lock text-xs text-zinc-700"></i>';
                        }
                        html += '</div>';
                    });
                    html += '</div>';
                }

                // Download All button
                if (hasAccess && files.length > 1) {
                    html += '<button onclick="downloadAllZip(\'' + assetId + '\')" class="w-full mt-3 px-3 py-2.5 rounded-xl text-xs font-medium bg-white/[0.03] border border-zinc-800/50 text-zinc-300 hover:border-zinc-600 hover:text-white transition-all flex items-center justify-center gap-2">';
                    html += '<i class="ph ph-file-zip text-sm"></i> Download All (.zip)';
                    html += '</button>';
                }

                html += '</div>';
                container.innerHTML = html;
            }

            // Mini audio player for file list tracks
            let activeFileAudio = null;
            let activeFileBtn = null;

            function toggleFileAudio(btn, src) {
                if (activeFileAudio && activeFileBtn === btn) {
                    // Toggle pause/play on same track
                    if (activeFileAudio.paused) {
                        activeFileAudio.play();
                        btn.querySelector('.file-play-icon').className = 'ph ph-pause text-xs text-accent file-play-icon';
                    } else {
                        activeFileAudio.pause();
                        btn.querySelector('.file-play-icon').className = 'ph ph-play text-xs text-accent file-play-icon';
                    }
                    return;
                }
                // Stop previous
                if (activeFileAudio) {
                    activeFileAudio.pause();
                    if (activeFileBtn) activeFileBtn.querySelector('.file-play-icon').className = 'ph ph-play text-xs text-accent file-play-icon';
                }
                // Play new
                activeFileAudio = new Audio(src);
                activeFileBtn = btn;
                btn.querySelector('.file-play-icon').className = 'ph ph-pause text-xs text-accent file-play-icon';
                activeFileAudio.play().catch(() => {});
                activeFileAudio.addEventListener('ended', () => {
                    btn.querySelector('.file-play-icon').className = 'ph ph-play text-xs text-accent file-play-icon';
                    activeFileAudio = null;
                    activeFileBtn = null;
                });
            }

            async function downloadAllZip(assetId) {
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                try {
                    const res = await fetch('/api/marketplace/' + assetId + '/download-zip', {
                        headers: token ? { 'Authorization': 'Bearer ' + token } : {}
                    });
                    if (!res.ok) { alert('Download failed'); return; }
                    const blob = await res.blob();
                    const url = URL.createObjectURL(blob);
                    const a = document.createElement('a');
                    a.href = url;
                    a.download = assetId + '.zip';
                    document.body.appendChild(a);
                    a.click();
                    document.body.removeChild(a);
                    URL.revokeObjectURL(url);
                } catch(e) { alert('Download failed: ' + e.message); }
            }

            // ── Live Preview ──
            window.previewSetMesh = function(shape) {
                if (!window.__previewWasm) return;
                window.__previewWasm.preview_set_mesh(shape);
                document.querySelectorAll('[data-mesh]').forEach(function(el) {
                    if (el.dataset.mesh === shape) {
                        el.className = el.className.replace('text-zinc-500 hover:text-zinc-300', '').replace('text-zinc-500', '');
                        el.classList.add('bg-accent/20', 'text-accent');
                    } else {
                        el.className = el.className.replace('bg-accent/20', '').replace('text-accent', '');
                        el.classList.add('text-zinc-500');
                    }
                });
            };
            window.previewSetParam = function(name, jsonValue) {
                if (window.__previewWasm) window.__previewWasm.preview_set_param(name, jsonValue);
            };
            window.previewSetColor = function(name, hex) {
                var r = parseInt(hex.slice(1,3),16)/255;
                var g = parseInt(hex.slice(3,5),16)/255;
                var b = parseInt(hex.slice(5,7),16)/255;
                if (window.__previewWasm) window.__previewWasm.preview_set_param(name, JSON.stringify({type:'Color',value:[r,g,b,1.0]}));
            };

            function buildPreviewParamUI(params, wasm) {
                var container = document.getElementById('preview-params');
                if (!container || !Object.keys(params).length) return;
                var html = '<div class="grid grid-cols-2 gap-2 p-3 bg-white/[0.02] border border-zinc-800/50 rounded-xl">';
                for (var name in params) {
                    var p = params[name];
                    if (p.param_type === 'Float') {
                        var def = p.default_value && p.default_value.Float != null ? p.default_value.Float : 0;
                        var mn = p.min != null ? p.min : 0;
                        var mx = p.max != null ? p.max : 10;
                        html += '<div class="flex items-center gap-2"><label class="text-[11px] text-zinc-500 w-20 shrink-0 truncate" title="'+name+'">'+name+'</label><input type="range" min="'+mn+'" max="'+mx+'" step="0.01" value="'+def+'" oninput="previewSetParam(\''+name+'\', JSON.stringify({type:\'Float\',value:parseFloat(this.value)}))" class="flex-1 h-1 accent-accent bg-white/10 rounded-full appearance-none cursor-pointer" /><span class="text-[10px] text-zinc-600 w-8 text-right tabular-nums">'+def.toFixed(1)+'</span></div>';
                    } else if (p.param_type === 'Color') {
                        var c = p.default_value && p.default_value.Color ? p.default_value.Color : [1,1,1,1];
                        var hex = '#' + [c[0],c[1],c[2]].map(function(v){ return Math.round(v*255).toString(16).padStart(2,'0'); }).join('');
                        html += '<div class="flex items-center gap-2"><label class="text-[11px] text-zinc-500 w-20 shrink-0 truncate" title="'+name+'">'+name+'</label><input type="color" value="'+hex+'" oninput="previewSetColor(\''+name+'\', this.value)" class="w-6 h-6 rounded border-0 bg-transparent cursor-pointer" /></div>';
                    }
                }
                html += '</div>';
                container.innerHTML = html;
            }

            async function initLivePreview(config) {
                var section = document.getElementById('live-preview-section');
                if (!section) return;

                var observer = new IntersectionObserver(function(entries) {
                    if (entries[0].isIntersecting) {
                        observer.disconnect();
                        doInitPreview(config);
                    }
                }, { threshold: 0.1 });
                observer.observe(section);
            }

            async function doInitPreview(config) {
                try {
                    var wasm = await import('/assets/wasm/renzora_preview.js');
                    await wasm.default();
                    wasm.preview_init();
                    await new Promise(function(r){ setTimeout(r, 500); });

                    var mode = config.mode;
                    var fileUrl = config.fileUrl;
                    var category = config.category;

                    if (mode === 'shader' && fileUrl) {
                        var res = await fetch(fileUrl);
                        if (res.ok) {
                            var source = await res.text();
                            wasm.preview_load_shader(source, 'Fragment');
                            var paramsJson = wasm.preview_extract_params(source);
                            var params = JSON.parse(paramsJson || '{}');
                            buildPreviewParamUI(params, wasm);
                        }
                    } else if (mode === 'model' && fileUrl) {
                        wasm.preview_load_model(fileUrl);
                    } else if (mode === 'animation' && fileUrl) {
                        wasm.preview_load_animation(fileUrl);
                    } else if (mode === 'particle' && fileUrl) {
                        var res2 = await fetch(fileUrl);
                        if (res2.ok) { wasm.preview_load_particle(await res2.text()); }
                    } else if (mode === 'texture' && fileUrl) {
                        var texType = category.includes('hdri') ? 'hdri' : 'texture';
                        wasm.preview_load_texture(fileUrl, texType);
                    }

                    var loading = document.getElementById('preview-loading');
                    if (loading) loading.remove();
                    window.__previewWasm = wasm;
                } catch (err) {
                    console.warn('[preview] Failed to load:', err);
                    var sec = document.getElementById('live-preview-section');
                    if (sec) sec.style.display = 'none';
                }
            }

            (function __alreadyDefined(){})();

            function renderMainPreview(item) {
                if (!item || item.type === 'placeholder') {
                    return '<div class="w-full h-full flex items-center justify-center"><i class="ph ph-package text-6xl text-zinc-700"></i></div>';
                }
                if (item.type === 'audio') {
                    const hasCover = item.cover;
                    const coverBg = hasCover
                        ? `<div class="absolute inset-0 bg-cover bg-center" style="background-image:url('${item.cover}')"></div><div class="absolute inset-0 bg-black/60 backdrop-blur-sm"></div>`
                        : `<div class="absolute inset-0 bg-gradient-to-b from-zinc-900 to-[#0a0a0b]"></div>`;
                    return `
                        <div class="w-full h-full flex flex-col items-end justify-end relative overflow-hidden">
                            ${coverBg}
                            <audio id="audio-player" src="${item.url}" preload="metadata" crossorigin="anonymous" class="hidden"></audio>
                            <!-- Waveform canvas centered -->
                            <div class="absolute inset-0 z-[5] flex items-center justify-center pointer-events-none">
                                <canvas id="waveform-canvas" class="w-[85%] h-24 opacity-80 pointer-events-auto cursor-pointer" onclick="seekWaveform(event)"></canvas>
                            </div>
                            <div class="relative z-10 w-full px-5 pb-4">
                                <div class="flex items-center gap-3 w-full bg-black/40 backdrop-blur-md rounded-xl px-4 py-2.5">
                                    <button onclick="toggleAudioPlay()" id="audio-play-btn" class="w-10 h-10 rounded-full bg-accent hover:bg-accent-hover text-white flex items-center justify-center transition-colors shrink-0 shadow-lg shadow-accent/20">
                                        <svg id="audio-icon-play" class="w-5 h-5" viewBox="0 0 24 24" fill="currentColor"><polygon points="6,3 20,12 6,21"></polygon></svg>
                                        <svg id="audio-icon-pause" class="w-5 h-5 hidden" viewBox="0 0 24 24" fill="currentColor"><rect x="5" y="3" width="4" height="18"></rect><rect x="15" y="3" width="4" height="18"></rect></svg>
                                    </button>
                                    <div class="flex-1 min-w-0">
                                        <div class="relative w-full h-1 bg-white/10 rounded-full cursor-pointer" onclick="seekAudio(event)" id="audio-seek-bar">
                                            <div id="audio-progress" class="absolute left-0 top-0 h-full bg-accent rounded-full transition-all" style="width:0%"></div>
                                        </div>
                                        <div class="flex justify-between mt-1.5">
                                            <span id="audio-current" class="text-[11px] text-white/60 tabular-nums">0:00</span>
                                            <span id="audio-duration" class="text-[11px] text-white/60 tabular-nums">0:00</span>
                                        </div>
                                    </div>
                                    <div class="flex items-center gap-1.5 shrink-0 group/vol">
                                        <button onclick="toggleAudioVolume()" class="text-white/40 hover:text-white/80 transition-colors">
                                            <svg id="audio-vol-on" class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="11,5 6,9 2,9 2,15 6,15 11,19" fill="currentColor"></polygon><path d="M19.07 4.93a10 10 0 010 14.14M15.54 8.46a5 5 0 010 7.07"></path></svg>
                                            <svg id="audio-vol-off" class="w-4 h-4 hidden" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="11,5 6,9 2,9 2,15 6,15 11,19" fill="currentColor"></polygon><line x1="23" y1="9" x2="17" y2="15"></line><line x1="17" y1="9" x2="23" y2="15"></line></svg>
                                        </button>
                                        <input type="range" min="0" max="100" value="100" id="audio-vol-slider" oninput="setAudioVolume(this.value)" class="w-16 h-1 accent-accent bg-white/10 rounded-full appearance-none cursor-pointer [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:w-2.5 [&::-webkit-slider-thumb]:h-2.5 [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-white" />
                                    </div>
                                </div>
                            </div>
                        </div>`;
                }
                if (item.type === 'video') {
                    // YouTube/external embed
                    if (item.url.includes('youtube.com') || item.url.includes('youtu.be')) {
                        const vid = item.url.match(/(?:v=|youtu\.be\/)([a-zA-Z0-9_-]+)/)?.[1];
                        return vid ? `<div class="w-full h-full"><iframe src="https://www.youtube.com/embed/${vid}" class="w-full h-full" frameborder="0" allowfullscreen></iframe></div>` :
                            `<div class="w-full h-full flex items-center justify-center text-zinc-600">Invalid video URL</div>`;
                    }
                    // Custom video player
                    return `
                        <div class="w-full h-full relative bg-black group/vp" id="video-container">
                            <video id="video-player" src="${item.url}" ${item.thumb ? `poster="${item.thumb}"` : ''} preload="metadata" class="w-full h-full object-contain" onclick="toggleVideoPlay()" ondblclick="toggleVideoFullscreen()"></video>
                            <!-- Big play button overlay -->
                            <div id="video-big-play" class="absolute inset-0 flex items-center justify-center cursor-pointer" onclick="toggleVideoPlay()">
                                <div class="w-16 h-16 rounded-full bg-black/50 backdrop-blur-sm flex items-center justify-center hover:bg-accent/80 transition-colors">
                                    <svg class="w-7 h-7 text-white ml-1" viewBox="0 0 24 24" fill="currentColor"><polygon points="6,3 20,12 6,21"></polygon></svg>
                                </div>
                            </div>
                            <!-- Controls bar -->
                            <div id="video-controls" class="absolute bottom-0 inset-x-0 bg-gradient-to-t from-black/80 to-transparent pt-10 pb-3 px-4 opacity-0 group-hover/vp:opacity-100 transition-opacity duration-200">
                                <!-- Progress bar -->
                                <div class="relative w-full h-1 bg-white/10 rounded-full cursor-pointer mb-3 group/prog" onclick="seekVideo(event)" onmousemove="videoProgressHover(event)" onmouseleave="videoProgressLeave()">
                                    <div id="video-buffered" class="absolute left-0 top-0 h-full bg-white/10 rounded-full" style="width:0%"></div>
                                    <div id="video-progress" class="absolute left-0 top-0 h-full bg-accent rounded-full" style="width:0%"></div>
                                    <div id="video-hover-time" class="hidden absolute -top-7 bg-black/80 text-white text-[10px] px-1.5 py-0.5 rounded pointer-events-none tabular-nums"></div>
                                </div>
                                <div class="flex items-center gap-3">
                                    <button onclick="toggleVideoPlay()" class="text-white/80 hover:text-white transition-colors">
                                        <svg id="video-icon-play" class="w-5 h-5" viewBox="0 0 24 24" fill="currentColor"><polygon points="6,3 20,12 6,21"></polygon></svg>
                                        <svg id="video-icon-pause" class="w-5 h-5 hidden" viewBox="0 0 24 24" fill="currentColor"><rect x="5" y="3" width="4" height="18"></rect><rect x="15" y="3" width="4" height="18"></rect></svg>
                                    </button>
                                    <span id="video-time" class="text-[11px] text-white/60 tabular-nums">0:00 / 0:00</span>
                                    <div class="flex-1"></div>
                                    <div class="flex items-center gap-1.5 group/vvol">
                                        <button onclick="toggleVideoVolume()" class="text-white/60 hover:text-white transition-colors">
                                            <svg id="video-vol-on" class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="11,5 6,9 2,9 2,15 6,15 11,19" fill="currentColor"></polygon><path d="M19.07 4.93a10 10 0 010 14.14M15.54 8.46a5 5 0 010 7.07"></path></svg>
                                            <svg id="video-vol-off" class="w-4 h-4 hidden" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="11,5 6,9 2,9 2,15 6,15 11,19" fill="currentColor"></polygon><line x1="23" y1="9" x2="17" y2="15"></line><line x1="17" y1="9" x2="23" y2="15"></line></svg>
                                        </button>
                                        <input type="range" min="0" max="100" value="100" id="video-vol-slider" oninput="setVideoVolume(this.value)" class="w-16 h-1 accent-accent bg-white/10 rounded-full appearance-none cursor-pointer opacity-0 group-hover/vvol:opacity-100 transition-opacity [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:w-2.5 [&::-webkit-slider-thumb]:h-2.5 [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-white" />
                                    </div>
                                    <button onclick="toggleVideoFullscreen()" class="text-white/60 hover:text-white transition-colors">
                                        <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M8 3H5a2 2 0 00-2 2v3m18 0V5a2 2 0 00-2-2h-3m0 18h3a2 2 0 002-2v-3M3 16v3a2 2 0 002 2h3"></path></svg>
                                    </button>
                                </div>
                            </div>
                        </div>`;
                }
                // No expand button. It floated over the artwork to do what
                // clicking the artwork already does, and the image carries the
                // affordance itself through the cursor.
                return `<div class="relative group/preview w-full h-full"><img src="${item.url}" class="w-full h-full object-cover cursor-zoom-in" onclick="openAssetLightbox(activeGalleryIndex)" title="Click to view full size" /></div>`;
            }

            function setGalleryItem(index) {
                // Stop any playing audio before switching
                const oldAudio = document.getElementById('audio-player');
                if (oldAudio) { oldAudio.pause(); }
                activeGalleryIndex = index;
                const item = galleryItems[index];
                document.getElementById('main-preview').innerHTML = renderMainPreview(item);
                // The facts overlay would sit on an audio or video player's
                // controls; it comes back for a picture.
                document.getElementById('cover-info')?.classList.toggle('hidden', item.type === 'audio' || item.type === 'video');
                // Re-init players based on type
                if (item.type === 'audio') initAudioPlayer();
                if (item.type === 'video') initVideoPlayer();
                document.querySelectorAll('.gallery-thumb').forEach(el => {
                    const i = parseInt(el.dataset.index);
                    el.className = el.className.replace(/border-accent|border-zinc-800\/50/g, '');
                    el.classList.add(i === index ? 'border-accent' : 'border-zinc-800/50');
                });
            }

            // ── Audio Player with Real-time Frequency Analyser ──
            let audioCtx = null;
            let analyser = null;
            let animFrameId = null;
            let analyserReady = false;

            function initAudioPlayer() {
                const audio = document.getElementById('audio-player');
                if (!audio) return;

                audio.addEventListener('loadedmetadata', () => {
                    const dur = document.getElementById('audio-duration');
                    if (dur && audio.duration && isFinite(audio.duration)) dur.textContent = fmtTime(audio.duration);
                });
                audio.addEventListener('durationchange', () => {
                    const dur = document.getElementById('audio-duration');
                    if (dur && audio.duration && isFinite(audio.duration)) dur.textContent = fmtTime(audio.duration);
                });
                audio.addEventListener('canplay', () => {
                    const dur = document.getElementById('audio-duration');
                    if (dur && audio.duration && isFinite(audio.duration) && dur.textContent === '0:00') dur.textContent = fmtTime(audio.duration);
                });
                audio.addEventListener('timeupdate', () => {
                    const cur = document.getElementById('audio-current');
                    const prog = document.getElementById('audio-progress');
                    if (cur) cur.textContent = fmtTime(audio.currentTime);
                    if (prog && audio.duration) prog.style.width = ((audio.currentTime / audio.duration) * 100) + '%';
                });
                audio.addEventListener('ended', () => {
                    document.getElementById('audio-icon-play')?.classList.remove('hidden');
                    document.getElementById('audio-icon-pause')?.classList.add('hidden');
                    cancelAnimationFrame(animFrameId);
                    drawIdleWaveform();
                });

                drawIdleWaveform();
            }

            function drawCanvas() {
                const canvas = document.getElementById('waveform-canvas');
                if (!canvas) return null;
                const ctx = canvas.getContext('2d');
                const dpr = window.devicePixelRatio || 1;
                const w = canvas.offsetWidth;
                const h = canvas.offsetHeight;
                canvas.width = w * dpr;
                canvas.height = h * dpr;
                ctx.scale(dpr, dpr);
                ctx.clearRect(0, 0, w, h);
                return { ctx, w, h };
            }

            function drawIdleWaveform() {
                const c = drawCanvas();
                if (!c) return;
                const { ctx, w, h } = c;
                const barW = 2, gap = 1.5, step = barW + gap;
                const bars = Math.floor(w / step);
                const mid = h / 2;
                for (let i = 0; i < bars; i++) {
                    const barH = 3 + Math.sin(i * 0.12) * 2;
                    ctx.fillStyle = 'rgba(255,255,255,0.06)';
                    ctx.beginPath();
                    ctx.roundRect(i * step, mid - barH / 2, barW, barH, 1);
                    ctx.fill();
                }
            }

            function connectAnalyser() {
                if (analyserReady) return true;
                const audio = document.getElementById('audio-player');
                if (!audio) return false;
                try {
                    audioCtx = new (window.AudioContext || window.webkitAudioContext)();
                    analyser = audioCtx.createAnalyser();
                    analyser.fftSize = 1024;
                    analyser.smoothingTimeConstant = 0.6;
                    analyser.minDecibels = -70;
                    analyser.maxDecibels = -5;
                    const src = audioCtx.createMediaElementSource(audio);
                    src.connect(analyser);
                    analyser.connect(audioCtx.destination);
                    analyserReady = true;
                    return true;
                } catch(e) {
                    console.warn('Analyser failed:', e.message);
                    return false;
                }
            }

            function drawWaveformFrame() {
                const audio = document.getElementById('audio-player');
                if (!audio || audio.paused || audio.ended) return;

                const c = drawCanvas();
                if (!c) return;
                const { ctx, w, h } = c;
                const barW = 2, gap = 1.5, step = barW + gap;
                const bars = Math.floor(w / step);
                const mid = h / 2;
                const progress = audio.duration ? audio.currentTime / audio.duration : 0;

                if (analyserReady && analyser) {
                    // Real frequency data
                    const bufLen = analyser.frequencyBinCount;
                    const freqData = new Uint8Array(bufLen);
                    analyser.getByteFrequencyData(freqData);

                    for (let i = 0; i < bars; i++) {
                        const x = i * step;
                        // Log-scale mapping: lower bars = bass, higher = treble
                        const freqIdx = Math.min(Math.floor(Math.pow(i / bars, 1.4) * bufLen), bufLen - 1);
                        const val = freqData[freqIdx] / 255;
                        const barH = Math.max(2, val * h * 0.9);

                        // Color by loudness: blue → accent → pink → red
                        let r, g, b;
                        if (val < 0.3) {
                            const t = val / 0.3;
                            r = Math.round(59 + 40 * t);
                            g = Math.round(130 - 28 * t);
                            b = Math.round(246 - 5 * t);
                        } else if (val < 0.6) {
                            const t = (val - 0.3) / 0.3;
                            r = Math.round(99 + 121 * t);
                            g = Math.round(102 - 42 * t);
                            b = Math.round(241 - 41 * t);
                        } else {
                            const t = (val - 0.6) / 0.4;
                            r = Math.round(220 + 35 * t);
                            g = Math.round(60 - 10 * t);
                            b = Math.round(200 - 120 * t);
                        }
                        ctx.fillStyle = `rgba(${r},${g},${b},${0.15 + val * 0.85})`;
                        ctx.beginPath();
                        ctx.roundRect(x, mid - barH / 2, barW, barH, 1);
                        ctx.fill();
                    }
                } else {
                    // Fallback animated waveform
                    const t = audio.currentTime;
                    const vol = audio.volume;
                    for (let i = 0; i < bars; i++) {
                        const x = i * step;
                        const wave = Math.sin(i * 0.08 + t * 3.5) * 0.3
                                   + Math.sin(i * 0.05 + t * 5.5) * 0.25
                                   + Math.sin(i * 0.15 + t * 2) * 0.25
                                   + Math.sin(i * 0.22 + t * 7) * 0.2;
                        const amp = Math.max(0, Math.min(1, (wave + 1) / 2)) * vol;
                        const barH = Math.max(2, amp * h * 0.8);
                        ctx.fillStyle = `rgba(99,102,241,${0.15 + amp * 0.85})`;
                        ctx.beginPath();
                        ctx.roundRect(x, mid - barH / 2, barW, barH, 1);
                        ctx.fill();
                    }
                }

                // Playhead
                if (audio.duration) {
                    const px = progress * w;
                    ctx.fillStyle = 'rgba(255,255,255,0.5)';
                    ctx.fillRect(px - 0.5, 0, 1, h);
                }

                animFrameId = requestAnimationFrame(drawWaveformFrame);
            }

            function seekWaveform(e) {
                const audio = document.getElementById('audio-player');
                if (!audio || !audio.duration) return;
                const rect = e.currentTarget.getBoundingClientRect();
                audio.currentTime = ((e.clientX - rect.left) / rect.width) * audio.duration;
            }

            function fmtTime(sec) {
                if (!sec || isNaN(sec)) return '0:00';
                const m = Math.floor(sec / 60);
                const s = Math.floor(sec % 60);
                return m + ':' + (s < 10 ? '0' : '') + s;
            }

            function toggleAudioPlay() {
                const audio = document.getElementById('audio-player');
                if (!audio) return;

                // Connect analyser on first play (needs user gesture for AudioContext)
                if (!analyserReady) connectAnalyser();
                if (audioCtx && audioCtx.state === 'suspended') audioCtx.resume();

                if (audio.paused) {
                    audio.play().then(() => {
                        document.getElementById('audio-icon-play')?.classList.add('hidden');
                        document.getElementById('audio-icon-pause')?.classList.remove('hidden');
                        const dur = document.getElementById('audio-duration');
                        if (dur && audio.duration && isFinite(audio.duration)) dur.textContent = fmtTime(audio.duration);
                        drawWaveformFrame();
                    }).catch(e => console.warn('Play failed:', e));
                } else {
                    audio.pause();
                    document.getElementById('audio-icon-play')?.classList.remove('hidden');
                    document.getElementById('audio-icon-pause')?.classList.add('hidden');
                    cancelAnimationFrame(animFrameId);
                }
            }

            function seekAudio(e) {
                const audio = document.getElementById('audio-player');
                if (!audio || !audio.duration) return;
                const bar = e.currentTarget;
                const rect = bar.getBoundingClientRect();
                const pct = (e.clientX - rect.left) / rect.width;
                audio.currentTime = pct * audio.duration;
            }

            function toggleAudioVolume() {
                const audio = document.getElementById('audio-player');
                if (!audio) return;
                audio.muted = !audio.muted;
                document.getElementById('audio-vol-on').classList.toggle('hidden', audio.muted);
                document.getElementById('audio-vol-off').classList.toggle('hidden', !audio.muted);
                const slider = document.getElementById('audio-vol-slider');
                if (slider) slider.value = audio.muted ? 0 : audio.volume * 100;
            }

            function setAudioVolume(val) {
                const audio = document.getElementById('audio-player');
                if (!audio) return;
                audio.volume = val / 100;
                audio.muted = val == 0;
                document.getElementById('audio-vol-on').classList.toggle('hidden', audio.muted);
                document.getElementById('audio-vol-off').classList.toggle('hidden', !audio.muted);
            }

            // ── Custom Video Player ──
            function initVideoPlayer() {
                const video = document.getElementById('video-player');
                if (!video) return;
                video.addEventListener('loadedmetadata', () => updateVideoTime());
                video.addEventListener('timeupdate', () => {
                    if (!video.duration) return;
                    const pct = (video.currentTime / video.duration) * 100;
                    document.getElementById('video-progress').style.width = pct + '%';
                    updateVideoTime();
                });
                video.addEventListener('progress', () => {
                    if (video.buffered.length > 0) {
                        const pct = (video.buffered.end(video.buffered.length - 1) / video.duration) * 100;
                        document.getElementById('video-buffered').style.width = pct + '%';
                    }
                });
                video.addEventListener('play', () => {
                    document.getElementById('video-big-play').classList.add('hidden');
                    document.getElementById('video-icon-play').classList.add('hidden');
                    document.getElementById('video-icon-pause').classList.remove('hidden');
                });
                video.addEventListener('pause', () => {
                    document.getElementById('video-icon-play').classList.remove('hidden');
                    document.getElementById('video-icon-pause').classList.add('hidden');
                });
                video.addEventListener('ended', () => {
                    document.getElementById('video-big-play').classList.remove('hidden');
                    document.getElementById('video-icon-play').classList.remove('hidden');
                    document.getElementById('video-icon-pause').classList.add('hidden');
                });
            }
            function updateVideoTime() {
                const video = document.getElementById('video-player');
                if (!video) return;
                document.getElementById('video-time').textContent = fmtTime(video.currentTime) + ' / ' + fmtTime(video.duration);
            }
            function toggleVideoPlay() {
                const video = document.getElementById('video-player');
                if (!video) return;
                if (video.paused) video.play(); else video.pause();
            }
            function seekVideo(e) {
                const video = document.getElementById('video-player');
                if (!video || !video.duration) return;
                const rect = e.currentTarget.getBoundingClientRect();
                const pct = (e.clientX - rect.left) / rect.width;
                video.currentTime = pct * video.duration;
            }
            function videoProgressHover(e) {
                const video = document.getElementById('video-player');
                const tooltip = document.getElementById('video-hover-time');
                if (!video || !video.duration || !tooltip) return;
                const rect = e.currentTarget.getBoundingClientRect();
                const pct = (e.clientX - rect.left) / rect.width;
                tooltip.textContent = fmtTime(pct * video.duration);
                tooltip.style.left = (pct * 100) + '%';
                tooltip.style.transform = 'translateX(-50%)';
                tooltip.classList.remove('hidden');
            }
            function videoProgressLeave() {
                const tooltip = document.getElementById('video-hover-time');
                if (tooltip) tooltip.classList.add('hidden');
            }
            function toggleVideoVolume() {
                const video = document.getElementById('video-player');
                if (!video) return;
                video.muted = !video.muted;
                document.getElementById('video-vol-on').classList.toggle('hidden', video.muted);
                document.getElementById('video-vol-off').classList.toggle('hidden', !video.muted);
                const slider = document.getElementById('video-vol-slider');
                if (slider) slider.value = video.muted ? 0 : video.volume * 100;
            }
            function setVideoVolume(val) {
                const video = document.getElementById('video-player');
                if (!video) return;
                video.volume = val / 100;
                video.muted = val == 0;
                document.getElementById('video-vol-on').classList.toggle('hidden', video.muted);
                document.getElementById('video-vol-off').classList.toggle('hidden', !video.muted);
            }
            function toggleVideoFullscreen() {
                const container = document.getElementById('video-container');
                if (!container) return;
                if (document.fullscreenElement) { document.exitFullscreen(); }
                else { container.requestFullscreen().catch(() => {}); }
            }

            // Auto-init players based on first gallery item
            setTimeout(() => {
                if (galleryItems[0]?.type === 'audio') initAudioPlayer();
                if (galleryItems[0]?.type === 'video') initVideoPlayer();
            }, 500);

            let assetLbIndex = 0;

            function openAssetLightbox(index) {
                assetLbIndex = index;
                let lb = document.getElementById('asset-lightbox');
                if (!lb) {
                    lb = document.createElement('div');
                    lb.id = 'asset-lightbox';
                    lb.className = 'fixed inset-0 z-[9999] bg-black/90 backdrop-blur-sm flex items-center justify-center';
                    lb.innerHTML = `
                        <button onclick="closeAssetLightbox()" class="absolute top-4 right-4 w-10 h-10 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center text-white text-xl transition-all z-10"><i class="ph ph-x"></i></button>
                        <button onclick="assetLightboxNav(-1)" class="asset-lb-nav absolute left-4 top-1/2 -translate-y-1/2 w-10 h-10 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center text-white text-xl transition-all z-10"><i class="ph ph-caret-left"></i></button>
                        <button onclick="assetLightboxNav(1)" class="asset-lb-nav absolute right-4 top-1/2 -translate-y-1/2 w-10 h-10 rounded-full bg-white/10 hover:bg-white/20 flex items-center justify-center text-white text-xl transition-all z-10"><i class="ph ph-caret-right"></i></button>
                        <div id="asset-lightbox-content" class="flex items-center justify-center p-4"></div>
                        <div id="asset-lightbox-counter" class="absolute bottom-4 left-1/2 -translate-x-1/2 text-sm text-zinc-400"></div>
                    `;
                    lb.addEventListener('click', function(e) { if (e.target === lb) closeAssetLightbox(); });
                    document.body.appendChild(lb);
                } else {
                    lb.classList.remove('hidden');
                }
                document.body.style.overflow = 'hidden';
                updateAssetLightbox();
            }

            function closeAssetLightbox() {
                const lb = document.getElementById('asset-lightbox');
                if (lb) lb.classList.add('hidden');
                document.body.style.overflow = '';
                const v = document.querySelector('#asset-lightbox-content video');
                if (v) v.pause();
            }

            function assetLightboxNav(dir) {
                const v = document.querySelector('#asset-lightbox-content video');
                if (v) v.pause();
                assetLbIndex = (assetLbIndex + dir + galleryItems.length) % galleryItems.length;
                updateAssetLightbox();
            }

            function updateAssetLightbox() {
                const item = galleryItems[assetLbIndex];
                const container = document.getElementById('asset-lightbox-content');
                if (!item || item.type === 'placeholder') {
                    container.innerHTML = '<div class="text-zinc-600 text-4xl"><i class="ph ph-image"></i></div>';
                } else if (item.type === 'video') {
                    if (item.url.includes('youtube.com') || item.url.includes('youtu.be')) {
                        const vid = item.url.match(/(?:v=|youtu\.be\/)([a-zA-Z0-9_-]+)/)?.[1];
                        container.innerHTML = vid ? `<div class="w-[80vw] max-w-[1000px] aspect-video"><iframe src="https://www.youtube.com/embed/${vid}?autoplay=1" class="w-full h-full rounded-xl" frameborder="0" allowfullscreen></iframe></div>` : '';
                    } else {
                        container.innerHTML = `<video src="${item.url}" ${item.thumb ? `poster="${item.thumb}"` : ''} class="max-w-full max-h-[85vh] rounded-xl" controls autoplay></video>`;
                    }
                } else {
                    container.innerHTML = `<img src="${item.url}" class="max-w-full max-h-[85vh] rounded-xl object-contain" />`;
                }
                const counter = document.getElementById('asset-lightbox-counter');
                counter.textContent = (assetLbIndex + 1) + ' / ' + galleryItems.length;
                const nav = document.querySelectorAll('.asset-lb-nav');
                nav.forEach(el => el.style.display = galleryItems.length > 1 ? '' : 'none');
            }

            document.addEventListener('keydown', function(e) {
                const lb = document.getElementById('asset-lightbox');
                if (!lb || lb.classList.contains('hidden')) return;
                if (e.key === 'Escape') closeAssetLightbox();
                if (e.key === 'ArrowLeft') assetLightboxNav(-1);
                if (e.key === 'ArrowRight') assetLightboxNav(1);
            });

            function hoverStar(n) {
                document.querySelectorAll('.rate-star').forEach(s => {
                    const sn = parseInt(s.dataset.n);
                    s.textContent = sn <= n ? '★' : '☆';
                    s.classList.toggle('text-amber-400', sn <= n);
                    s.classList.toggle('text-zinc-700', sn > n);
                });
            }
            function resetStars() {
                document.querySelectorAll('.rate-star').forEach(s => {
                    s.textContent = '☆';
                    s.classList.remove('text-amber-400');
                    s.classList.add('text-zinc-700');
                });
            }
            async function rateAsset(id, rating) {
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) { window.location.href = '/login'; return; }
                const res = await fetch('/api/marketplace/' + id + '/reviews', {
                    method: 'POST',
                    headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
                    body: JSON.stringify({ rating, title: '', content: '' })
                });
                if (res.ok) { window.location.reload(); }
                else { const d = await res.json().catch(() => ({})); alert(d.error || 'Failed to submit rating'); }
            }

            async function purchaseAsset(id) {
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) { window.location.href = '/login'; return; }
                const promoInput = document.getElementById('promo-input');
                const promoCode = promoInput ? promoInput.value.trim() : '';
                const body = { asset_id: id };
                if (promoCode) body.promo_code = promoCode;
                const res = await fetch('/api/credits/purchase', {
                    method: 'POST',
                    headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
                    body: JSON.stringify(body)
                });
                const data = await res.json();
                if (res.ok) { fireConfetti(); setTimeout(() => window.location.reload(), 1500); } else { alert(data.error || 'Purchase failed'); }
            }

            function fireConfetti() {
                const colors = ['#6366f1', '#818cf8', '#a78bfa', '#22c55e', '#f59e0b', '#ec4899', '#06b6d4'];
                const container = document.createElement('div');
                container.style.cssText = 'position:fixed;inset:0;pointer-events:none;z-index:9999;overflow:hidden';
                document.body.appendChild(container);
                for (let i = 0; i < 80; i++) {
                    const p = document.createElement('div');
                    const size = Math.random() * 8 + 4;
                    const x = Math.random() * 100;
                    const color = colors[Math.floor(Math.random() * colors.length)];
                    const delay = Math.random() * 0.3;
                    const drift = (Math.random() - 0.5) * 200;
                    const shape = Math.random() > 0.5 ? '50%' : '0';
                    p.style.cssText = `position:absolute;top:-10px;left:${x}%;width:${size}px;height:${size}px;background:${color};border-radius:${shape};opacity:0.9;animation:confettiFall ${1.5 + Math.random()}s ease-out ${delay}s forwards`;
                    p.style.setProperty('--drift', drift + 'px');
                    container.appendChild(p);
                }
                setTimeout(() => container.remove(), 3000);
            }

            function toggleEmbed() {
                const el = document.getElementById('embed-code');
                el.classList.toggle('hidden');
            }

            function toggleEmbedCode() {
                document.getElementById('embed-code-box')?.classList.toggle('hidden');
            }
            async function copyEmbedCode(btn) {
                const ta = document.getElementById('embed-code');
                if (!ta) return;
                try { await navigator.clipboard.writeText(ta.value); }
                catch (e) { ta.select(); document.execCommand('copy'); }
                btn.innerHTML = '<i class="ph ph-check"></i> Copied';
                setTimeout(() => { btn.innerHTML = '<i class="ph ph-copy"></i> Copy'; }, 1500);
            }

            async function downloadAsset(id) {
                // No token needed for a free asset — the API authorises, and only
                // sends credentials when we actually have them.
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                const res = await fetch('/api/marketplace/' + id + '/download', {
                    headers: token ? { 'Authorization': 'Bearer ' + token } : {}
                });
                const data = await res.json();
                if (!res.ok) { alert(data.error || 'Download failed'); return; }
                if (data.files && data.files.length > 1) {
                    // Multi-file: download all as zip
                    downloadAllZip(id);
                } else if (data.download_url) {
                    // Single file: direct download
                    const a = document.createElement('a');
                    a.href = data.download_url;
                    a.download = data.download_filename || 'asset';
                    document.body.appendChild(a);
                    a.click();
                    document.body.removeChild(a);
                }
            }

            let selectedRating = 0;
            function setRating(n) {
                selectedRating = n;
                for (let i = 1; i <= 5; i++) {
                    const el = document.getElementById('star-' + i);
                    if (el) el.className = `text-4xl transition-all cursor-pointer ${i <= n ? 'text-amber-400 scale-110' : 'text-zinc-600 hover:text-amber-400 hover:scale-110'}`;
                }
                const label = document.getElementById('rating-label');
                const labels = ['', 'Poor', 'Fair', 'Good', 'Great', 'Excellent'];
                if (label) label.textContent = labels[n];
            }

            async function submitReview(id) {
                if (selectedRating < 1) { alert('Please select a rating'); return; }
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) { window.location.href = '/login'; return; }
                const res = await fetch('/api/marketplace/' + id + '/reviews', {
                    method: 'POST',
                    headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        rating: selectedRating,
                        title: document.getElementById('review-title')?.value || '',
                        content: document.getElementById('review-content')?.value || '',
                    })
                });
                if (res.ok) { window.location.reload(); } else { const d = await res.json(); alert(d.error || 'Failed to submit review'); }
            }

            async function flagReview(assetId, reviewId) {
                const reason = prompt('Why are you flagging this review?');
                if (!reason) return;
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) return;
                await fetch('/api/marketplace/' + assetId + '/reviews/flag', {
                    method: 'POST',
                    headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
                    body: JSON.stringify({ review_id: reviewId, reason })
                });
                alert('Review flagged for moderation');
            }

            async function markHelpful(assetId, reviewId) {
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) { window.location.href = '/login'; return; }
                await fetch('/api/marketplace/' + assetId + '/reviews/helpful', {
                    method: 'POST',
                    headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
                    body: JSON.stringify({ review_id: reviewId })
                });
                window.location.reload();
            }

            async function postComment(id) {
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) { window.location.href = '/login'; return; }
                const input = document.getElementById('comment-input');
                if (!input.value.trim()) return;
                const res = await fetch('/api/marketplace/' + id + '/comments', {
                    method: 'POST',
                    headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
                    body: JSON.stringify({ content: input.value })
                });
                if (res.ok) { input.value = ''; window.location.reload(); } else { const d = await res.json(); alert(d.error || 'Failed'); }
            }

            async function deleteAsset(assetId) {
                if (!confirm('Are you sure you want to delete this asset? This will permanently remove it and all associated files.')) return;
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) return;
                const res = await fetch('/api/marketplace/' + assetId + '/delete', {
                    method: 'DELETE',
                    headers: { 'Authorization': 'Bearer ' + token }
                });
                if (res.ok) {
                    window.location.href = '/marketplace';
                } else {
                    const data = await res.json().catch(() => ({}));
                    alert('Failed to delete: ' + (data.message || res.statusText));
                }
            }

            async function deleteComment(commentId, assetId) {
                const token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();
                if (!token) return;
                await fetch('/api/marketplace/comments/' + commentId, {
                    method: 'DELETE',
                    headers: { 'Authorization': 'Bearer ' + token }
                });
                window.location.reload();
            }
