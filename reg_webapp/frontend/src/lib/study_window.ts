import type { CatalogPeriod, CatalogSegment, RegisterShow } from "./api";
import {
  catalogLastDate,
  catalogPeriodLabel,
  catalogPeriodWithin,
  grainOf,
  inGrain,
  periodDays,
  periodsLess,
  periodText,
  segmentYears,
} from "./catalog_period";
import type { ProjectStudyWindow } from "./project_data";
import { addIsoMonths, mergeIntervals } from "./reg_core";

/** A year window as a drawing takes it. */
export function yearSpan(
  window: ProjectStudyWindow | null,
): [number, number] | null {
  return window ? [window.from, window.to] : null;
}

/** Inclusive delivered years; an end the period leaves open is drawn to the
 * catalog bound but is not a delivery year, so it is flagged. */
export interface YearRun {
  from: number;
  to: number;
  openStart?: boolean;
  openEnd?: boolean;
}

function yearRuns(
  segments: readonly Pick<CatalogSegment, "period">[],
  bounds: readonly [number, number],
  axisStart: number,
): YearRun[] {
  const eras = segments
    .map(({ period }) => {
      const end = catalogLastDate(period);
      return {
        from: period.start
          ? Number(period.start.slice(0, 4))
          : period.end === null
            ? axisStart
            : bounds[0],
        to: end ? Number(end.slice(0, 4)) : bounds[1],
        openStart: period.start === null,
        openEnd: end === null,
      };
    })
    .filter((era) => era.from <= era.to)
    .sort((a, b) => a.from - b.from || a.to - b.to);
  const runs: YearRun[] = [];
  for (const era of eras) {
    const last = runs.at(-1);
    if (last && era.from <= last.to + 1) {
      if (era.to > last.to) last.openEnd = era.openEnd;
      else if (era.to === last.to) last.openEnd ||= era.openEnd;
      if (era.from === last.from) last.openStart ||= era.openStart;
      last.to = Math.max(last.to, era.to);
    } else runs.push({ ...era });
  }
  return runs;
}

/** Segments have half-open dates; the drawing uses inclusive year cells. */
export function columnYearRuns(
  segments: readonly Pick<CatalogSegment, "period">[],
  bounds: readonly [number, number],
  axisStart = bounds[0],
): ProjectStudyWindow[] {
  return yearRuns(segments, bounds, axisStart).map(({ from, to }) => ({
    from,
    to,
  }));
}

/** A date's place on a drawing's axis, in years: 1 July 1990 is about 1990.5. */
export function axisPosition(date: string): number {
  const year = Number(date.slice(0, 4));
  const start = Date.UTC(year, 0, 1);
  const day = Date.parse(`${date}T00:00:00Z`) - start;
  return year + day / (Date.UTC(year + 1, 0, 1) - start);
}

const DAY = 86_400_000;

/** A one-day period (a 31 December snapshot) has no length to draw: it takes
 * its calendar year, as its text does (DESIGN.md → Time). Any other period is
 * returned as it is. */
function snapshotYear(period: CatalogPeriod): CatalogPeriod {
  const { start, end } = period;
  if (
    start === null ||
    end === null ||
    Date.parse(`${end}T00:00:00Z`) - Date.parse(`${start}T00:00:00Z`) > DAY
  )
    return period;
  const year = Number(start.slice(0, 4));
  const day = (y: number) => `${String(y).padStart(4, "0")}-01-01`;
  return { start: day(year), end: day(year + 1) };
}

/** Where a lane draws segments: half-open spans of axis positions at their
 * real dates, so a school year and the next one abut instead of sharing a
 * year cell (#2408). A one-day period (a 31 December snapshot) has no length
 * to draw and takes its calendar year, as its text does (DESIGN.md → Time).
 * Open ends are drawn to the catalog bounds, as `columnYearRuns` draws them. */
export function columnDateRuns(
  segments: readonly Pick<CatalogSegment, "period">[],
  bounds: readonly [number, number],
  axisStart = bounds[0],
): { from: number; to: number }[] {
  const eras = segments
    .map(({ period }) => {
      const { start, end } = snapshotYear(period);
      return {
        from:
          start !== null
            ? axisPosition(start)
            : end === null
              ? axisStart
              : bounds[0],
        to: end !== null ? axisPosition(end) : bounds[1] + 1,
      };
    })
    .filter((era) => era.from < era.to);
  return joinRuns(eras);
}

/** The day at an axis position, `axisPosition` undone. */
export function axisDate(position: number): string {
  const year = Math.floor(position);
  const start = Date.UTC(year, 0, 1);
  const length = Date.UTC(year + 1, 0, 1) - start;
  const days = Math.round(((position - year) * length) / DAY);
  return new Date(start + days * DAY).toISOString().slice(0, 10);
}

/** What a coverage row marks: its runs, and with `yearly` an edition tick at
 * every new year inside one, so each calendar year is its own box. */
export function coverageMarks(
  runs: readonly { from: number; to: number }[],
  yearly: boolean,
) {
  const ticks = yearly
    ? runs.flatMap(({ from, to }) => {
        const first = Math.floor(from) + 1;
        return Array.from(
          { length: Math.max(Math.ceil(to) - first, 0) },
          (_, i) => first + i,
        );
      })
    : [];
  return { delivered: runs, ticks };
}

/** Spans of axis positions, joined where they overlap or touch. */
export function joinRuns(
  spans: readonly { from: number; to: number }[],
): { from: number; to: number }[] {
  const runs: { from: number; to: number }[] = [];
  for (const { from, to } of [...spans].sort((a, b) => a.from - b.from)) {
    const last = runs.at(-1);
    if (last && from <= last.to) last.to = Math.max(last.to, to);
    else runs.push({ from, to });
  }
  return runs;
}

/** The calendar years that lie whole inside a gap, in words; null where it
 * fills none. */
function wholeYearsText({ start, end }: CatalogPeriod): string | null {
  const first =
    Number(start?.slice(0, 4)) + (start?.endsWith("-01-01") ? 0 : 1);
  const next = Number(end?.slice(0, 4));
  return next > first
    ? catalogPeriodLabel({ start: `${first}-01-01`, end: `${next}-01-01` })
    : null;
}

/** The stretches between the drawn `parts` that `delivered`, what their tables
 * deliver as the drawing covers it, holds nothing of, each with its time in
 * words (DESIGN.md → Time). Only terms, quarters and months (`cadences`) have
 * words: tables of one such grain read in it, and tables of several grains in
 * the whole years none of them delivers in. */
export function deliveryGaps(
  parts: readonly { from: number; to: number }[],
  delivered: readonly CatalogPeriod[],
  cadences: readonly (string | null | undefined)[],
): { from: number; to: number; words: string }[] {
  const grains = new Set(cadences.map(grainOf));
  // Unread coverage says nothing.
  if (!delivered.length || [...grains].every((grain) => !grain)) return [];
  const runs = joinRuns(parts);
  return runs.slice(1).flatMap((next, i) =>
    periodsLess(
      [{ start: axisDate(runs[i].to), end: axisDate(next.from) }],
      delivered,
    ).flatMap((gap) => {
      const words =
        grains.size === 1
          ? periodText(inGrain(gap, cadences[0]))
          : wholeYearsText(gap);
      return words && gap.start && gap.end
        ? [{ from: axisPosition(gap.start), to: axisPosition(gap.end), words }]
        : [];
    }),
  );
}

// A table cadence's step in months, as the catalog names it (`reg-resolve`
// gaps); `day`, `irregular` and none have no step.
const CADENCE_MONTHS: Record<string, number> = {
  year: 12,
  half: 6,
  quarter: 3,
  month: 1,
};

/** What `displayedPeriods` reads of a delivery. */
type Delivery = Pick<
  CatalogSegment,
  "table" | "variable" | "period" | "file" | "release"
>;

/**
 * The period a lane draws each segment over: the one place a drawing reads
 * a segment's extent (its rows, its spans, its axis), so every lane shows a
 * delivery alike. A one-day period (a snapshot) takes its calendar year. A
 * delivery covers at least one step of its table's catalog cadence from its
 * first day, as the catalog measures gaps, so a yearly test taken in the
 * spring term draws its whole year, not half of one with a gap after it
 * (maintainer, #2661, 2026-11-25). A gap is drawn only where no delivery is.
 *
 * A delivery is a run of one variable's abutting days in one table and one
 * file (or release, where the segment names one): a split the catalog makes
 * inside a file (a changed wording, a rename) is no boundary, while two files
 * that touch stay two deliveries. Only the segment that ends a delivery is
 * stretched; a segment with an open end takes part in the run and keeps its
 * open end. Tables with no step (`day`, `irregular`) are drawn at their
 * dates. Text and the years to add keep the catalog's own periods.
 */
export function displayedPeriods<S extends Delivery>(
  segments: readonly S[],
  cadenceOf: (table: string) => string | null | undefined,
): (segment: S) => CatalogPeriod {
  const shown = new Map<S, CatalogPeriod>();
  const groups = Map.groupBy(segments, (segment) =>
    JSON.stringify([
      segment.table,
      segment.variable,
      segment.file ?? segment.release ?? null,
    ]),
  );
  for (const group of groups.values()) {
    const step = CADENCE_MONTHS[cadenceOf(group[0].table) ?? ""];
    // ISO days compare as text.
    const days = group.map((segment) => {
      const period = snapshotYear(segment.period);
      if (period !== segment.period) shown.set(segment, period);
      return { segment, period, held: periodDays(period) };
    });
    if (!step) continue;
    const deliveries = mergeIntervals(days.map(({ held }) => held));
    for (const {
      segment,
      period,
      held: [first, last],
    } of days) {
      if (period.start === null || period.end === null) continue;
      const delivery = deliveries.find(
        ([from, to]) => from <= first && last <= to,
      );
      if (delivery?.[1] !== last) continue;
      const stretched = addIsoMonths(delivery[0], step);
      if (stretched && stretched > period.end)
        shown.set(segment, { start: period.start, end: stretched });
    }
  }
  return (segment) => shown.get(segment) ?? segment.period;
}

/** A row's drawn parts at year scale (#2562, maintainer 2026-11-18): where a
 * table with no cadence delivers once in a calendar year and the parts cover
 * that delivery, they cover the whole year. `delivered` is the table's, as
 * `columnDateRuns` draws it. Once means one stretch inside the year, so a
 * school year is never widened. A table with a cadence is drawn at it
 * (`displayedPeriods`): a term, quarter or month it lacks stays a gap. */
export function wholeYears<T extends { from: number; to: number }>(
  parts: readonly T[],
  delivered: readonly { from: number; to: number }[],
  cadence: string | null | undefined,
): T[] {
  const out = parts.map((part) => ({ ...part }));
  if (CADENCE_MONTHS[cadence ?? ""] !== undefined) return out;
  const held = joinRuns(parts);
  for (const run of delivered) {
    const year = Math.floor(run.from);
    const once =
      run.to <= year + 1 &&
      !delivered.some(
        (other) => other !== run && other.from < year + 1 && other.to > year,
      );
    if (!once || !held.some((h) => h.from <= run.from && run.to <= h.to))
      continue;
    for (const part of out) {
      if (part.from <= run.from && part.to > run.from)
        part.from = Math.min(part.from, year);
      if (part.from < run.to && part.to >= run.to)
        part.to = Math.max(part.to, year + 1);
    }
  }
  return out;
}

/** A list row's delivered years (`VariableRow`): `columnYearRuns` less the
 * year-independent segments (both ends null, a timeless table's), which have
 * no dated years, so the row draws a bare track and they do not stretch the
 * axis (the server's `period_span` leaves them out too). A lane keeps them,
 * from the axis start, so their column stays pickable. Open ends stay
 * flagged, so the row says "from" or "through" rather than a bound year. */
export function datedYearRuns(
  segments: readonly Pick<CatalogSegment, "period">[],
  bounds: readonly [number, number],
): YearRun[] {
  return yearRuns(
    segments.filter(
      ({ period }) => period.start !== null || period.end !== null,
    ),
    bounds,
    bounds[0],
  );
}

/** A list row's bar and its years in words, from its periods. */
export function periodBar(
  periods: readonly CatalogPeriod[],
  bounds: readonly [number, number],
) {
  const rows = periods.map((period) => ({ period }));
  return { coverage: datedYearRuns(rows, bounds), years: segmentYears(rows) };
}

/** Table coverage, with open ends projected to catalog bounds only for drawing. */
export function tableYears(
  table: RegisterShow["tables"][number] | undefined,
  bounds: [number, number],
): ProjectStudyWindow | null {
  return table && !table.timeless
    ? (columnYearRuns([table], bounds)[0] ?? null)
    : null;
}

/** A register list row's delivered years, as catalog periods. The variable's own
 * period is the hull of its tables', with no gaps (#2562), so it is cut to what
 * its dated tables deliver (`delivered`, by table; null until read). A variable
 * in a timeless table as well as dated ones has an open hull, which
 * `datedYearRuns` drops whole; its dated tables then give its years. */
export function variablePeriods(
  variable: Pick<RegisterShow["variables"][number], "period" | "tables">,
  tables: readonly RegisterShow["tables"][number][],
  delivered: ReadonlyMap<string, readonly CatalogPeriod[]> | null,
): CatalogPeriod[] {
  const { start, end } = variable.period;
  const bounded = start !== null || end !== null;
  const own = tables.filter(
    (table) => !table.timeless && variable.tables.includes(table.fqid),
  );
  if (!delivered || own.length === 0)
    return bounded ? [variable.period] : own.map((table) => table.period);
  const periods = own.flatMap((table) => delivered.get(table.fqid) ?? []);
  if (!bounded) return periods;
  const hull = [periodDays(variable.period)];
  return periods.flatMap((period) => catalogPeriodWithin(period, hull));
}
