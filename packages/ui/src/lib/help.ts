// A part's free-text help, cut into plain text and the https addresses it names. A link carries its place among
// the addresses, which is all the backend is asked to open: it reads the address from the manifest itself
// (`help_links` in crates/fallout2/src/manifest.rs, the same rule; fixtures/help-links.json holds both to it).
export type HelpSpan = { text: string } | { link: string; at: number };

const SCHEME = "https://";
// The punctuation a sentence puts after an address, which is not part of it.
const TRAILING = /[.,;:!?)\]}>"']+$/;

export function helpSpans(help: string): HelpSpan[] {
  const spans: HelpSpan[] = [];
  let text = "";
  let at = 0;
  // Split on ASCII whitespace alone, as Rust's split_ascii_whitespace does, keeping the separators as text.
  for (const piece of help.split(/([\t\n\f\r ]+)/)) {
    const start = piece.indexOf(SCHEME);
    const link = start < 0 ? "" : piece.slice(start).replace(TRAILING, "");
    if (link.length <= SCHEME.length) {
      text += piece;
      continue;
    }
    text += piece.slice(0, start);
    if (text !== "") spans.push({ text });
    spans.push({ link, at });
    at += 1;
    text = piece.slice(start + link.length);
  }
  if (text !== "") spans.push({ text });
  return spans;
}
