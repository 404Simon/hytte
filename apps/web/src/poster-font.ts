const FONT = '800 1em "Sofia Sans Extra Condensed"';

export async function loadPosterFont() {
  await document.fonts.load(FONT, "A").catch(() => []);
}
