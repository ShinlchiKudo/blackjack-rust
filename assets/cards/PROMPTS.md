# Card prompts

The playing cards are made by ShinlchiKudo: the art parts with Nano Banana 3 (AI-generated), the cards are put together from these parts by a script. This file keeps the prompts, so any part can be made again in the same style.

## How the cards are made

Build all 53 cards again (for example after changing a part): `python3 build_cards.py` in `assets/cards/` (needs Pillow and numpy). Takes about 10 seconds.

1. The 11 parts (see Parts below) are saved in `parts/`: 9 made with Nano Banana, the 2 textures made by a script
2. Parts on a green or magenta background are cut out by the script (the background becomes transparent)
3. The script builds all 53 cards from the parts: card shape 750 × 1050 (5:7 like a poker card), rounded corners, transparent background; number cards with the right number of symbols in the classic layout; the value in the top-left and bottom-right corners with the font
4. Face cards: the same jack, queen and king picture for all four suits. Only the figure stands on the card, without a background, in a gold frame, and its head looks out of the frame at the top (`LOOK_OUT` in the script says how far). The suit and its color are only in the corners of the card, not in the frame (decided Dec 29, 2026). The pictures come with a transparent background, and the script removes the small specks that cutting them out leaves behind
5. Aces: the ace ornament with the large suit symbol in the middle
6. Back: white border (about 3% of the card width, 22 px), the dark diamond pattern, the 3D logo in the middle
7. Pips are not turned upside down in the lower half (the 3D light would then come from below); only the corner value at the bottom right is turned

## Output

- File names match the code: `<rank>_<suit>.png`, ranks `two` … `ten`, `jack`, `queen`, `king`, `ace`; suits `spades`, `hearts`, `diamonds`, `clubs`; the back is `back.png`
- PNG, 750 × 1050, transparent background, rounded corners

## Style

- Mood images (not given to Nano Banana, only to find the words): screenshots of modern 2.5D platform games
- Reference images: `parts/suit_spades.png` for the other symbols and the ace ornament, `parts/portrait_king.png` for the queen and the jack
- Style in words (`<style>` in the prompts below):

```
Polished stylized 3D render in the look of a modern colorful 2.5D platform game:
soft, rounded, chunky shapes that look sculpted and slightly glossy, like smooth vinyl toys,
bright saturated colors, soft studio lighting with gentle highlights and soft shading,
fine subtle surface patterns, clean crisp edges, cheerful and friendly, not realistic.
```

## Parts

Make them in this order; the first one of each group becomes the reference for the rest.

### 1. Spade symbol → `parts/suit_spades.png` (reference)

```
A single spade symbol from a deck of playing cards, as a standalone object.
Polished stylized 3D render in the look of a modern colorful 2.5D platform game:
soft, rounded, chunky shapes that look sculpted and slightly glossy, like smooth vinyl toys,
bright saturated colors, soft studio lighting with gentle highlights and soft shading,
fine subtle surface patterns, clean crisp edges, cheerful and friendly, not realistic.
Deep glossy black with a subtle blue-gray sheen, thick rounded shape.
Straight-on front view, perfectly centered, filling about 80% of the image.
Plain solid bright green (#00FF00) background, no shadow on the background, no text.
```

### 2. Heart, diamond, club → `parts/suit_hearts.png`, `parts/suit_diamonds.png`, `parts/suit_clubs.png`

Attach `suit_spades.png` as reference. `<suit>` / `<color>`: heart / bright cherry red; diamond / bright cherry red; club / deep glossy black with a subtle blue-gray sheen.

```
A single <suit> symbol from a deck of playing cards, as a standalone object.
Exactly the same style, depth, gloss and lighting as the attached reference image.
Polished stylized 3D render in the look of a modern colorful 2.5D platform game:
soft, rounded, chunky shapes that look sculpted and slightly glossy, like smooth vinyl toys,
bright saturated colors, soft studio lighting with gentle highlights and soft shading,
fine subtle surface patterns, clean crisp edges, cheerful and friendly, not realistic.
<color>, thick rounded shape.
Straight-on front view, perfectly centered, filling about 80% of the image.
Plain solid bright green (#00FF00) background, no shadow on the background, no text.
```

### 3. Card face → `parts/face_texture.png`

```
A flat, seamless texture of a premium playing card surface, seen straight from above.
Warm cream color with a very fine, subtle linen paper grain and a soft satin sheen.
Even lighting, no objects, no symbols, no border, no text, fills the whole image.
```

### 4. Card back pattern → `parts/back_texture.png`

```
A flat, seamless texture seen straight from above.
Dark charcoal background with very thin dark gray diagonal lines
that cross at 45 degrees and form a subtle diamond pattern, with a soft satin sheen.
Even lighting, no objects, no border, no text, fills the whole image.
```

### 5. 3D logo → `parts/logo_3d.png`

Attach the Loadout Lab logo.

```
The logo from the attached image, remade as a 3D render.
Polished stylized 3D render in the look of a modern colorful 2.5D platform game:
soft, rounded, chunky shapes that look sculpted and slightly glossy, like smooth vinyl toys,
bright saturated colors, soft studio lighting with gentle highlights and soft shading,
fine subtle surface patterns, clean crisp edges, cheerful and friendly, not realistic.
Keep the same layout, shapes and colors as the original: a dark gray server cube
with glowing green slime, a soldier on the left and a scientist on the right
as black silhouettes with green rim light.
Straight-on view like the original, centered, filling about 85% of the image.
Plain solid magenta (#FF00FF) background, no shadow on the background, no text.
```

### New face cards and symbols (Dec 29, 2026)

The four symbols were made again by ShinlchiKudo in the same shape and colors, with an engraved pattern. The prompts in 1 and 2 made the first version.

The pictures of the king, the queen and the jack were made again by ShinlchiKudo with Nano Banana 3, with more realistic faces and without a background. The faces are based on real people, and all of them agreed. The prompts for them aren't written down here yet. The prompts in 6, 7 and 7b made the first version; clothes, crown and what the figures hold are still the same idea.

### 6. King → `parts/portrait_king.png` (reference)

The face cards match the logo: dark clothes with glowing green accents. The king is the ruler, the queen the scientist, the jack the soldier. The first try (soft cream colors, light-blue background) looked like a doll; this prompt fixed it.

```
A king character for a deck of playing cards, original character design.
Stylized cartoon game character with chunky, toy-like proportions: a large head, a small body,
big expressive eyes and a confident, mischievous grin, full of personality.
Polished stylized 3D render in the look of a modern colorful 2.5D platform game:
soft, rounded, chunky shapes that look sculpted and slightly glossy, like smooth vinyl toys,
soft studio lighting with gentle highlights and soft shading, clean crisp edges, not realistic.
A proud, jolly king with a big golden crown set with a glowing green gem,
a thick dark brown beard and mustache, a long dark charcoal coat with a high collar,
gold trim and glowing neon-green accents and seams, holding a golden scepter
with a glowing green orb.
Upper body portrait, facing the viewer, centered.
Colors: dark charcoal, gold, glowing neon green, skin tones and dark brown; no red,
no card suit symbols, no letters.
Dark charcoal background with a soft green glow behind the character,
portrait orientation, fills the whole image.
```

### 7. Queen → `parts/portrait_queen.png`

Attach `portrait_king.png` as reference (or stay in the king's chat).

```
A queen character for a deck of playing cards, original character design,
from the same set as the attached king: exactly the same style, proportions, lighting and background.
Stylized cartoon game character with chunky, toy-like proportions: a large head, a small body,
big expressive eyes and a clever, confident smile, full of personality.
Polished stylized 3D render in the look of a modern colorful 2.5D platform game:
soft, rounded, chunky shapes that look sculpted and slightly glossy, like smooth vinyl toys,
soft studio lighting with gentle highlights and soft shading, clean crisp edges, not realistic.
A brilliant scientist queen: a small golden tiara with a glowing green gem,
dark brown hair in a neat bun, round glasses, a long dark charcoal gown shaped like a lab coat
with a high collar, gold trim and glowing neon-green accents and seams,
holding a glass flask with glowing green liquid.
Upper body portrait, facing the viewer, centered.
Colors: dark charcoal, gold, glowing neon green, skin tones and dark brown; no red,
no card suit symbols, no letters.
Dark charcoal background with a soft green glow behind the character,
portrait orientation, fills the whole image.
```

### 7b. Jack → `parts/portrait_jack.png`

Attach `portrait_king.png` as reference (or stay in the king's chat).

```
A jack character for a deck of playing cards, original character design,
from the same set as the attached king: exactly the same style, proportions, lighting and background.
Stylized cartoon game character with chunky, toy-like proportions: a large head, a small body,
big expressive eyes and a brave, cheeky grin, full of personality.
Polished stylized 3D render in the look of a modern colorful 2.5D platform game:
soft, rounded, chunky shapes that look sculpted and slightly glossy, like smooth vinyl toys,
soft studio lighting with gentle highlights and soft shading, clean crisp edges, not realistic.
A young soldier squire: a rounded dark charcoal helmet with a gold rim and a small glowing green gem,
short dark brown hair, dark charcoal padded armor like a tactical vest with gold trim
and glowing neon-green accents and seams, holding a short golden sword with a glowing green blade.
Upper body portrait, facing the viewer, centered.
Colors: dark charcoal, gold, glowing neon green, skin tones and dark brown; no red,
no card suit symbols, no letters.
Dark charcoal background with a soft green glow behind the character,
portrait orientation, fills the whole image.
```

### 8. Ace ornament → `parts/ace_ornament.png`

Attach `suit_spades.png` as reference. Gold with small green gems to match the face cards; magenta background because of the green gems.

```
A round decorative ornament for the ace of a deck of playing cards:
a golden wreath of laurel leaves with small glowing green gems, all leaves in gold.
The middle is empty and shows the plain background. Do not draw a spade or any symbol in the middle.
Exactly the same style, depth, gloss and lighting as the attached reference image.
Polished stylized 3D render in the look of a modern colorful 2.5D platform game:
soft, rounded, chunky shapes that look sculpted and slightly glossy, like smooth vinyl toys,
bright saturated colors, soft studio lighting with gentle highlights and soft shading,
fine subtle surface patterns, clean crisp edges, cheerful and friendly, not realistic.
Straight-on front view, centered, filling about 85% of the image.
Plain solid magenta (#FF00FF) background, no shadow on the background, no text.
```

### Font

- Corner values (2 … 10, J, Q, K, A): a free, rounded, bold font; file in `assets/fonts/`, license in the credits
- Chosen: Fredoka (Google Fonts, SIL Open Font License)

## Later (after version 1)

- Done (Dec 29, 2026): the faces of the face cards are more real now. Real faces may only be used as input when the people agreed.

## Special prompts

Parts that needed a different prompt, with the prompt used:

- (none yet)

## Parts checklist

- [x] `parts/suit_spades.png`
- [x] `parts/suit_hearts.png`
- [x] `parts/suit_diamonds.png`
- [x] `parts/suit_clubs.png`
- [x] `parts/face_texture.png` (made by script)
- [x] `parts/back_texture.png` (made by script)
- [x] `parts/logo_3d.png`
- [x] `parts/portrait_king.png`
- [x] `parts/portrait_queen.png`
- [x] `parts/portrait_jack.png`
- [x] `parts/ace_ornament.png`
- [x] Font (Fredoka) → `assets/fonts/Fredoka-Variable.ttf`

## Card checklist

Check every built card before ticking it: right value in the corners, right number of symbols, right suit and color.

- [x] `back.png`

### Spades

- [x] `two_spades.png`
- [x] `three_spades.png`
- [x] `four_spades.png`
- [x] `five_spades.png`
- [x] `six_spades.png`
- [x] `seven_spades.png`
- [x] `eight_spades.png`
- [x] `nine_spades.png`
- [x] `ten_spades.png`
- [x] `jack_spades.png`
- [x] `queen_spades.png`
- [x] `king_spades.png`
- [x] `ace_spades.png`

### Hearts

- [x] `two_hearts.png`
- [x] `three_hearts.png`
- [x] `four_hearts.png`
- [x] `five_hearts.png`
- [x] `six_hearts.png`
- [x] `seven_hearts.png`
- [x] `eight_hearts.png`
- [x] `nine_hearts.png`
- [x] `ten_hearts.png`
- [x] `jack_hearts.png`
- [x] `queen_hearts.png`
- [x] `king_hearts.png`
- [x] `ace_hearts.png`

### Diamonds

- [x] `two_diamonds.png`
- [x] `three_diamonds.png`
- [x] `four_diamonds.png`
- [x] `five_diamonds.png`
- [x] `six_diamonds.png`
- [x] `seven_diamonds.png`
- [x] `eight_diamonds.png`
- [x] `nine_diamonds.png`
- [x] `ten_diamonds.png`
- [x] `jack_diamonds.png`
- [x] `queen_diamonds.png`
- [x] `king_diamonds.png`
- [x] `ace_diamonds.png`

### Clubs

- [x] `two_clubs.png`
- [x] `three_clubs.png`
- [x] `four_clubs.png`
- [x] `five_clubs.png`
- [x] `six_clubs.png`
- [x] `seven_clubs.png`
- [x] `eight_clubs.png`
- [x] `nine_clubs.png`
- [x] `ten_clubs.png`
- [x] `jack_clubs.png`
- [x] `queen_clubs.png`
- [x] `king_clubs.png`
- [x] `ace_clubs.png`
