"""Generates the animated README headers, one per language.

Usage: python docs/assets/build-headers.py
"""

from pathlib import Path
from xml.sax.saxutils import escape

OUT = Path(__file__).parent

T = {
    "en": dict(tag="Every Claude Code session, at a glance", sub="Notified when one finishes or needs you",
               s1="Refactor the parser", s2="Add OAuth login", s3="Fix flaky tests", s4="Write release notes",
               busy="running", ask="needs you", idle="done", q="Keep the old API or migrate to v2?",
               toast="Fix flaky tests is done", toastb="All 214 tests pass.", label="Claudock: Claude Code sessions at a glance"),
    "fr": dict(tag="Toutes tes sessions Claude Code, d'un coup d'œil", sub="Prévenu quand une termine ou a besoin de toi",
               s1="Refonte du parseur", s2="Connexion OAuth", s3="Tests instables", s4="Notes de version",
               busy="en cours", ask="t'attend", idle="terminé", q="Garder l'ancienne API ou migrer en v2 ?",
               toast="Tests instables a terminé", toastb="Les 214 tests passent.", label="Claudock : les sessions Claude Code d'un coup d'œil"),
    "es": dict(tag="Todas tus sesiones de Claude Code, de un vistazo", sub="Avisado cuando una termina o te necesita",
               s1="Refactorizar el parser", s2="Login con OAuth", s3="Tests inestables", s4="Notas de versión",
               busy="en curso", ask="te espera", idle="terminada", q="¿Mantener la API antigua o migrar a v2?",
               toast="Tests inestables ha terminado", toastb="Pasan los 214 tests.", label="Claudock: sesiones de Claude Code de un vistazo"),
    "de": dict(tag="Alle Claude-Code-Sitzungen auf einen Blick", sub="Benachrichtigt, wenn eine fertig ist oder dich braucht",
               s1="Parser umbauen", s2="OAuth-Login", s3="Instabile Tests", s4="Release Notes",
               busy="läuft", ask="wartet", idle="fertig", q="Alte API behalten oder auf v2 migrieren?",
               toast="Instabile Tests ist fertig", toastb="Alle 214 Tests bestehen.", label="Claudock: Claude-Code-Sitzungen auf einen Blick"),
    "pt-BR": dict(tag="Todas as suas sessões do Claude Code, num relance", sub="Avisado quando uma termina ou precisa de você",
                  s1="Refatorar o parser", s2="Login com OAuth", s3="Testes instáveis", s4="Notas de versão",
                  busy="rodando", ask="aguarda você", idle="concluída", q="Manter a API antiga ou migrar para v2?",
                  toast="Testes instáveis terminou", toastb="Os 214 testes passam.", label="Claudock: sessões do Claude Code num relance"),
    "zh-CN": dict(tag="所有 Claude Code 会话，一目了然", sub="完成或需要你时立即通知",
                  s1="重构解析器", s2="添加 OAuth 登录", s3="修复不稳定测试", s4="撰写发布说明",
                  busy="运行中", ask="等你回复", idle="已完成", q="保留旧 API 还是迁移到 v2？",
                  toast="修复不稳定测试 已完成", toastb="214 个测试全部通过。", label="Claudock：Claude Code 会话一目了然"),
}

LOGO = '<g stroke="#d97757" stroke-width="2.6" stroke-linecap="round"><path d="M12 3v5M12 16v5M3 12h5M16 12h5M5.6 5.6l3.5 3.5M14.9 14.9l3.5 3.5M5.6 18.4l3.5-3.5M14.9 9.1l3.5-3.5"/></g>'


def svg(t: dict) -> str:
    e = {k: escape(v) for k, v in t.items()}
    rows = [
        ("#a78bfa", e["s2"], e["ask"], "pro", "12s", e["q"], "ask"),
        ("#e8915f", e["s1"], e["busy"], "wsl", "4m12", "", "busy"),
        ("#e8915f", e["s4"], e["busy"], "pro", "1m03", "", "busy"),
        ("#4ade80", e["s3"], e["idle"], "wsl", "8s", "", "idle"),
    ]
    items = []
    y = 0
    for i, (color, title, status, inst, ago, q, kind) in enumerate(rows):
        h = 58 if q else 40
        cls = {"ask": "breathe", "busy": "pulse", "idle": ""}[kind]
        items.append(f'''
    <g transform="translate(0 {y})"><g class="row" style="animation-delay:{0.15 * i:.2f}s">
      <circle cx="18" cy="20" r="5" fill="{color}" class="{cls}"/>
      <text x="34" y="25" class="t">{title}</text>
      <rect x="296" y="10" width="38" height="18" rx="5" fill="#ffffff" fill-opacity=".08"/>
      <text x="315" y="23" class="inst" text-anchor="middle">{inst}</text>
      <text x="380" y="25" class="m" text-anchor="end">{ago}</text>
      {f'<text x="34" y="46" class="q">→ {q}</text>' if q else ''}
    </g></g>''')
        y += h
    detail_h = y + 12
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 440" width="1200" height="440" role="img" aria-label="{e["label"]}">
<style>
  text {{ font-family: "Segoe UI", system-ui, -apple-system, "Microsoft YaHei", "PingFang SC", sans-serif; }}
  .h1 {{ font-size: 54px; font-weight: 700; fill: #f4f4f6; letter-spacing: -1px; }}
  .tag {{ font-size: 22px; fill: #e8e8f0; font-weight: 600; }}
  .sub {{ font-size: 16px; fill: #8b8b9e; }}
  .t {{ font-size: 14px; fill: #ececef; font-weight: 600; }}
  .m {{ font-size: 12px; fill: #6b6b78; font-family: Consolas, ui-monospace, monospace; }}
  .inst {{ font-size: 11px; fill: #a1a1aa; font-weight: 600; }}
  .q {{ font-size: 12.5px; fill: #a78bfa; }}
  .c {{ font-size: 13px; font-weight: 700; }}
  .bt {{ font-size: 13px; fill: #ececef; font-weight: 600; }}
  .pulse {{ animation: pulse 1.6s ease-out infinite; transform-box: fill-box; transform-origin: center; }}
  @keyframes pulse {{ 0% {{ opacity: 1; }} 50% {{ opacity: .45; }} 100% {{ opacity: 1; }} }}
  .breathe {{ animation: breathe 2.2s ease-in-out infinite; transform-box: fill-box; transform-origin: center; }}
  @keyframes breathe {{ 50% {{ transform: scale(1.35); }} }}
  .detail {{ animation: reveal 9s cubic-bezier(.22,1,.36,1) infinite; transform-box: fill-box; transform-origin: bottom; }}
  @keyframes reveal {{ 0%, 6% {{ opacity: 0; transform: translateY(14px) scaleY(.6); }} 14%, 70% {{ opacity: 1; transform: none; }} 78%, 100% {{ opacity: 0; transform: translateY(14px) scaleY(.6); }} }}
  .row {{ opacity: 0; animation: row 9s ease-out infinite; }}
  @keyframes row {{ 0%, 10% {{ opacity: 0; }} 18%, 70% {{ opacity: 1; }} 76%, 100% {{ opacity: 0; }} }}
  .toast {{ animation: toast 9s cubic-bezier(.22,1,.36,1) infinite; }}
  @keyframes toast {{ 0%, 34% {{ opacity: 0; transform: translateX(40px); }} 40%, 62% {{ opacity: 1; transform: none; }} 68%, 100% {{ opacity: 0; transform: translateX(40px); }} }}
  .cursor {{ animation: cursor 9s ease-in-out infinite; }}
  @keyframes cursor {{ 0% {{ transform: translate(80px, 60px); opacity: 0; }} 4% {{ opacity: 1; }} 8%, 70% {{ transform: translate(0, 0); opacity: 1; }} 80%, 100% {{ transform: translate(80px, 60px); opacity: 0; }} }}
  @media (prefers-reduced-motion: reduce) {{
    .pulse, .breathe, .cursor {{ animation: none; }}
    .detail, .row, .toast {{ animation: none; opacity: 1; transform: none; }}
  }}
</style>
<defs>
  <radialGradient id="glow" cx=".2" cy="0" r=".9"><stop offset="0" stop-color="#d97757" stop-opacity=".22"/><stop offset="1" stop-color="#d97757" stop-opacity="0"/></radialGradient>
  <linearGradient id="wall" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#2b3550"/><stop offset=".55" stop-color="#4a3346"/><stop offset="1" stop-color="#7a4636"/></linearGradient>
</defs>
<rect width="1200" height="440" rx="24" fill="#0b0b10"/>
<rect width="1200" height="440" rx="24" fill="url(#glow)"/>

<g transform="translate(64 150)">
  <svg x="0" y="-46" width="48" height="48" viewBox="0 0 24 24">{LOGO}</svg>
  <text x="62" y="-8" class="h1">Claudock</text>
  <text x="0" y="44" class="tag">{e["tag"]}</text>
  <text x="0" y="74" class="sub">{e["sub"]}</text>
  <g transform="translate(0 112)">
    <rect width="132" height="34" rx="9" fill="#ffffff" fill-opacity=".06" stroke="#ffffff" stroke-opacity=".08"/>
    <text x="16" y="22" class="sub" style="font-size:13px">Windows · WSL</text>
    <rect x="142" width="150" height="34" rx="9" fill="#ffffff" fill-opacity=".06" stroke="#ffffff" stroke-opacity=".08"/>
    <text x="158" y="22" class="sub" style="font-size:13px">open source · Tauri</text>
  </g>
</g>

<g transform="translate(600 28)">
  <rect width="560" height="384" rx="16" fill="url(#wall)"/>
  <rect y="340" width="560" height="44" fill="#000" fill-opacity=".45"/>
  <rect x="452" y="352" width="20" height="20" rx="5" fill="#ffffff" fill-opacity=".25"/>
  <rect x="480" y="352" width="20" height="20" rx="5" fill="#ffffff" fill-opacity=".25"/>
  <rect x="508" y="352" width="20" height="20" rx="5" fill="#ffffff" fill-opacity=".25"/>

  <g transform="translate(24 {336 - detail_h - 6})"><g class="detail">
    <rect width="400" height="{detail_h}" rx="12" fill="#121215" fill-opacity=".94" stroke="#ffffff" stroke-opacity=".09"/>
    <g transform="translate(8 6)">{''.join(items)}
    </g>
  </g></g>

  <g transform="translate(24 346)">
    <rect width="400" height="32" rx="9" fill="#121215" fill-opacity=".94" stroke="#ffffff" stroke-opacity=".09"/>
    <svg x="10" y="8" width="16" height="16" viewBox="0 0 24 24">{LOGO}</svg>
    <circle cx="42" cy="16" r="4" fill="#a78bfa" class="breathe"/><text x="50" y="21" class="c" fill="#a78bfa">1</text>
    <circle cx="72" cy="16" r="4" fill="#e8915f" class="pulse"/><text x="80" y="21" class="c" fill="#e8915f">2</text>
    <circle cx="102" cy="16" r="4" fill="#4ade80"/><text x="110" y="21" class="c" fill="#8b8b94">1</text>
    <rect x="128" y="9" width="1" height="14" fill="#ffffff" fill-opacity=".15"/>
    <text x="140" y="21" class="bt">{e["s1"]}</text>
    <text x="388" y="21" class="m" text-anchor="end">4m12</text>
  </g>
  <g class="cursor"><path d="M230 330 l0 18 l5 -5 l4 8 l3 -1 l-4 -8 l7 0 z" fill="#fff" stroke="#000" stroke-width="1"/></g>

  <g transform="translate(296 24)"><g class="toast">
    <rect width="244" height="78" rx="10" fill="#202024" stroke="#ffffff" stroke-opacity=".1"/>
    <rect x="12" y="14" width="28" height="28" rx="7" fill="#18181b"/>
    <svg x="16" y="18" width="20" height="20" viewBox="0 0 24 24">{LOGO}</svg>
    <text x="50" y="30" class="t" style="font-size:13px">{e["toast"]}</text>
    <text x="50" y="50" class="sub" style="font-size:12px">{e["toastb"]}</text>
    <text x="50" y="66" class="m" style="font-size:11px">wsl · my-app · 3 min 14 s</text>
  </g></g>
</g>
</svg>
'''


for lang, t in T.items():
    name = "header.svg" if lang == "en" else f"header.{lang}.svg"
    (OUT / name).write_text(svg(t), encoding="utf-8")
    print("wrote", name)
