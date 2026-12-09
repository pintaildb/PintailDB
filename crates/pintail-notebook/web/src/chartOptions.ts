// The FacetViz options of a result's chart: the Chart tab draws them, and a report draws them again off the page, as
// an SVG of its own.

import type { Table } from 'apache-arrow';
import { FacetViz, type ChartOptions, type ThemeInput } from 'facetviz/core';
import type { Palette } from './theme.svelte';
import 'facetviz/series/line';
import 'facetviz/series/column';
import 'facetviz/series/area';
import 'facetviz/series/scatter';
import 'facetviz/series/pie';
import { seriesColours, columnsOf, plot, stackable, suggest, type ChartSpec, type Plotted, type Stack } from './chart';

const compact = new Intl.NumberFormat(undefined, { notation: 'compact', maximumFractionDigits: 2 });

/** Why the plotted series can't stack ('' when they can). */
export function stackWhy(plotted: Plotted | { error: string }): string {
  if ('error' in plotted) return 'Nothing to stack';
  if (!stackable(plotted.type)) return 'Only column, bar and area charts stack';
  if (plotted.series.length < 2) return 'Pick more Y columns, or split by a column, to stack';
  return '';
}

// The chart's own colours, the page's (app.css) in hex, for each colour set and side: the chart sits on the cell like
// the rest of it.
type Ink = { bg: string; ink: string; mute: string; axis: string; grid: string; hidden: string; tip: string; tipLine: string };
const INKS: Record<Palette, [Ink, Ink]> = {
  pintail: [
    { bg: '#ffffff', ink: '#1b1f1e', mute: '#5a625f', axis: '#c9d0cc', grid: '#e8ece9', hidden: '#b5bcb8', tip: '#ffffff', tipLine: '#dde2df' },
    { bg: '#181d1c', ink: '#e6ebe8', mute: '#99a49f', axis: '#3a4442', grid: '#262e2c', hidden: '#5b6662', tip: '#1e2422', tipLine: '#2b3331' },
  ],
  paper: [
    { bg: '#fbfaf6', ink: '#24211c', mute: '#665f53', axis: '#d6cfc1', grid: '#ebe6dc', hidden: '#bdb6a8', tip: '#fbfaf6', tipLine: '#e3ddd1' },
    { bg: '#1e1d1a', ink: '#ece7dd', mute: '#a39d90', axis: '#3d3a35', grid: '#2b2925', hidden: '#625d54', tip: '#252320', tipLine: '#2f2d29' },
  ],
  slate: [
    { bg: '#ffffff', ink: '#0f172a', mute: '#556072', axis: '#c8d0dc', grid: '#e7ebf1', hidden: '#b2bac7', tip: '#ffffff', tipLine: '#dbe1ea' },
    { bg: '#121a2b', ink: '#e5e9f2', mute: '#94a0b8', axis: '#33405c', grid: '#1f2940', hidden: '#56627c', tip: '#18223a', tipLine: '#243049' },
  ],
};
function chartTheme(palette: Palette, dark: boolean): ThemeInput {
  const c = INKS[palette][dark ? 1 : 0];
  return {
    base: dark ? 'dark' : 'light',
    backgroundColor: c.bg,
    axis: { labelColor: c.mute, titleColor: c.mute, lineColor: c.axis, gridLineColor: c.grid },
    legend: { color: c.ink, hiddenColor: c.hidden },
    dataLabel: { color: c.ink },
    tooltip: { backgroundColor: c.tip, borderColor: c.tipLine, color: c.ink },
  };
}

/** The options to draw `spec` (or the chart suggested) of `table` with; null when there is nothing to draw. */
export function chartOptions(table: Table, spec: ChartSpec | null, dark: boolean, height = 360, palette: Palette = 'pintail'): ChartOptions | null {
  const columns = columnsOf(table);
  const current = suggest(table, columns, spec);
  if (!current) return null;
  const p = plot(table, current);
  if ('error' in p) return null;
  const stack: Stack = stackWhy(p) ? 'none' : (current.stack ?? 'none');
  const x = columns[current.x].name;
  const y0 = current.y.length ? columns[current.y[0]].name : '';
  const percent = stack === 'percent';
  const yTitle = p.series.length === 1 || current.by ? (current.aggregate === 'count' ? 'count' : current.aggregate === 'none' ? y0 : `${current.aggregate}(${y0})`) : '';
  return {
    chart: { type: p.type, height, animation: false },
    theme: chartTheme(palette, dark),
    // one set of series colours for both sides, so a series keeps its colour between light and dark
    colors: seriesColours(palette),
    xAxis:
      p.axis === 'text'
        ? { type: 'category', categories: p.categories, title: { text: x } }
        : { type: p.axis === 'time' ? 'datetime' : 'linear', title: { text: x } },
    yAxis: {
      title: { text: percent ? `% of ${yTitle || 'the total'}` : yTitle },
      ...(percent ? { max: 100 } : {}),
      labels: { formatter: (v) => (typeof v !== 'number' ? String(v) : percent ? `${compact.format(v)}%` : compact.format(v)) },
    },
    ...(stack !== 'none' ? { plotOptions: { series: { stacking: stack } } } : {}),
    legend: { enabled: p.series.length > 1 || p.type === 'pie' },
    series: p.type === 'pie' ? [{ name: p.series[0].name, data: p.categories!.map((c, i) => ({ name: c, y: (p.series[0].data[i] as number | null) ?? 0 })) }] : p.series,
  };
}

/** The chart of `spec` over `table` as a standalone SVG, `width` wide, in the light theme; null when there is none. */
export function chartSvg(table: Table, spec: ChartSpec | null, width = 760): string | null {
  const options = chartOptions(table, spec, false, 340);
  if (!options) return null;
  const host = document.createElement('div');
  host.style.cssText = `position: fixed; left: -10000px; top: 0; width: ${width}px; height: 340px;`;
  document.body.appendChild(host);
  try {
    const chart = new FacetViz(host, options);
    const svg = chart.getSVG();
    chart.destroy();
    return svg;
  } catch {
    return null;
  } finally {
    host.remove();
  }
}
