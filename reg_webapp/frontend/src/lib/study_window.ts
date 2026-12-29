import type { CatalogPeriod, CatalogSegment, RegisterShow } from "./api";
import {
  catalogLastDate,
  catalogPeriodWithin,
  periodDays,
  segmentYears,
  snapshotYear,
} from "./catalog_period";
import type { ProjectStudyWindow } from "./project_data";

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

/** Where a lane draws segments: half-open spans of axis positions at their
 * real dates, so a school year and the next one abut instead of sharing a
 * year cell (#2408), and a year, school year, term or quarter is the interval
 * of its dates (`snapshotYear` for a one-day one). Nothing is widened. Open
 * ends are drawn to the catalog bounds, as `columnYearRuns` draws them. */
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
