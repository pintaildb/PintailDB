// Light or dark: as the system says, or as chosen in the header; and the colour set, Pintail, Paper or Slate (both kept
// in this browser). The colours in app.css are `light-dark()` pairs, so setting `color-scheme` on the page picks the
// side and `data-palette` the set; charts read `theme.dark` and `theme.palette`.

import { store } from './notebook';

export type ThemeChoice = 'system' | 'light' | 'dark';
/** The colour set: Pintail (the default), Paper or Slate; each has a light and a dark side. */
export type Palette = 'pintail' | 'paper' | 'slate';
export const palettes: Palette[] = ['pintail', 'paper', 'slate'];

const KEY = 'pintail-notebook-theme';
const PALETTE_KEY = 'pintail-notebook-palette';
const media = window.matchMedia('(prefers-color-scheme: dark)');

export const theme = $state<{ choice: ThemeChoice; dark: boolean; palette: Palette }>({ choice: 'system', dark: media.matches, palette: 'pintail' });

function apply() {
  theme.dark = theme.choice === 'dark' || (theme.choice === 'system' && media.matches);
  document.documentElement.style.colorScheme = theme.choice === 'system' ? 'light dark' : theme.choice;
  // Pintail is :root's own; the others override it (app.css)
  if (theme.palette === 'pintail') document.documentElement.removeAttribute('data-palette');
  else document.documentElement.setAttribute('data-palette', theme.palette);
}

export function chooseTheme(choice: ThemeChoice) {
  theme.choice = choice;
  store.set(KEY, choice);
  apply();
}

export function choosePalette(palette: Palette) {
  theme.palette = palette;
  store.set(PALETTE_KEY, palette);
  apply();
}

const saved = store.get<string>(KEY, 'system');
const savedPalette = store.get<string>(PALETTE_KEY, 'pintail');
theme.palette = (palettes as string[]).includes(savedPalette) ? (savedPalette as Palette) : 'pintail';
theme.choice = saved === 'light' || saved === 'dark' ? saved : 'system';
media.addEventListener('change', apply);
apply();
