import type { JSX } from "@solidjs/web";
import { For, Show } from "solid-js";
import type { FileOf } from "./add_columns";
import type { CatalogSegment } from "./api";
import pageStyles from "./CatalogNodeView.module.css";
import { catalogHref, svCollator } from "./catalog";
import {
  catalogLastDate,
  catalogPeriodRuns,
  claimed,
  periodDays,
  periodsLess,
  segmentYears,
} from "./catalog_period";
import { distinct } from "./reactive";
import type { Definition } from "./ui/Definitions";
import styles from "./variable_facts.module.css";

/** One fact of a segment, keyed so equal values group; null when the catalog
 * does not state it, or states "no" for a fact shown only when yes, so the
 * row is left out rather than printed as "Not stated" or "No". */
type SegmentFact<T> = { key: string; value: T } | null;

/** A classification version's family, by the version's ref: its name is the
 * server's, from the classifications list. */
export type ClassFamilies = ReadonlyMap<string, { fqid: string; name: string }>;

const facts = (
  families: ClassFamilies,
): readonly {
  term: string;
  of: (row: CatalogSegment) => SegmentFact<() => JSX.Element>;
}[] => [
  // An identifier and a sensitive variable show as pills, so neither has a row.
  // The codes themselves have their own section; only the classification
  // they code is a fact here: its family once, whose page lists the versions
  // (#2319), else the version, by the name the server serves (never derived
  // from a ref; a row without one states no fact).
  {
    term: "Classification",
    of: (row) => {
      if (!row.classification) return null;
      const family = families.get(row.classification);
      const [ref, name] = family
        ? [family.fqid, family.name]
        : [row.classification, row.classification_name];
      return name
        ? {
            key: ref,
            value: () => (
              <a class="link" href={catalogHref(ref)}>
                {name}
              </a>
            ),
          }
        : null;
    },
  },
];

/** The segments grouped by one fact's value, in first-seen order, and
 * whether any segment leaves it unstated. */
export function groupFact<T>(
  segments: readonly CatalogSegment[],
  of: (row: CatalogSegment) => SegmentFact<T>,
) {
  const groups = new Map<string, { value: T; segments: CatalogSegment[] }>();
  let unstated = false;
  for (const segment of segments) {
    const fact = of(segment);
    if (!fact) {
      unstated = true;
      continue;
    }
    const group = groups.get(fact.key) ?? { value: fact.value, segments: [] };
    group.segments.push(segment);
    groups.set(fact.key, group);
  }
  return { groups: [...groups], unstated };
}

/** The years a table's name ends on: a span ("1968-1997"), or an open start
 * ("från 1998-", "fr.o.m. januari 2015", "2017 och senare"). */
const NAMED_YEARS =
  /(\d{4})\s*[-–]\s*(\d{4})?$|(?:fr\.?\s?o\.?\s?m\.?|från och med)\s+(?:januari\s+)?(\d{4})$|(\d{4}) och senare$/i;

/** Whether `name` already says `years`, as `segmentYears` words them. An open
 * start says the years from it that still go on: `latest` is the last year any
 * of the variable's rows reaches, and a year short of it is a later delivery
 * not yet in. */
function nameSays(name: string, years: string, latest: number): boolean {
  const [, from, to, since, after] = NAMED_YEARS.exec(name) ?? [];
  if (to) return years === `${from}–${to}`;
  const start = from ?? since ?? after;
  if (!start) return false;
  if (years === `From ${start}`) return true;
  const [first, last = first] = years.split("–");
  return first === start && Number(last) >= latest - 1;
}

/** `years` after other words: "from 1961". */
const midSentence = (years: string) =>
  years.replace(/From|Through/g, (word) => word.toLowerCase());

/** The years of rows by where they are stated, first delivered first: each
 * table's by name where `all`, the variable's rows, lie in several, and each
 * parallel file's by name. Years stand alone only for a variable in one table
 * without parallel files, and are left out where the table's name says them. */
function placedYears(
  segments: readonly CatalogSegment[],
  all: readonly CatalogSegment[],
  fileOf: FileOf,
) {
  const several = new Set(all.map((row) => row.table)).size > 1;
  const filed = new Set(all.flatMap((row) => (fileOf(row) ? [row.table] : [])));
  const places = new Map<string, CatalogSegment[]>();
  /** The table name each place opens with, where it names one. */
  const tables = new Map<string, string>();
  const latest = Math.max(
    ...all.map((row) => Number(catalogLastDate(row.period)?.slice(0, 4) ?? 0)),
  );
  for (const segment of segments) {
    const file = fileOf(segment);
    const table = segment.table_name;
    const place = several
      ? [table, file].filter(Boolean).join(", ")
      : file || (filed.has(segment.table) ? table : "");
    if (place && place !== file) tables.set(place, table);
    places.set(place, [...(places.get(place) ?? []), segment]);
  }
  const first = (rows: readonly CatalogSegment[]) =>
    rows.map((row) => row.period.start ?? "").sort()[0] ?? "";
  return (
    [...places]
      .sort(
        ([a, x], [b, y]) =>
          first(x).localeCompare(first(y)) || svCollator.compare(a, b),
      )
      // A place or its years can hold commas, so semicolons set them apart.
      .map(([place, rows]) => {
        const years = segmentYears(rows) ?? "";
        const said = nameSays(tables.get(place) ?? "", years, latest);
        if (!place || said) return place || years;
        return `${place} ${midSentence(years)}`;
      })
      .join("; ")
  );
}

/** A fact's years, muted, as a fact that differs by period lists them; named by
 * table and parallel file where `within` is given. */
export function FactYears(props: {
  segments: readonly CatalogSegment[];
  within?: { rows: readonly CatalogSegment[]; fileOf: FileOf };
}) {
  return (
    <span class={[styles.years, props.within && styles.named]}>
      {props.within
        ? placedYears(props.segments, props.within.rows, props.within.fileOf)
        : segmentYears(props.segments)}
    </span>
  );
}

/** Whether the variable these rows are of is sensitive, which every row says
 * alike. */
export const isSensitive = (segments: readonly CatalogSegment[]) =>
  segments.some((segment) => segment.sensitive === true);

/** Whether SCB's marked and unmarked columns share years, so that "only for"
 * the marked ones would be false. */
function sharesYears(
  stated: NonNullable<CatalogSegment["source_sensitive"]>,
): boolean {
  const told = (periods: typeof stated.marked) =>
    periods.map((period) => periodDays(claimed(period)));
  const unmarked = told(stated.unmarked);
  return told(stated.marked).some(([first, last]) =>
    unmarked.some(([from, to]) => first <= to && from <= last),
  );
}

/** The sentence on SCB's own inconsistent marking of the variable these rows are
 * of, calling it `name`; null where SCB states one thing or nothing (DESIGN.md →
 * Components → Sensitive). Where marked and unmarked columns share years, it
 * says that instead. */
export function scbMarking(
  segments: readonly CatalogSegment[],
  name = "it",
): string | null {
  const stated = segments[0]?.source_sensitive;
  if (!stated) return null;
  const years = catalogPeriodRuns(stated.marked);
  if (sharesYears(stated) || years === null)
    return `SCB marks ${name} in some columns and not in others, even for the same years.`;
  const said = midSentence(years);
  return `SCB marks ${name} only ${/^(from|through)/.test(said) ? "" : "for "}${said}.`;
}

const listed = (names: readonly string[]) =>
  [...distinct(names)].sort(svCollator.compare).join(", ");

/** A group member as the page's words name it. */
interface Member {
  name: string;
  segments: readonly CatalogSegment[];
  lane?: { name: string };
}

/** `member`'s name, told apart where other members share it by the first of
 * these that does: the lane's title, the column names, the table names, the
 * years. Null where none does. */
function memberName(member: Member, members: readonly Member[]): string | null {
  const namesakes = members.filter((other) => other.name === member.name);
  if (namesakes.length === 1) return member.name;
  const tells: ((member: Member) => string | undefined)[] = [
    ({ name, lane }) => (lane?.name === name ? undefined : lane?.name),
    ({ segments }) => listed(segments.map((segment) => segment.column)),
    ({ segments }) => listed(segments.map((segment) => segment.table_name)),
    ({ segments }) => segmentYears(segments),
  ];
  for (const tell of tells) {
    const told = tell(member);
    if (told && namesakes.filter((other) => tell(other) === told).length === 1)
      return `${member.name} (${told})`;
  }
  return null;
}

/** The sentence on SCB's marking of a group whose members are all sensitive, or
 * null where it is consistent for each. One member it marks inconsistently is
 * named; more are counted. Where nothing tells the named one from its
 * namesakes, the sentence states no years. */
export function groupMarking(members: readonly Member[]): string | null {
  const marks = members.flatMap(({ segments }) => {
    const stated = segments[0]?.source_sensitive;
    return stated ? [stated] : [];
  });
  if (marks.length > 1) {
    const only = marks.some(sharesYears)
      ? "in some years or columns"
      : "for some years";
    return `SCB marks ${marks.length} of these variables only ${only}.`;
  }
  const member = members.find(({ segments }) => segments[0]?.source_sensitive);
  if (!member) return null;
  const name = memberName(member, members);
  return name
    ? scbMarking(member.segments, name)
    : `SCB marks ${member.name} inconsistently.`;
}

/** The lines saying which of a group's members state the value keyed `key`: up to
 * three by name, each with its own years where it does not state it in all of
 * them; more as one "N of M variables", with their pooled years where any of
 * them does not. */
function statedBy(
  key: string,
  of: (row: CatalogSegment) => SegmentFact<unknown>,
  members: readonly Member[],
): string[] {
  const stating = members.flatMap((member) => {
    const rows = member.segments.filter((row) => of(row)?.key === key);
    if (rows.length === 0) return [];
    const unstated = periodsLess(
      member.segments.map((row) => claimed(row.period)),
      rows.map((row) => claimed(row.period)),
    );
    return [{ member, rows, partly: unstated.length > 0 }];
  });
  const years = (rows: readonly CatalogSegment[]) =>
    midSentence(segmentYears(rows));
  if (stating.length > 3) {
    const counted = `${stating.length} of ${members.length} variables`;
    const pooled = stating.some(({ partly }) => partly)
      ? years(stating.flatMap(({ rows }) => rows))
      : "";
    return [pooled ? `${counted}, ${pooled}` : counted];
  }
  return stating.map(({ member, rows, partly }) => {
    const name = memberName(member, members) ?? member.name;
    const own = partly ? years(rows) : "";
    return own ? `${name}, ${own}` : name;
  });
}

/** The facts of a variable's or a group's segments (DESIGN.md → Detail pane):
 * a fact every segment states alike is one value; one that differs lists each
 * value with its years; a fact no segment states is left out. Where a group's
 * `members` do not all state one and the same value, each value says which of
 * them state it instead. */
export function segmentFacts(
  segments: readonly CatalogSegment[],
  families: ClassFamilies,
  members?: readonly Member[],
): Definition[] {
  return facts(families).flatMap(({ term, of }) => {
    const { groups, unstated } = groupFact(segments, of);
    if (groups.length === 0) return [];
    if (groups.length === 1 && !unstated)
      return [{ term, value: groups[0][1].value() }];
    const allStateOne =
      groups.length === 1 &&
      members?.every((member) => member.segments.some((row) => of(row)));
    const tellWho = allStateOne ? undefined : members;
    return [
      {
        term,
        value: (
          <ul class={[pageStyles.plainList, tellWho && styles.byMember]}>
            <For each={groups}>
              {([key, group]) => (
                <li>
                  {group.value()}{" "}
                  {/* The members take their own lines: a member's name often
                      repeats the value's words. */}
                  <Show
                    when={tellWho}
                    fallback={<FactYears segments={group.segments} />}
                  >
                    {(who) => (
                      <ul
                        class={[
                          pageStyles.plainList,
                          styles.years,
                          styles.named,
                        ]}
                      >
                        <For each={statedBy(key, of, who())}>
                          {(line) => <li>{line}</li>}
                        </For>
                      </ul>
                    )}
                  </Show>
                </li>
              )}
            </For>
          </ul>
        ),
      },
    ];
  });
}
