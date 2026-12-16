"""Builds the static site in docs/ (GitHub Pages serves it; files starting with _ are ignored).

    python docs/_build.py

Edit the content below, run it, commit the generated .html files.
"""
import json
from pathlib import Path

ROOT = Path(__file__).parent
SITE = "https://0xramm.github.io/3rdScreen/"
REPO = "https://github.com/0xramm/3rdScreen"
EXE = REPO + "/releases/latest/download/3rdScreen.exe"
VERSION = "2.0.1"


def page(path, title, description, body, depth, extra_ld=()):
    up = "../" * depth
    url = SITE + path
    ld = "".join(
        f'<script type="application/ld+json">{json.dumps(x, ensure_ascii=False)}</script>\n' for x in extra_ld
    )
    html = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{url}">
<link rel="icon" href="{up}logo.svg" type="image/svg+xml">
<link rel="stylesheet" href="{up}style.css">
<meta name="theme-color" content="#0b1220">
<meta property="og:type" content="website">
<meta property="og:site_name" content="3rdScreen">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{url}">
<meta property="og:image" content="{SITE}img/og.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="3rdScreen: share multiple monitors at once">
<meta name="twitter:card" content="summary_large_image">
{ld}</head>
<body>
<div class="wrap">
  <header class="top">
    <a class="brand" href="{up}./"><img src="{up}logo.svg" alt="" width="32" height="32">3rdScreen</a>
    <nav aria-label="Main">
      <a href="{up}#guides">Guides</a>
      <a href="{up}#compare">Compare</a>
      <a href="{up}#faq">FAQ</a>
      <a href="{REPO}">GitHub</a>
    </nav>
  </header>
  <main>
{body}
  </main>
  <footer>
    <span>3rdScreen v{VERSION} · free, MIT-licensed Windows app by 0xramm</span>
    <span><a href="{REPO}">Source on GitHub</a> · <a href="{REPO}/releases/latest">All downloads</a></span>
  </footer>
</div>
</body>
</html>
"""
    out = ROOT / path / "index.html" if path else ROOT / "index.html"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(html, encoding="utf-8")


def download_box(up):
    return f"""<div class="download-box">
  <p><strong>Get 3rdScreen for Windows</strong>Free, a single portable .exe, Windows 10 and 11.</p>
  <a class="btn primary" href="{EXE}">Download 3rdScreen.exe</a>
</div>"""


def shot(up, caption):
    return f"""<figure class="shot">
  <img src="{up}img/3rdscreen-app.png" width="1240" height="836" loading="lazy"
       alt="The 3rdScreen window: Display 1 and Display 2 ticked and placed side by side on the canvas, with the output size setting and the Start shared view button">
  <figcaption>{caption}</figcaption>
</figure>"""


SETUP_STEPS = """<li><strong>Download and open 3rdScreen.</strong> It's a single <code>.exe</code>; there's nothing to install.</li>
<li><strong>Tick the monitors you want to share</strong> under <em>1 Choose displays</em>. Each one keeps its real resolution.</li>
<li><strong>Pick a layout</strong> from <em>Layout templates</em> (Side by side, Stacked, Grid…) or drag the boxes yourself.</li>"""

# ---------------------------------------------------------------- guides
GUIDES = [
    {
        "slug": "discord",
        "nav": "Discord",
        "title": "How to Stream Two Monitors at Once on Discord",
        "desc": "Share two or more monitors in one Discord stream: combine them into one window with 3rdScreen, match Discord's stream quality, and keep text readable.",
        "summary": "Stream two or more monitors in one Go Live.",
        "body": lambda up: f"""
<p>Discord's screen share sends <strong>one screen or one app window</strong> at a time. To show
two monitors together, combine them into a single window with 3rdScreen and share that window.</p>

<h2>What you need</h2>
<ul>
  <li>Windows 10 or 11 and the Discord desktop app.</li>
  <li>3rdScreen (free).</li>
  <li>Know your Discord stream quality: free accounts stream at up to 720p; Nitro unlocks 1080p and higher.</li>
</ul>

<h2>Steps</h2>
<ol>
{SETUP_STEPS}
<li><strong>Set the output size to your Discord quality</strong> under <em>2 Output size</em>:
  <em>Discord 720p</em> on a free account, <em>Discord 1080p</em> or higher with Nitro.
  This is the step that keeps text readable.</li>
<li><strong>Click Start shared view.</strong> A window named <em>3rdScreen Output</em> opens behind your other windows.</li>
<li><strong>In Discord</strong>, join a voice channel or call and click <em>Share Your Screen</em>.
  Open the <em>Applications</em> tab and pick <em>3rdScreen Output</em>.</li>
<li><strong>Choose the same resolution</strong> in Discord's stream quality options as the preset you picked, then go live.</li>
</ol>
{shot(up, "Two monitors ticked and placed side by side. Next, pick the Discord preset under Output size.")}

<h2>Good to know</h2>
<div class="callout warn"><p><b>Sound:</b> when you share a window, Discord sends audio only from that app.
3rdScreen itself plays no sound, so a 3rdScreen stream can be silent. If viewers need to hear something,
share that app's window separately or use your microphone.</p></div>
<ul>
  <li><strong>You can rearrange while live.</strong> Moving or resizing boxes updates the stream immediately. Adding or removing displays needs a stop first, because it changes the window size.</li>
  <li><strong>The window stays behind everything.</strong> It refuses to minimize, because a minimized window freezes in Discord.</li>
  <li><strong>Two 1080p monitors in a 1080p stream</strong> are each shown at half size. Use a higher stream quality if you can, or share fewer monitors.</li>
</ul>

<h2>Troubleshooting</h2>
<h3>3rdScreen Output isn't in the Applications list</h3>
<p>Click <em>Start shared view</em> first; the window only exists while it's running. Then reopen Discord's share dialog.</p>
<h3>The stream is blurry</h3>
<p>The output size probably doesn't match the stream. See <a href="{up}guides/fix-blurry-screen-share/">how to fix blurry screen sharing</a>.</p>
{download_box(up)}
""",
    },
    {
        "slug": "google-meet",
        "nav": "Google Meet",
        "title": "How to Share Multiple Screens on Google Meet",
        "desc": "Present two or more monitors at the same time in Google Meet by sharing one combined window from 3rdScreen. Step by step, with settings and limits.",
        "summary": "Present several monitors as one window in Meet.",
        "body": lambda up: f"""
<p>Google Meet lets you present <strong>one screen, one window or one tab</strong>. To present two
monitors together, 3rdScreen merges them into one window, and you present that window.</p>

<h2>What you need</h2>
<ul>
  <li>Windows 10 or 11 with Chrome or Edge (Meet runs in the browser).</li>
  <li>3rdScreen (free).</li>
</ul>

<h2>Steps</h2>
<ol>
{SETUP_STEPS}
<li><strong>Set the output size to <em>Discord 1080p (1920×1080)</em>.</strong> The name says Discord, but 1920×1080 is also a good size for Meet: big enough for text and light on bandwidth.</li>
<li><strong>Click Start shared view.</strong> The <em>3rdScreen Output</em> window opens behind your other windows.</li>
<li><strong>In Meet</strong>, click <em>Present now</em> (or <em>Share screen</em>), choose <em>A window</em>, select <em>3rdScreen Output</em> and click <em>Share</em>.</li>
</ol>
{shot(up, "Two monitors side by side. Switch Output size to 1920×1080 before presenting in Meet.")}

<h2>Good to know</h2>
<div class="callout warn"><p><b>Sound:</b> browsers only share audio for a tab or the whole screen, not for a window.
Presenting <em>3rdScreen Output</em> sends no computer sound, so play anything viewers need to hear in a Chrome tab
and present that tab instead.</p></div>
<ul>
  <li><strong>Meet adjusts quality to the connection.</strong> On a slow network small text drops first. A 1920×1080 output with <em>Sharpen text</em> on holds up best.</li>
  <li><strong>Don't present the Meet tab's own screen.</strong> If the Meet browser window is on a monitor you're sharing, viewers see a mirror-in-a-mirror. Move Meet to a monitor you aren't sharing, or untick that monitor.</li>
</ul>

<h2>Troubleshooting</h2>
<h3>The window list in Meet is empty or old</h3>
<p>Start the shared view before you click <em>Present now</em>. If you started it afterwards, close and reopen the picker.</p>
{download_box(up)}
""",
    },
    {
        "slug": "zoom",
        "nav": "Zoom",
        "title": "How to Share Two Monitors on Zoom",
        "desc": "Share two or more monitors at once in a Zoom meeting with one combined window. Includes Zoom's sound and video-optimization settings for sharp text.",
        "summary": "Share several monitors in a Zoom meeting.",
        "body": lambda up: f"""
<p>Zoom's <em>Share Screen</em> picks one screen or one window. With 3rdScreen you share
<strong>one window that contains all of your selected monitors</strong>, laid out the way you choose.</p>

<h2>What you need</h2>
<ul>
  <li>Windows 10 or 11 and the Zoom desktop app.</li>
  <li>3rdScreen (free).</li>
</ul>

<h2>Steps</h2>
<ol>
{SETUP_STEPS}
<li><strong>Set the output size to 1920×1080</strong> (the <em>Discord 1080p</em> preset).</li>
<li><strong>Click Start shared view.</strong></li>
<li><strong>In Zoom</strong>, click <em>Share Screen</em>, pick the <em>3rdScreen Output</em> window on the <em>Basic</em> tab, and click <em>Share</em>.</li>
</ol>
{shot(up, "Two monitors combined; Zoom shares them as one window.")}

<h2>Zoom settings that matter</h2>
<ul>
  <li><strong>Share sound:</strong> tick <em>Share sound</em> in the share dialog if viewers should hear your computer. Zoom sends system audio, so this works with a window share.</li>
  <li><strong>Optimize for video clip:</strong> leave it <em>off</em> for code, documents and slides. It trades sharpness for smoother motion.</li>
</ul>

<h2>Good to know</h2>
<ul>
  <li><strong>This is different from Zoom's "share multiple screens" option.</strong> That setting lets several participants share at once. 3rdScreen combines <em>your</em> monitors into one share.</li>
  <li><strong>Moving boxes while sharing works.</strong> Adding or removing monitors needs a quick stop and start.</li>
</ul>
{download_box(up)}
""",
    },
    {
        "slug": "teams",
        "nav": "Microsoft Teams",
        "title": "How to Share Multiple Monitors in Microsoft Teams",
        "desc": "Share two or more monitors in a Microsoft Teams meeting as one window. How to set it up, include computer sound, and keep text readable.",
        "summary": "Share several monitors in a Teams meeting.",
        "body": lambda up: f"""
<p>Teams shares one screen or one window. To show two monitors together, 3rdScreen combines them into
one window and you share it like any other app.</p>

<h2>What you need</h2>
<ul>
  <li>Windows 10 or 11 and the Teams desktop app.</li>
  <li>3rdScreen (free).</li>
</ul>

<h2>Steps</h2>
<ol>
{SETUP_STEPS}
<li><strong>Set the output size to 1920×1080</strong> (the <em>Discord 1080p</em> preset).</li>
<li><strong>Click Start shared view.</strong></li>
<li><strong>In the Teams meeting</strong>, click <em>Share</em>, then pick <em>3rdScreen Output</em> from the <em>Window</em> list.</li>
</ol>
{shot(up, "3rdScreen with two monitors ready to share in Teams.")}

<h2>Good to know</h2>
<ul>
  <li><strong>Computer sound:</strong> switch on <em>Include sound</em> in the Teams share menu if viewers should hear your computer.</li>
  <li><strong>Work devices:</strong> some company PCs block apps that aren't installed by IT. 3rdScreen is a portable .exe, but your organization's policy still applies.</li>
</ul>
{download_box(up)}
""",
    },
    {
        "slug": "without-obs",
        "nav": "Without OBS",
        "title": "How to Stream Multiple Monitors Without OBS",
        "desc": "Show two or more monitors in one stream or meeting without setting up OBS scenes, sources or a virtual camera. When 3rdScreen is enough and when OBS is better.",
        "summary": "No scenes, sources or virtual camera.",
        "body": lambda up: f"""
<p>The usual way to put two monitors into one stream is OBS: a scene, a <em>Display Capture</em> source per
monitor, then a projector window or the virtual camera. It works, but it's a lot of setup if all you want is
<strong>"show both my screens"</strong>.</p>

<h2>The quicker way</h2>
<ol>
{SETUP_STEPS}
<li><strong>Pick an output size</strong> that matches where you're sharing (for Discord, its stream quality).</li>
<li><strong>Click Start shared view</strong> and share the <em>3rdScreen Output</em> window in Discord, Meet, Zoom or Teams.</li>
</ol>
{shot(up, "Tick the monitors, pick a layout, start. That's the whole setup.")}

<h2>3rdScreen or OBS?</h2>
<div class="table-wrap"><table>
<thead><tr><th scope="col">You want to…</th><th scope="col">Use</th></tr></thead>
<tbody>
<tr><th scope="row">Show two or more monitors in a call or Discord stream</th><td>3rdScreen</td></tr>
<tr><th scope="row">Set it up in under a minute, with no plugins or virtual camera</th><td>3rdScreen</td></tr>
<tr><th scope="row">Add a webcam overlay, alerts, scenes or transitions</th><td>OBS</td></tr>
<tr><th scope="row">Record to a file or stream straight to Twitch/YouTube</th><td>OBS</td></tr>
<tr><th scope="row">Mix several audio sources</th><td>OBS</td></tr>
</tbody></table></div>

<h2>How 3rdScreen does it</h2>
<p>It captures each monitor with the Windows <em>Desktop Duplication</em> API, scales and composites them on the
GPU with Direct2D, and draws the result into an ordinary window at up to 30 fps. No driver, no virtual camera,
no network connections.</p>
{download_box(up)}
""",
    },
    {
        "slug": "fix-blurry-screen-share",
        "nav": "Fix blurry sharing",
        "title": "How to Fix Blurry Discord Screen Sharing",
        "desc": "Why text looks blurry on Discord screen share, especially with two monitors, and how to fix it: match the stream resolution, avoid double scaling, sharpen text.",
        "summary": "Why text blurs on stream, and the fix.",
        "body": lambda up: f"""
<p>Blurry screen sharing almost always comes down to <strong>pixels being thrown away</strong>: the picture you
share is bigger than the stream, so it gets shrunk, then compressed.</p>

<h2>Why it happens</h2>
<ul>
  <li><strong>The shared picture is bigger than the stream.</strong> Two 1920×1080 monitors side by side are 3840 pixels wide.
    In a 720p stream that's shrunk to about a third of its size, and 12-point text becomes unreadable.</li>
  <li><strong>It's scaled twice.</strong> If the window is resized once on your PC and again by Discord, each pass softens it.</li>
  <li><strong>Video compression favors motion.</strong> When a lot moves on screen, the encoder spends its bits there and fine text suffers.</li>
</ul>

<h2>The fix, step by step</h2>
<ol>
<li><strong>Match the output to the stream.</strong> In 3rdScreen, set <em>Output size</em> to the preset for your Discord stream quality
  (720p free, 1080p/1440p/4K with Nitro). Discord then sends your picture without resizing it.</li>
<li><strong>Keep <em>Sharpen text for streaming</em> on.</strong> 3rdScreen shrinks your monitors once, with a high-quality filter, then
  sharpens edges slightly so text survives compression.</li>
<li><strong>Use the highest stream quality you have.</strong> Two monitors in 1440p stay far more readable than in 720p.</li>
<li><strong>Share fewer or smaller areas when text matters.</strong> One monitor at 100% beats two at 50%. Use <em>Real size (100%)</em> on the display that matters.</li>
<li><strong>Make text bigger at the source.</strong> Zooming your editor or browser to 125–150% helps more than any stream setting.</li>
</ol>
{shot(up, "Here the output is Native 3840×1080, so 3rdScreen warns that Discord will shrink it. Pick a Discord preset instead.")}

<h2>How much detail survives</h2>
<div class="table-wrap"><table>
<thead><tr><th scope="col">Two 1920×1080 monitors side by side, shared at…</th><th scope="col">Each monitor is shown at</th><th scope="col">Small text</th></tr></thead>
<tbody>
<tr><th scope="row">720p (1280×720)</th><td>640×360 (33%)</td><td>Hard to read</td></tr>
<tr><th scope="row">1080p (1920×1080)</th><td>960×540 (50%)</td><td>Readable if zoomed</td></tr>
<tr><th scope="row">1440p (2560×1440)</th><td>1280×720 (67%)</td><td>Readable</td></tr>
<tr><th scope="row">4K (3840×2160)</th><td>1920×1080 (100%)</td><td class="yes">Sharp</td></tr>
</tbody></table></div>
{download_box(up)}
""",
    },
]


def guide_pages():
    for g in GUIDES:
        up = "../../"
        others = "".join(
            f'<li><a href="{up}guides/{o["slug"]}/">{o["title"]}</a></li>' for o in GUIDES if o is not g
        )
        body = f"""<article>
  <p class="crumbs"><a href="{up}./">3rdScreen</a> › <a href="{up}#guides">Guides</a> › {g["nav"]}</p>
  <h1>{g["title"]}</h1>
{g["body"](up)}
  <div class="related"><h2>More guides</h2><ul>{others}</ul></div>
</article>"""
        ld = [
            {
                "@context": "https://schema.org",
                "@type": "TechArticle",
                "headline": g["title"],
                "description": g["desc"],
                "url": f"{SITE}guides/{g['slug']}/",
                "author": {"@type": "Person", "name": "0xramm"},
                "about": {"@type": "SoftwareApplication", "name": "3rdScreen", "operatingSystem": "Windows 10, Windows 11"},
            },
            {
                "@context": "https://schema.org",
                "@type": "BreadcrumbList",
                "itemListElement": [
                    {"@type": "ListItem", "position": 1, "name": "3rdScreen", "item": SITE},
                    {"@type": "ListItem", "position": 2, "name": g["nav"], "item": f"{SITE}guides/{g['slug']}/"},
                ],
            },
        ]
        page(f"guides/{g['slug']}/", f"{g['title']} | 3rdScreen", g["desc"], body, 2, ld)


# ---------------------------------------------------------------- home
FAQ = [
    ("How do I share multiple monitors at once on Discord?",
     "Run 3rdScreen, tick the monitors you want and click Start shared view. In Discord choose Share Your Screen, open Applications and pick 3rdScreen Output. All the selected monitors appear in one stream."),
    ("How do I share two screens simultaneously on Google Meet?",
     "In Meet, click Present now, choose A window and pick 3rdScreen Output. Both monitors are shown together in that one window."),
    ("Can I share multiple monitors on Zoom or Microsoft Teams?",
     "Yes. Pick the 3rdScreen Output window in Zoom's Share Screen dialog, or in Teams under Share, Window."),
    ("How do I stream two monitors without OBS?",
     "3rdScreen captures the monitors on the GPU and draws them into one window that any app can share. There are no scenes, sources or virtual camera to set up."),
    ("How do I share my entire extended desktop?",
     "Tick every display and keep the As in Windows template. The output is arranged exactly like Windows Settings, Display."),
    ("Does 3rdScreen need a virtual display driver?",
     "No. It uses the standard Windows Desktop Duplication API and a normal window. Nothing is installed or changed in Windows."),
    ("Does the viewer need to install 3rdScreen?",
     "No. Only the person sharing runs it. Viewers watch the normal Discord, Meet, Zoom or Teams share."),
    ("Text looks blurry on my stream. What should I do?",
     "Set the output size to the preset that matches your stream quality and keep Sharpen text for streaming on. A very wide window squeezed into a 720p stream is what makes text unreadable."),
    ("Is sound included?",
     "3rdScreen shares picture only. Zoom and Teams can add your computer sound with their own Share sound option. Discord and browser-based Meet send no app audio for a window share."),
]


def home():
    up = ""
    guides = "".join(
        f'<a href="guides/{g["slug"]}/"><b>{g["title"].replace("How to ", "")}</b><span>{g["summary"]}</span></a>'
        for g in GUIDES
    )
    faq = "".join(f"<details><summary>{q}</summary><p>{a}</p></details>" for q, a in FAQ)
    body = f"""
<div class="hero">
  <div>
    <p class="eyebrow">Multiple monitors. One window. One share.</p>
    <h1>Share Multiple Monitors at Once</h1>
    <p class="lead">3rdScreen shares two or more monitors at the same time on Discord, Google Meet, Zoom and Microsoft Teams.
      It merges your screens into a single window. Share that window, and everyone sees all of them.</p>
    <div class="cta">
      <a class="btn primary" href="{EXE}">Download for Windows</a>
      <a class="btn ghost" href="{REPO}">View source</a>
    </div>
    <p class="fine">Free · Windows 10 and 11 · single portable .exe · no OBS, no virtual display driver · v{VERSION}</p>
  </div>
  <svg class="diagram" viewBox="0 0 440 300" role="img" aria-labelledby="dgt">
    <title id="dgt">Two monitors flow into one 3rdScreen window, which is shared to a meeting</title>
    <defs>
      <linearGradient id="g1" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#2b88d8"/><stop offset="1" stop-color="#0b3f86"/></linearGradient>
      <linearGradient id="g2" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8af0ff"/><stop offset="1" stop-color="#1aa7ec"/></linearGradient>
    </defs>
    <g font-family="Segoe UI, system-ui, sans-serif" font-size="12" fill="#a3b0ca">
      <rect x="10" y="30" width="120" height="76" rx="8" fill="#16213a" stroke="#2b3a5e"/>
      <rect x="20" y="40" width="100" height="56" rx="4" fill="url(#g1)" opacity=".85"/>
      <text x="70" y="124" text-anchor="middle">Monitor 1</text>
      <rect x="10" y="160" width="120" height="76" rx="8" fill="#16213a" stroke="#2b3a5e"/>
      <rect x="20" y="170" width="100" height="56" rx="4" fill="url(#g2)" opacity=".85"/>
      <text x="70" y="254" text-anchor="middle">Monitor 2</text>
      <path class="flow" d="M134 68 C 170 68 170 132 200 140" stroke="#479ef5" stroke-width="2" fill="none"/>
      <path class="flow" d="M134 198 C 170 198 170 164 200 158" stroke="#479ef5" stroke-width="2" fill="none"/>
      <rect x="204" y="96" width="190" height="112" rx="12" fill="url(#g1)"/>
      <rect x="218" y="112" width="78" height="80" rx="6" fill="#fff"/>
      <rect x="302" y="112" width="78" height="80" rx="6" fill="url(#g2)"/>
      <text x="299" y="228" text-anchor="middle" fill="#eef2fb" font-weight="600">3rdScreen Output</text>
      <text x="299" y="246" text-anchor="middle">one window, shared in your meeting app</text>
    </g>
  </svg>
</div>

<section id="how" aria-labelledby="how-h">
  <h2 id="how-h">How to share multiple monitors at once</h2>
  <p class="sub">Three steps, the same in every app. Viewers don't install anything.</p>
  <div class="steps">
    <div class="step"><b>Choose displays</b><p>Tick the monitors you want to share. Each keeps its real resolution, even when they differ.</p></div>
    <div class="step"><b>Pick an output size</b><p>For Discord, pick the preset that matches your stream quality. The layout fits without stretching.</p></div>
    <div class="step"><b>Share one window</b><p>Click Start, then share the window named "3rdScreen Output" in Discord, Meet, Zoom or Teams.</p></div>
  </div>
  <div class="apps" aria-label="Works with">
    <span>Discord</span><span>Google Meet</span><span>Zoom</span><span>Microsoft Teams</span><span>Slack huddles</span><span>OBS Studio</span>
  </div>
</section>

<section aria-labelledby="shot-h">
  <h2 id="shot-h">The whole app is one window</h2>
  <p class="sub">Tick displays on the right, arrange them on the canvas, press Start. Layout templates, snapping, undo and keyboard nudging are built in.</p>
  {shot(up, "Two 1920×1080 monitors side by side, Sharpen text on, ready to start.")}
</section>

<section id="guides" aria-labelledby="guides-h">
  <h2 id="guides-h">Guides</h2>
  <p class="sub">Step-by-step instructions for each app, including sound, quality settings and limits.</p>
  <div class="guides">{guides}</div>
</section>

<section aria-labelledby="tech-h">
  <h2 id="tech-h">How it works</h2>
  <p class="sub">A small native app that does one job, entirely on your PC.</p>
  <div class="tech">
    <div><b>Native Rust app for Windows</b><p>A single portable executable with a Windows 11 Fluent interface. No runtime, no installer.</p></div>
    <div><b>DXGI Desktop Duplication</b><p>Each monitor is captured with the same Windows API that screen recorders use. No virtual display driver is added.</p></div>
    <div><b>GPU composition with Direct2D</b><p>Frames stay on the graphics card: copied, scaled with a high-quality filter and composited without passing through the CPU.</p></div>
    <div><b>30 fps, no frame queue</b><p>Capped at 30 fps with a one-frame swap chain, so the picture is never more than a frame old. Measured about 27 fps of new frames on an AMD Radeon 610M integrated GPU while the screen was changing.</p></div>
    <div><b>Local only</b><p>Makes no network connections. Your screens go only to the meeting app you share the window with.</p></div>
    <div><b>Nothing for viewers</b><p>People watching see an ordinary window share. Only the person sharing runs 3rdScreen.</p></div>
  </div>
</section>

<section id="compare" aria-labelledby="cmp-h">
  <h2 id="cmp-h">3rdScreen vs other ways to share several monitors</h2>
  <p class="sub">All three can work. They suit different jobs.</p>
  <div class="table-wrap"><table>
    <thead><tr><th scope="col"></th><th scope="col">3rdScreen</th><th scope="col">OBS (scene + projector or virtual camera)</th><th scope="col">Virtual display driver</th></tr></thead>
    <tbody>
      <tr><th scope="row">Shows several existing monitors in one share</th><td class="yes">Yes</td><td class="yes">Yes, after building a scene</td><td>No: it adds an extra empty screen you move windows onto</td></tr>
      <tr><th scope="row">Setup</th><td class="yes">Tick monitors, press Start</td><td>Scene, one capture source per monitor, projector or virtual camera</td><td>Install a driver, then arrange windows on the new screen</td></tr>
      <tr><th scope="row">Driver install</th><td class="yes">No</td><td class="yes">No</td><td>Yes</td></tr>
      <tr><th scope="row">Layout presets for multiple monitors</th><td class="yes">Yes, five templates</td><td>Manual</td><td>Not applicable</td></tr>
      <tr><th scope="row">Output sized for Discord stream quality</th><td class="yes">Built-in presets</td><td>Manual canvas settings</td><td>Set by the virtual screen's resolution</td></tr>
      <tr><th scope="row">Webcam overlay, scenes, recording</th><td>No</td><td class="yes">Yes</td><td>No</td></tr>
      <tr><th scope="row">Viewer needs to install anything</th><td class="yes">No</td><td class="yes">No</td><td class="yes">No</td></tr>
    </tbody>
  </table></div>
</section>

<section id="faq" aria-labelledby="faq-h">
  <h2 id="faq-h">Questions</h2>
  {faq}
</section>
"""
    ld = [
        {
            "@context": "https://schema.org",
            "@type": "SoftwareApplication",
            "name": "3rdScreen",
            "description": "An open-source Windows utility for sharing multiple monitors simultaneously through a single shareable window, in Discord, Google Meet, Zoom and Microsoft Teams.",
            "applicationCategory": "UtilitiesApplication",
            "operatingSystem": "Windows 10, Windows 11",
            "url": SITE,
            "downloadUrl": REPO + "/releases",
            "softwareVersion": VERSION,
            "screenshot": SITE + "img/3rdscreen-app.png",
            "isAccessibleForFree": True,
            "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
            "author": {"@type": "Person", "name": "0xramm", "url": "https://github.com/0xramm"},
            "codeRepository": REPO,
            "license": "https://opensource.org/licenses/MIT",
        },
        {
            "@context": "https://schema.org",
            "@type": "FAQPage",
            "mainEntity": [
                {"@type": "Question", "name": q, "acceptedAnswer": {"@type": "Answer", "text": a}} for q, a in FAQ
            ],
        },
    ]
    page(
        "",
        "3rdScreen: Share Multiple Monitors at Once",
        "Share multiple monitors simultaneously on Discord, Google Meet, Zoom and Microsoft Teams. A free Windows app that merges your screens into one shareable window. No OBS, no virtual display driver.",
        body,
        0,
        ld,
    )


def sitemap():
    urls = [SITE] + [f"{SITE}guides/{g['slug']}/" for g in GUIDES]
    items = "".join(f"  <url><loc>{u}</loc></url>\n" for u in urls)
    (ROOT / "sitemap.xml").write_text(
        f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n{items}</urlset>\n',
        encoding="utf-8",
    )


if __name__ == "__main__":
    home()
    guide_pages()
    sitemap()
    print("built", 1 + len(GUIDES), "pages")
