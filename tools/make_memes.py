import sys
from pathlib import Path

out = Path(sys.argv[1])
FONT = "font-family='Impact, Haettenschweiler, Arial Narrow Bold, sans-serif' font-weight='900' text-anchor='middle' fill='#fff' stroke='#000' stroke-width='5' paint-order='stroke' stroke-linejoin='round'"

def crab(mood):
    eyes = {
        "shock": "<circle cx='215' cy='205' r='26' fill='#fff'/><circle cx='285' cy='205' r='26' fill='#fff'/><circle cx='215' cy='205' r='9'/><circle cx='285' cy='205' r='9'/><ellipse cx='250' cy='300' rx='22' ry='28'/>",
        "sleepy": "<circle cx='215' cy='205' r='24' fill='#fff'/><circle cx='285' cy='205' r='24' fill='#fff'/><path d='M193 205h44M263 205h44' stroke='#000' stroke-width='7'/><path d='M225 300q25 12 50 0' fill='none' stroke='#000' stroke-width='7' stroke-linecap='round'/>",
        "cool": "<path d='M180 190h140v22a28 28 0 0 1-56 0v-6h-28v6a28 28 0 0 1-56 0z'/><path d='M222 292q28 26 56 0' fill='none' stroke='#000' stroke-width='7' stroke-linecap='round'/>",
        "happy": "<circle cx='215' cy='205' r='24' fill='#fff'/><circle cx='285' cy='205' r='24' fill='#fff'/><circle cx='219' cy='209' r='11'/><circle cx='289' cy='209' r='11'/><path d='M215 288q35 34 70 0z'/>",
    }[mood]
    return (
        "<g stroke='#7a1f10' stroke-width='6' stroke-linecap='round'>"
        "<path d='M150 300l-55 35M150 325l-50 55M350 300l55 35M350 325l50 55' fill='none' stroke-width='12'/>"
        "<path d='M160 250q-70-20-75-85' fill='none' stroke-width='14'/><path d='M340 250q70-20 75-85' fill='none' stroke-width='14'/>"
        "<path d='M85 165q-40-45 5-80l5 40 30-25q10 45-40 65z' fill='#e2573d'/>"
        "<path d='M415 165q40-45-5-80l-5 40-30-25q-10 45 40 65z' fill='#e2573d'/>"
        "<path d='M215 215v-35M285 215v-35' stroke-width='10'/>"
        "<ellipse cx='250' cy='285' rx='115' ry='78' fill='#e2573d'/></g>" + eyes
    )

def meme(name, bg, top, bottom, mood, extra=""):
    size = lambda s: 46 if len(s) < 24 else 36
    svg = (
        f"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 500 500' role='img' aria-label='{top}. {bottom}'>"
        f"<rect width='500' height='500' fill='{bg}'/>"
        f"<circle cx='250' cy='260' r='190' fill='#fff' opacity='.12'/>"
        f"{crab(mood)}{extra}"
        f"<text x='250' y='62' font-size='{size(top)}' {FONT}>{top}</text>"
        f"<text x='250' y='470' font-size='{size(bottom)}' {FONT}>{bottom}</text></svg>\n"
    )
    (out / name).write_text(svg)

meme("borrow-checker.svg", "#2b4c7e", "ME: IT COMPILES IN MY HEAD", "BORROW CHECKER: NO", "shock")
meme("release-build.svg", "#3d6b4f", "CARGO BUILD --RELEASE", "SEE YOU AFTER COFFEE", "sleepy",
     "<g transform='translate(395 330)'><path d='M0 0h60l-8 60h-44z' fill='#fff' stroke='#000' stroke-width='5'/><path d='M60 12q26 4 14 28q-8 10-20 8' fill='none' stroke='#000' stroke-width='5'/><path d='M15-12q-8-12 4-24M38-12q-8-12 4-24' fill='none' stroke='#fff' stroke-width='5' stroke-linecap='round'/></g>")
meme("unwrap-in-prod.svg", "#6b2d5c", "CALLS .UNWRAP() IN PROD", "PANICKED AT 3 AM", "cool")
meme("target-dir.svg", "#8a5a12", "HELLO WORLD: 12 LINES", "TARGET/ DIRECTORY: 4 GB", "happy")
