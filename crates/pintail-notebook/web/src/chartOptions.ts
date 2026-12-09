// The FacetViz options of a result's chart: the Chart tab draws them, and a report draws them again off the page, as
// an SVG of its own.

import type { Table } from 'apache-arrow';
import { FacetViz, type ChartOptions, type ThemeInput } from 'facetviz/core';
import 'facetviz/series/line';
import 'facetviz/series/column';
import 'facetviz/series/area';
import 'facetviz/series/scatter';
import 'facetviz/series/pie';
import { PALETTE, columnsOf, plot, stackable, suggest, type ChartSpec, type Plotted, type Stack } from './chart';

const compact = new Intl.NumberFormat(undefined, { notation: 'compact', maximumFractionDigits: 2 });

/** Why the plotted series can't stack ('' when they can). */
export function stackWhy(plotted: Plotted | { error: string }): string {
  if ('error' in plotted) return 'Nothing to stack';
  if (!stackable(plotted.type)) return 'Only column, bar and area charts stack';
  if (plotted.series.length < 2) return 'Pick more Y columns, or split by a column, to stack';
  return '';
}

// The chart's own colours, the page's (app.css) in hex: the chart sits on the cell like the rest of it.
const PINTAIL_LIGHT: ThemeInput = {
  base: 'light',
  backgroundColor: '#ffffff',
  axis: { labelColor: '#5a625f', titleColor: '#5a625f', lineColor: '#c9d0cc', gridLineColor: '#e8ece9' },
  legend: { color: '#1b1f1e', hiddenColor: '#b5bcb8' },
  dataLabel: { color: '#1b1f1e' },
  tooltip: { backgroundColor: '#ffffff', borderColor: '#dde2df', color: '#1b1f1e' },
};
const PINTAIL_DARK: ThemeInput = {
  base: 'dark',
  backgroundColor: '#181d1c',
  axis: { labelColor: '#99a49f', titleColor: '#99a49f', lineColor: '#3a4442', gridLineColor: '#262e2c' },
  legend: { color: '#e6ebe8', hiddenColor: '#5b6662' },
  dataLabel: { color: '#e6ebe8' },
  tooltip: { backgroundColor: '#1e2422', borderColor: '#2b3331', color: '#e6ebe8' },
};

/** The options to draw `spec` (or the chart suggested) of `table` with; null when there is nothing to draw. */
export function chartOptions(table: Table, spec: ChartSpec | null, dark: boolean, height = 360): ChartOptions | null {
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
    theme: dark ? PINTAIL_DARK : PINTAIL_LIGHT,
    // one palette for both themes, so a series keeps its colour when the theme changes
    colors: PALETTE,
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
