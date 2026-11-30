use leptos::prelude::*;
use leptos_meta::{Title, Meta};

#[component]
pub fn DonatePage() -> impl IntoView {
    view! {
        <Title text="Support Renzora, Fund the Open Source Bevy Editor" />
        <Meta name="description" content="Support the development of Renzora, the free and open-source Bevy editor and game engine. Become a supporter and help keep the engine open for everyone." />

        <section class="max-w-4xl mx-auto py-12 px-4">
            // Hero — support appeal
            <div class="relative overflow-hidden rounded-3xl border border-rose-500/25 bg-gradient-to-br from-rose-500/[0.10] via-purple-600/[0.04] to-rose-500/[0.06] p-8 md:p-12 mb-10">
                <div class="absolute -top-16 right-0 w-[28rem] h-48 bg-rose-500/12 rounded-full blur-[100px] pointer-events-none"></div>
                <div class="relative z-10 flex flex-col md:flex-row items-center gap-8 md:gap-12">
                    <div class="flex-1 text-center md:text-left order-2 md:order-1">
                        <h1 class="text-3xl md:text-4xl font-extrabold tracking-tight text-zinc-100">"Support Renzora"</h1>
                        <p class="text-zinc-300 mt-4 leading-relaxed">"Renzora Engine is free and open source, and it always will be. It's built in the open, with a lot of love, for anyone who dreams of making their own games."</p>
                        <p class="text-zinc-400 mt-3 leading-relaxed">"If Renzora has helped you build something, taught you something, or just made your day a little easier, a donation, however small, genuinely means the world. It keeps the lights on and keeps the engine growing."</p>
                        <p class="text-sm text-zinc-400 mt-5 italic">"Thank you, truly. Hazel ♥"</p>
                    </div>
                    <img src="/assets/previews/logo.webp" alt="Hazel, the Renzora mascot" width="387" height="449" class="w-44 md:w-56 h-auto rounded-2xl object-cover shrink-0 order-1 md:order-2 shadow-xl shadow-rose-500/20 ring-1 ring-rose-500/20" />
                </div>
            </div>

            // Community goal progress
            <div id="goal-card" class="hidden bg-surface-card border border-zinc-800 rounded-2xl p-6 mb-8">
                <div class="flex items-baseline justify-between flex-wrap gap-2 mb-3">
                    <h2 id="goal-title" class="text-base font-semibold text-zinc-100"></h2>
                    <div class="text-sm text-zinc-400"><span id="goal-current" class="font-bold text-accent"></span>" / "<span id="goal-target"></span>" this month"</div>
                </div>
                <div class="h-4 rounded-full bg-zinc-800 overflow-hidden border border-zinc-700/50">
                    <div id="goal-bar" class="h-full bg-gradient-to-r from-accent to-purple-500 rounded-full transition-all duration-700" style="width:0%"></div>
                </div>
                <div class="flex items-center justify-between mt-2">
                    <p id="goal-desc" class="text-xs text-zinc-500"></p>
                    <span id="goal-percent" class="text-xs font-semibold text-zinc-400"></span>
                </div>
            </div>

            // Compact stats
            <div class="grid grid-cols-3 gap-3 mb-12">
                <div class="rounded-xl border border-white/[0.06] bg-[#0e0e16]/60 p-4 text-center">
                    <div id="stat-month" class="text-2xl font-bold text-accent">"..."</div>
                    <div class="text-[10px] text-zinc-500 mt-0.5 uppercase tracking-widest">"This Month"</div>
                </div>
                <div class="rounded-xl border border-white/[0.06] bg-[#0e0e16]/60 p-4 text-center">
                    <div id="stat-donors" class="text-2xl font-bold text-zinc-100">"..."</div>
                    <div class="text-[10px] text-zinc-500 mt-0.5 uppercase tracking-widest">"Supporters"</div>
                </div>
                <div class="rounded-xl border border-white/[0.06] bg-[#0e0e16]/60 p-4 text-center">
                    <div id="stat-alltime" class="text-2xl font-bold text-zinc-100">"..."</div>
                    <div class="text-[10px] text-zinc-500 mt-0.5 uppercase tracking-widest">"All-Time"</div>
                </div>
            </div>

            // Post-donation thank-you (shown when returning from Stripe with ?donated=1)
            <div id="donate-thanks" class="hidden mb-6 p-6 bg-gradient-to-br from-emerald-500/[0.08] to-accent/[0.06] border border-emerald-500/25 rounded-2xl text-center scroll-mt-24">
                <div class="w-12 h-12 rounded-2xl bg-emerald-500/10 border border-emerald-500/20 flex items-center justify-center mx-auto mb-3">
                    <i class="ph ph-heart text-2xl text-emerald-400"></i>
                </div>
                <h2 class="text-lg font-bold text-zinc-100">"Thank you so much"</h2>
                <p class="text-sm text-zinc-400 mt-1.5 max-w-md mx-auto">"Your donation means the world to us. Create an account or sign in with the same email to be added to the supporters wall."</p>
                <div class="mt-4 flex items-center justify-center gap-2 flex-wrap">
                    <a href="/register" class="px-5 py-2.5 rounded-xl text-sm font-semibold bg-accent text-white hover:bg-accent-hover transition-colors">"Create an account"</a>
                    <a href="/login" class="px-5 py-2.5 rounded-xl text-sm font-medium bg-white/[0.05] text-zinc-200 border border-white/[0.08] hover:bg-white/[0.08] transition-colors">"Sign in"</a>
                </div>
            </div>

            // Donation form (auth required)
            <div id="donate-form" class="hidden bg-surface-card border border-zinc-800 rounded-2xl p-6 mb-6 scroll-mt-24">
                <h2 class="text-base font-semibold text-zinc-200 mb-1">"Make a Donation"</h2>
                <p class="text-xs text-zinc-500 mb-4">"Donate this month to appear on the supporters wall. Your tier is set by your month-to-date total."</p>
                // Paid from the site balance. Presets and the box are dollars;
                // the script sends credits (x10) to /api/credits/donate.
                <div class="grid grid-cols-4 gap-2 mb-4">
                    <button class="donate-preset px-4 py-3 bg-zinc-800/50 border border-zinc-700 rounded-xl text-sm text-zinc-300 hover:border-accent/50 hover:text-accent transition-colors" data-amount="1">"$1"</button>
                    <button class="donate-preset px-4 py-3 bg-zinc-800/50 border border-zinc-700 rounded-xl text-sm text-zinc-300 hover:border-accent/50 hover:text-accent transition-colors" data-amount="5">"$5"</button>
                    <button class="donate-preset px-4 py-3 bg-zinc-800/50 border border-zinc-700 rounded-xl text-sm text-zinc-300 hover:border-accent/50 hover:text-accent transition-colors" data-amount="10">"$10"</button>
                    <button class="donate-preset px-4 py-3 bg-zinc-800/50 border border-zinc-700 rounded-xl text-sm text-zinc-300 hover:border-accent/50 hover:text-accent transition-colors" data-amount="50">"$50"</button>
                </div>
                <div class="flex gap-3 mb-4">
                    <div class="relative flex-1">
                        <span class="absolute left-4 top-1/2 -translate-y-1/2 text-sm text-zinc-500">"$"</span>
                        <input id="donate-amount" type="number" min="0.10" step="0.10" class="w-full pl-7 pr-4 py-2.5 bg-zinc-900 border border-zinc-700 rounded-xl text-sm text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-accent/50" placeholder="Custom amount (USD)" />
                    </div>
                    <input id="donate-message" type="text" class="flex-1 px-4 py-2.5 bg-zinc-900 border border-zinc-700 rounded-xl text-sm text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-accent/50" placeholder="Message (optional)" />
                </div>
                <div class="flex items-center justify-between">
                    <label class="flex items-center gap-2 text-sm text-zinc-400 cursor-pointer">
                        <input type="checkbox" id="donate-anon" class="checkbox checkbox-sm checkbox-accent" />
                        "Donate anonymously"
                    </label>
                    <button id="donate-btn" class="px-6 py-2.5 bg-accent hover:bg-accent-hover text-white text-sm font-medium rounded-xl transition-colors">"Donate"</button>
                </div>
                <div id="donate-error" class="hidden text-xs text-red-400 mt-2"></div>
                <div id="donate-success" class="hidden text-xs text-green-400 mt-2"></div>
            </div>

            // Guest one-time donation (shown when logged out) — no account required
            <div id="donate-login" class="hidden bg-surface-card border border-zinc-800 rounded-2xl p-6 mb-6 scroll-mt-24">
                <h2 class="text-base font-semibold text-zinc-200 mb-1">"Make a one-time donation"</h2>
                <p class="text-xs text-zinc-500 mb-4">"No account needed. Sign in afterwards with the same email to appear on the supporters wall."</p>
                <div class="grid grid-cols-4 gap-2 mb-3">
                    <button class="guest-preset px-4 py-3 bg-zinc-800/50 border border-zinc-700 rounded-xl text-sm text-zinc-300 hover:border-accent/50 hover:text-accent transition-colors" data-amount="5">"$5"</button>
                    <button class="guest-preset px-4 py-3 bg-zinc-800/50 border border-zinc-700 rounded-xl text-sm text-zinc-300 hover:border-accent/50 hover:text-accent transition-colors" data-amount="10">"$10"</button>
                    <button class="guest-preset px-4 py-3 bg-zinc-800/50 border border-zinc-700 rounded-xl text-sm text-zinc-300 hover:border-accent/50 hover:text-accent transition-colors" data-amount="25">"$25"</button>
                    <button class="guest-preset px-4 py-3 bg-zinc-800/50 border border-zinc-700 rounded-xl text-sm text-zinc-300 hover:border-accent/50 hover:text-accent transition-colors" data-amount="50">"$50"</button>
                </div>
                <div class="flex gap-3 mb-3">
                    <div class="relative flex-1">
                        <span class="absolute left-4 top-1/2 -translate-y-1/2 text-sm text-zinc-500">"$"</span>
                        <input id="guest-amount" type="number" min="1" class="w-full pl-7 pr-4 py-2.5 bg-zinc-900 border border-zinc-700 rounded-xl text-sm text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-accent/50" placeholder="Amount (USD)" />
                    </div>
                    <input id="guest-email" type="email" class="flex-1 px-4 py-2.5 bg-zinc-900 border border-zinc-700 rounded-xl text-sm text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-accent/50" placeholder="Email (for your receipt)" />
                </div>
                <input id="guest-message" type="text" class="w-full px-4 py-2.5 bg-zinc-900 border border-zinc-700 rounded-xl text-sm text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-accent/50 mb-3" placeholder="Message (optional)" />
                <div class="flex items-center justify-between">
                    <label class="flex items-center gap-2 text-sm text-zinc-400 cursor-pointer">
                        <input type="checkbox" id="guest-anon" class="checkbox checkbox-sm checkbox-accent" />
                        "Donate anonymously"
                    </label>
                    <button id="guest-donate-btn" class="px-6 py-2.5 bg-accent hover:bg-accent-hover text-white text-sm font-medium rounded-xl transition-colors">"Donate with card"</button>
                </div>
                <div id="guest-error" class="hidden text-xs text-red-400 mt-2"></div>
                <p class="text-xs text-zinc-500 mt-3 text-center">"Already have an account? "<a href="/login" class="text-accent hover:text-accent-hover">"Sign in to donate from your balance"</a></p>
            </div>

            // Other ways to give
            <div class="text-center mb-8">
                <a href="https://github.com/sponsors/renzora" target="_blank" rel="noopener noreferrer" class="inline-flex items-center gap-2 text-sm text-zinc-400 hover:text-white transition-colors">
                    <i class="ph ph-github-logo text-base"></i>"Prefer GitHub? Sponsor us there"
                </a>
            </div>

            // Recognition tiers
            <h2 class="text-xl font-bold text-center text-zinc-100 mb-1">"Recognition Tiers"</h2>
            <p class="text-xs text-zinc-500 text-center mb-6">"Based on how much you donate in a calendar month. Click a tier to donate that amount."</p>
            <div id="tier-grid" class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3 mb-4"></div>
            <div class="text-center mb-12">
                <button onclick="toggleCorporate()" class="px-5 py-2.5 rounded-xl text-sm font-medium bg-zinc-800/50 border border-zinc-700 text-zinc-200 hover:border-accent/50 transition-colors">"Corporate Tiers"</button>
                <div id="corp-grid" class="hidden grid grid-cols-1 sm:grid-cols-3 gap-3 mt-4 text-left"></div>
            </div>

            // Sponsor listing editor
            <div id="sponsor-editor" class="hidden bg-surface-card border border-zinc-800 rounded-2xl p-6 mb-12">
                <h2 class="text-base font-semibold text-zinc-200 mb-1">"Your Supporter Listing"</h2>
                <p class="text-xs text-zinc-500 mb-4" id="sponsor-status"></p>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 mb-3">
                    <input id="sponsor-name" type="text" maxlength="64" placeholder="Display name (defaults to username)"
                        class="px-4 py-2.5 bg-zinc-900 border border-zinc-700 rounded-xl text-sm text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-accent/50" />
                    <input id="sponsor-url" type="url" placeholder="Website link (https://...)"
                        class="px-4 py-2.5 bg-zinc-900 border border-zinc-700 rounded-xl text-sm text-zinc-200 placeholder:text-zinc-600 focus:outline-none focus:border-accent/50" />
                </div>
                <div id="sponsor-logo-row" class="hidden items-center gap-3 mb-3">
                    <img id="sponsor-logo-preview" class="hidden w-12 h-12 rounded-lg object-contain bg-zinc-900 border border-zinc-800" />
                    <label class="inline-flex items-center gap-2 px-4 py-2 rounded-xl text-xs font-medium bg-zinc-800/50 border border-zinc-700 text-zinc-300 hover:border-accent/50 cursor-pointer transition-colors">
                        <i class="ph ph-image"></i>"Upload logo (max 1MB)"
                        <input id="sponsor-logo-file" type="file" accept="image/*" class="hidden" />
                    </label>
                </div>
                <div class="flex items-center justify-between">
                    <label class="flex items-center gap-2 text-xs text-zinc-400 cursor-pointer">
                        <input type="checkbox" id="sponsor-hidden" class="checkbox checkbox-sm checkbox-accent" />
                        "Hide me from the supporters wall"
                    </label>
                    <button id="sponsor-save" class="px-5 py-2 bg-accent hover:bg-accent-hover text-white text-xs font-medium rounded-xl transition-colors">"Save listing"</button>
                </div>
                <div id="sponsor-msg" class="hidden text-xs mt-2"></div>
            </div>

            // Supporters wall
            <h2 class="text-2xl font-bold text-center text-zinc-100 mb-2">"This Month's Supporters"</h2>
            <div id="sponsor-wall" class="mb-10">
                <div class="flex justify-center py-4"><span class="loading loading-spinner loading-sm text-accent"></span></div>
            </div>

            // Past donators
            <div id="past-donors-section" class="hidden mb-14">
                <h3 class="text-lg font-bold text-center text-zinc-300 mb-4">"Past Donators"</h3>
                <p id="past-donors" class="text-[13px] text-zinc-500 leading-relaxed text-center max-w-3xl mx-auto"></p>
            </div>

            // Donor leaderboard + badges
            <div class="border-t border-zinc-800 pt-10">
                <div class="bg-surface-card border border-zinc-800 rounded-2xl p-6">
                    <h2 class="text-base font-semibold text-zinc-200 mb-4">"Top Donors (all-time)"</h2>
                    <div id="leaderboard" class="space-y-2">
                        <div class="flex justify-center py-4"><span class="loading loading-spinner loading-sm text-accent"></span></div>
                    </div>
                </div>

                <div class="mt-8 grid grid-cols-4 gap-3">
                    <div class="text-center p-4 bg-surface-card border border-zinc-800 rounded-xl">
                        <div class="text-2xl mb-1" style="color: #cd7f32">"♥"</div>
                        <div class="text-xs font-medium text-zinc-300">"Bronze"</div>
                        <div class="text-[10px] text-zinc-500">"$10+ all-time"</div>
                    </div>
                    <div class="text-center p-4 bg-surface-card border border-zinc-800 rounded-xl">
                        <div class="text-2xl mb-1" style="color: #c0c0c0">"♥"</div>
                        <div class="text-xs font-medium text-zinc-300">"Silver"</div>
                        <div class="text-[10px] text-zinc-500">"$50+ all-time"</div>
                    </div>
                    <div class="text-center p-4 bg-surface-card border border-zinc-800 rounded-xl">
                        <div class="text-2xl mb-1" style="color: #ffd700">"♥"</div>
                        <div class="text-xs font-medium text-zinc-300">"Gold"</div>
                        <div class="text-[10px] text-zinc-500">"$100+ all-time"</div>
                    </div>
                    <div class="text-center p-4 bg-surface-card border border-zinc-800 rounded-xl">
                        <div class="text-2xl mb-1" style="color: #e5e4e2">"♥"</div>
                        <div class="text-xs font-medium text-zinc-300">"Platinum"</div>
                        <div class="text-[10px] text-zinc-500">"$500+ all-time"</div>
                    </div>
                </div>
            </div>
        </section>

        <script>
        r##"
        // Tier ladder, thresholds are month-to-date donation totals in credits
        // (what the API compares against); the page shows them as dollars.
        var TIERS = [
            { slug: 'bronze',   name: 'Bronze',   credits: 50,   color: '#cd7f32', perks: [] },
            { slug: 'silver',   name: 'Silver',   credits: 100,  color: '#c0c0c0', perks: [] },
            { slug: 'gold',     name: 'Gold',     credits: 250,  color: '#ffd700', perks: ['Name on wall'] },
            { slug: 'platinum', name: 'Platinum', credits: 500,  color: '#e5e4e2', perks: ['Name on wall'] },
            { slug: 'titanium', name: 'Titanium', credits: 1000, color: '#9ba1a6', perks: ['Name + link'] },
            { slug: 'diamond',  name: 'Diamond',  credits: 2500, color: '#7dd3fc', perks: ['Logo + link'] }
        ];
        var CORP_TIERS = [
            { slug: 'corp_bronze', name: 'Corporate Bronze', credits: 5000,  color: '#cd7f32', perks: ['Large logo', 'Link'] },
            { slug: 'corp_silver', name: 'Corporate Silver', credits: 10000, color: '#c0c0c0', perks: ['Large logo', 'Link'] },
            { slug: 'corp_gold',   name: 'Corporate Gold',   credits: 25000, color: '#ffd700', perks: ['Largest logo', 'Top billing'] }
        ];
        var WALL_ORDER = ['corp_gold', 'corp_silver', 'corp_bronze', 'diamond', 'titanium', 'platinum', 'gold', 'silver', 'bronze', 'supporter'];
        var TIER_NAMES = { supporter: { name: 'Supporters', credits: 0, color: '#a1a1aa' } };
        TIERS.concat(CORP_TIERS).forEach(function(t) { TIER_NAMES[t.slug] = t; });

        var token = document.cookie.match('(^|;)\\s*token\\s*=\\s*([^;]+)')?.pop();

        // Every donation figure from the API is credits (1 credit = $0.10).
        // usd() is for whole-dollar thresholds ("$25"); rzMoney() for amounts.
        function usd(c) { return '$' + (c * 0.1).toLocaleString('en-US', {maximumFractionDigits: 0}); }
        var rzMoney = window.rzMoney || function(cr) { return ((cr || 0) / 10).toLocaleString('en-US', { style: 'currency', currency: 'USD' }); };
        function esc(t) { var d = document.createElement('div'); d.textContent = t || ''; return d.innerHTML; }

        function tierCard(t) {
            var perkChips = t.perks.map(function(p) {
                return '<span class="px-2 py-0.5 rounded-full border border-zinc-700 text-[10px] text-zinc-400">' + p + '</span>';
            }).join(' ');
            return '<button onclick="pickTier(' + t.credits + ')" class="text-left p-5 bg-white/[0.02] border border-zinc-800/70 rounded-2xl hover:border-accent/50 transition-all">' +
                '<div class="flex items-center gap-3">' +
                    '<div class="w-10 h-10 rounded-xl flex items-center justify-center border" style="border-color:' + t.color + '40; background:' + t.color + '14">' +
                        '<i class="ph ph-medal text-xl" style="color:' + t.color + '"></i>' +
                    '</div>' +
                    '<div><div class="text-lg font-bold" style="color:' + t.color + '">' + t.name + '</div>' +
                    '<div class="text-xs text-zinc-400">' + usd(t.credits) + '+ a month</div></div>' +
                '</div>' +
                (perkChips ? '<div class="flex flex-wrap gap-1.5 mt-3">' + perkChips + '</div>' : '') +
            '</button>';
        }

        function toggleCorporate() { document.getElementById('corp-grid').classList.toggle('hidden'); }

        function pickTier(credits) {
            var input = document.getElementById('donate-amount');
            if (!input) { window.location.href = '/login'; return; }
            input.value = (credits / 10).toFixed(2); // the box is dollars
            document.getElementById('donate-form').scrollIntoView({ behavior: 'smooth', block: 'center' });
            input.focus();
        }

        document.getElementById('tier-grid').innerHTML = TIERS.map(tierCard).join('');
        document.getElementById('corp-grid').innerHTML = CORP_TIERS.map(tierCard).join('');

        (async function init() {
            fetch('/api/credits/donate/sponsors').then(r => r.json()).then(data => {
                var s = data.stats || {};
                document.getElementById('stat-month').textContent = rzMoney(s.this_month || 0);
                document.getElementById('stat-donors').textContent = (s.donors || 0).toLocaleString();
                document.getElementById('stat-alltime').textContent = rzMoney(s.all_time || 0);
                renderGoal(data.goal);
                renderWall(data.sponsors || []);
                renderPastDonors(data.past_donors || []);
            }).catch(() => {
                document.getElementById('sponsor-wall').innerHTML = '<p class="text-sm text-zinc-500 text-center py-4">Failed to load supporters.</p>';
            });

            fetch('/api/credits/donate/leaderboard').then(r => r.json()).then(data => {
                var el = document.getElementById('leaderboard');
                if (!Array.isArray(data) || data.length === 0) {
                    el.innerHTML = '<p class="text-sm text-zinc-500 text-center py-4">No donations yet. Be the first!</p>';
                    return;
                }
                el.innerHTML = data.map(function(d, i) {
                    var medal = i === 0 ? '🥇' : i === 1 ? '🥈' : i === 2 ? '🥉' : (i + 1) + '.';
                    var name = d.username || 'Anonymous';
                    return '<div class="flex items-center gap-3 py-2.5 px-3 ' + (i < 3 ? 'bg-accent/5 border border-accent/10' : 'bg-zinc-800/30') + ' rounded-lg">' +
                        '<span class="text-base w-8 text-center">' + medal + '</span>' +
                        '<div class="w-8 h-8 rounded-full bg-zinc-800 flex items-center justify-center text-xs font-bold text-zinc-400">' + esc(name[0].toUpperCase()) + '</div>' +
                        '<span class="flex-1 text-sm text-zinc-200">' + esc(name) + '</span>' +
                        '<span class="text-sm font-medium text-accent">' + rzMoney(d.total || 0) + '</span>' +
                    '</div>';
                }).join('');
            }).catch(() => {});

            if (token) {
                document.getElementById('donate-form').classList.remove('hidden');
                loadSponsorEditor();
            } else {
                document.getElementById('donate-login').classList.remove('hidden');
            }

            document.querySelectorAll('.donate-preset').forEach(function(btn) {
                btn.addEventListener('click', function() {
                    document.getElementById('donate-amount').value = btn.dataset.amount;
                    document.querySelectorAll('.donate-preset').forEach(b => b.classList.remove('border-accent', 'text-accent'));
                    btn.classList.add('border-accent', 'text-accent');
                });
            });

            document.getElementById('donate-btn')?.addEventListener('click', async function() {
                // Typed in dollars; the API takes credits.
                var amount = Math.round(parseFloat(document.getElementById('donate-amount').value) * 10);
                var message = document.getElementById('donate-message').value;
                var anonymous = document.getElementById('donate-anon').checked;
                var errorEl = document.getElementById('donate-error');
                var successEl = document.getElementById('donate-success');
                errorEl.classList.add('hidden');
                successEl.classList.add('hidden');
                if (!amount || amount < 1) { errorEl.textContent = 'Enter an amount'; errorEl.classList.remove('hidden'); return; }

                var res = await fetch('/api/credits/donate', {
                    method: 'POST',
                    headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
                    body: JSON.stringify({ amount: amount, message: message, anonymous: anonymous })
                });
                var data = await res.json();
                if (data.ok) {
                    var msg = 'Thank you! You donated ' + rzMoney(amount) + '. Total: ' + rzMoney(data.total_donated || 0);
                    if (data.new_badges && data.new_badges.length) {
                        msg += ',🏅 You earned the ' + data.new_badges.map(function(b) { return b.name; }).join(' and ') + ' badge' + (data.new_badges.length > 1 ? 's' : '') + '!';
                    }
                    successEl.textContent = msg;
                    successEl.classList.remove('hidden');
                    document.getElementById('donate-amount').value = '';
                    document.getElementById('donate-message').value = '';
                    fireConfetti();
                    setTimeout(function() { window.location.reload(); }, 2500);
                } else {
                    errorEl.textContent = data.error || 'Failed to donate';
                    errorEl.classList.remove('hidden');
                }
            });

            // ── Guest (no-account) one-time donation ──
            document.querySelectorAll('.guest-preset').forEach(function(btn) {
                btn.addEventListener('click', function() {
                    document.getElementById('guest-amount').value = btn.dataset.amount;
                    document.querySelectorAll('.guest-preset').forEach(b => b.classList.remove('border-accent', 'text-accent'));
                    btn.classList.add('border-accent', 'text-accent');
                });
            });
            document.getElementById('guest-donate-btn')?.addEventListener('click', async function() {
                var amount = parseInt(document.getElementById('guest-amount').value);
                var email = document.getElementById('guest-email').value.trim();
                var message = document.getElementById('guest-message').value;
                var anonymous = document.getElementById('guest-anon').checked;
                var errorEl = document.getElementById('guest-error');
                errorEl.classList.add('hidden');
                if (!amount || amount < 1) { errorEl.textContent = 'Enter an amount in dollars'; errorEl.classList.remove('hidden'); return; }
                if (!email || email.indexOf('@') < 1) { errorEl.textContent = 'Enter a valid email'; errorEl.classList.remove('hidden'); return; }
                var btn = this;
                btn.disabled = true; btn.textContent = 'Redirecting...';
                try {
                    var res = await fetch('/api/credits/donate/checkout', {
                        method: 'POST',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({ amount_usd: amount, email: email, message: message, anonymous: anonymous })
                    });
                    var data = await res.json();
                    if (res.ok && data.checkout_url) { window.location.href = data.checkout_url; return; }
                    errorEl.textContent = data.error || 'Could not start checkout'; errorEl.classList.remove('hidden');
                } catch (e) {
                    errorEl.textContent = 'Something went wrong. Please try again.'; errorEl.classList.remove('hidden');
                }
                btn.disabled = false; btn.textContent = 'Donate with card';
            });

            // Returning from Stripe: thank them and nudge sign-up for the wall.
            if (new URLSearchParams(window.location.search).get('donated') === '1') {
                var thx = document.getElementById('donate-thanks');
                if (thx) { thx.classList.remove('hidden'); thx.scrollIntoView({ behavior: 'smooth', block: 'center' }); }
                if (typeof fireConfetti === 'function') fireConfetti();
            }
        })();

        function renderGoal(goal) {
            if (!goal || !goal.enabled) return;
            document.getElementById('goal-card').classList.remove('hidden');
            document.getElementById('goal-title').textContent = goal.title || 'Community Goal';
            document.getElementById('goal-current').textContent = rzMoney(goal.current || 0);
            document.getElementById('goal-target').textContent = usd(goal.target || 0);
            document.getElementById('goal-desc').textContent = goal.description || '';
            var pct = goal.percent || 0;
            document.getElementById('goal-percent').textContent = pct + '%';
            setTimeout(function() { document.getElementById('goal-bar').style.width = Math.min(100, pct) + '%'; }, 100);
        }

        function renderWall(sponsors) {
            var el = document.getElementById('sponsor-wall');
            if (!sponsors.length) {
                el.innerHTML = '<p class="text-sm text-zinc-500 text-center py-4">No donations yet this month, be the first on the wall!</p>';
                return;
            }
            var byTier = {};
            sponsors.forEach(function(s) { (byTier[s.tier] = byTier[s.tier] || []).push(s); });
            var linkOpen = function(s, cls) {
                return s.url
                    ? '<a href="' + esc(s.url) + '" target="_blank" rel="noopener nofollow sponsored" class="' + cls + '">'
                    : '<span class="' + cls + '">';
            };
            var html = '';
            WALL_ORDER.forEach(function(slug) {
                var group = byTier[slug];
                if (!group) return;
                var t = TIER_NAMES[slug];
                var isCorp = slug.indexOf('corp_') === 0;
                html += '<div class="text-center mb-10">';
                html += '<h3 class="text-lg font-bold text-zinc-100">' + t.name + '</h3>';
                if (t.credits > 0) html += '<p class="text-xs text-zinc-500 mb-4">' + usd(t.credits) + '+ this month</p>';
                else html += '<p class="text-xs text-zinc-500 mb-4">This month</p>';

                if (isCorp) {
                    html += '<div class="flex flex-wrap items-center justify-center gap-6">';
                    group.forEach(function(s) {
                        html += linkOpen(s, 'hover:opacity-80 transition-opacity');
                        if (s.logo_url) {
                            var h = slug === 'corp_gold' ? 'h-24 max-w-[420px]' : slug === 'corp_silver' ? 'h-20 max-w-[340px]' : 'h-16 max-w-[280px]';
                            html += '<img src="' + esc(s.logo_url) + '" alt="' + esc(s.name) + '" title="' + esc(s.name) + '" class="' + h + ' object-contain">';
                        } else { html += '<span class="text-2xl font-bold text-zinc-100">' + esc(s.name) + '</span>'; }
                        html += '</a>';
                    });
                    html += '</div>';
                } else if (slug === 'diamond') {
                    html += '<div class="flex flex-wrap items-center justify-center gap-x-6 gap-y-4">';
                    group.forEach(function(s) {
                        html += linkOpen(s, 'hover:opacity-80 transition-opacity');
                        if (s.logo_url) html += '<img src="' + esc(s.logo_url) + '" alt="' + esc(s.name) + '" title="' + esc(s.name) + '" class="h-10 max-w-[180px] object-contain">';
                        else html += '<span class="text-base font-medium text-accent">' + esc(s.name) + '</span>';
                        html += '</a>';
                    });
                    html += '</div>';
                } else if (slug === 'titanium') {
                    html += '<div class="flex flex-wrap justify-center gap-x-5 gap-y-2">';
                    group.forEach(function(s) { html += linkOpen(s, 'text-[15px] text-accent hover:text-accent-hover transition-colors') + esc(s.name) + '</a>'; });
                    html += '</div>';
                } else {
                    var cls = (slug === 'platinum' || slug === 'gold') ? 'text-[14px] text-zinc-300' : 'text-[13px] text-zinc-400';
                    html += '<div class="flex flex-wrap justify-center gap-x-4 gap-y-1.5 max-w-2xl mx-auto">';
                    group.forEach(function(s) { html += '<span class="' + cls + '">' + esc(s.name) + '</span>'; });
                    html += '</div>';
                }
                html += '</div>';
            });
            el.innerHTML = html;
        }

        function renderPastDonors(past) {
            if (!past.length) return;
            document.getElementById('past-donors-section').classList.remove('hidden');
            document.getElementById('past-donors').innerHTML =
                past.map(function(d) { return esc(d.name); }).join('<span class="text-zinc-700"> · </span>');
        }

        async function loadSponsorEditor() {
            try {
                var res = await fetch('/api/credits/donate/sponsor-profile', { headers: { 'Authorization': 'Bearer ' + token } });
                if (!res.ok) return;
                var data = await res.json();
                if (!data.listed) return; // hasn't donated yet
                document.getElementById('sponsor-editor').classList.remove('hidden');
                var t = data.tier ? TIER_NAMES[data.tier] : null;
                var status = data.month_total > 0
                    ? 'You have donated ' + rzMoney(data.month_total) + ' this month' + (t ? ' (' + t.name + ' tier)' : '') + '. Customize your wall listing.'
                    : 'You are a past donator. Donate again this month to return to the wall, set up your listing here.';
                if (!data.link_eligible) status += ' Links show from Titanium ($100/mo); logos from Diamond ($250/mo).';
                document.getElementById('sponsor-status').textContent = status;
                if (data.profile) {
                    document.getElementById('sponsor-name').value = data.profile.display_name || '';
                    document.getElementById('sponsor-url').value = data.profile.website_url || '';
                    document.getElementById('sponsor-hidden').checked = !!data.profile.hidden;
                    if (data.profile.logo_url) {
                        var img = document.getElementById('sponsor-logo-preview');
                        img.src = data.profile.logo_url;
                        img.classList.remove('hidden');
                    }
                }
                if (data.logo_eligible) {
                    var row = document.getElementById('sponsor-logo-row');
                    row.classList.remove('hidden');
                    row.classList.add('flex');
                }
            } catch(e) {}
        }

        function sponsorMsg(ok, text) {
            var el = document.getElementById('sponsor-msg');
            el.textContent = text;
            el.className = 'text-xs mt-2 ' + (ok ? 'text-green-400' : 'text-red-400');
        }

        document.getElementById('sponsor-save')?.addEventListener('click', async function() {
            var res = await fetch('/api/credits/donate/sponsor-profile', {
                method: 'PUT',
                headers: { 'Authorization': 'Bearer ' + token, 'Content-Type': 'application/json' },
                body: JSON.stringify({
                    display_name: document.getElementById('sponsor-name').value,
                    website_url: document.getElementById('sponsor-url').value,
                    hidden: document.getElementById('sponsor-hidden').checked
                })
            });
            var data = await res.json();
            if (res.ok) sponsorMsg(true, 'Saved! The wall updates immediately.');
            else sponsorMsg(false, data.error || 'Failed to save');
        });

        document.getElementById('sponsor-logo-file')?.addEventListener('change', async function() {
            var file = this.files[0];
            if (!file) return;
            if (file.size > 1024 * 1024) { sponsorMsg(false, 'Logo must be under 1MB'); return; }
            var fd = new FormData();
            fd.append('logo', file);
            var res = await fetch('/api/credits/donate/sponsor-logo', {
                method: 'PUT', headers: { 'Authorization': 'Bearer ' + token }, body: fd
            });
            var data = await res.json();
            if (res.ok) {
                var img = document.getElementById('sponsor-logo-preview');
                img.src = data.logo_url;
                img.classList.remove('hidden');
                sponsorMsg(true, 'Logo uploaded!');
            } else { sponsorMsg(false, data.error || 'Upload failed'); }
        });

        function fireConfetti() {
            var colors = ['#6366f1', '#818cf8', '#a78bfa', '#22c55e', '#f59e0b', '#ec4899', '#06b6d4'];
            var container = document.createElement('div');
            container.style.cssText = 'position:fixed;inset:0;pointer-events:none;z-index:9999;overflow:hidden';
            document.body.appendChild(container);
            for (var i = 0; i < 80; i++) {
                var p = document.createElement('div');
                var size = Math.random() * 8 + 4;
                var x = Math.random() * 100;
                var color = colors[Math.floor(Math.random() * colors.length)];
                var delay = Math.random() * 0.3;
                var drift = (Math.random() - 0.5) * 200;
                var shape = Math.random() > 0.5 ? '50%' : '0';
                p.style.cssText = 'position:absolute;top:-10px;left:' + x + '%;width:' + size + 'px;height:' + size + 'px;background:' + color + ';border-radius:' + shape + ';opacity:0.9;animation:confettiFall ' + (1.5 + Math.random()) + 's ease-out ' + delay + 's forwards';
                p.style.setProperty('--drift', drift + 'px');
                container.appendChild(p);
            }
            setTimeout(function() { container.remove(); }, 3000);
        }
        "##
        </script>
        <style>
            r#"
            @keyframes confettiFall {
                0% { transform: translateY(0) translateX(0) rotate(0deg); opacity: 1; }
                100% { transform: translateY(100vh) translateX(var(--drift, 0px)) rotate(720deg); opacity: 0; }
            }
            "#
        </style>
    }
}
