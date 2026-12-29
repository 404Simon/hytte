const FONTS = ['500 1em "Figtree Variable"', '800 1em "Sofia Sans Extra Condensed"'];

export async function loadFonts() {
  await Promise.allSettled(FONTS.map((font) => document.fonts.load(font, "A")));
}
