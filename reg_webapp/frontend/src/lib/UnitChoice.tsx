import { Show } from "solid-js";
import type { ProjectData, ProjectSource } from "./project_data";
import styles from "./SourceCard.module.css";
import { setSourceUnit } from "./source_edits";
import { Select } from "./ui/Select";

type Unit = NonNullable<ProjectSource["unit"]>;

// A `Record`, so a value the schema adds fails the type check until it is named.
const NAMES: Record<Unit, string> = {
  person: "Persons",
  firm: "Firms",
  workplace: "Workplaces",
  "activity-unit": "Activity units",
  "household-or-family": "Households or families",
  school: "Schools",
  property: "Properties",
  dwelling: "Dwellings",
  "assessment-unit": "Tax assessment units",
  other: "Other",
};
const UNITS = Object.entries(NAMES).map(([id, name]) => ({ id, name }));

/** What mock data makes of a choice that is neither persons nor firms, whose ids
 * do not join those of person or firm tables. */
function idsNote(unit: Unit) {
  if (unit === "person" || unit === "firm") return null;
  const joins =
    unit === "other"
      ? "They match no other table."
      : "They do not match id columns in person or firm tables, and match other tables about the same thing only where the project names the id column.";
  return `Mock data makes up these ids. ${joins}`;
}

/** What a table's rows are about, on its card. The order does not read it, but
 * mock data is refused without it (`unit_missing`). Where the table's row key does
 * not settle it (`show`'s `unit`, which `ProjectEditor` fills in), the card says it
 * is needed until one is chosen. */
export function UnitChoice(props: {
  draft: ProjectData;
  sourceIndex: number;
  table: string;
  /** The card's `createSourceEdit`. */
  edit: (candidate: ProjectData) => boolean;
}) {
  const unit = () => props.draft.sources[props.sourceIndex]?.unit ?? null;
  const note = () => {
    const chosen = unit();
    return chosen ? idsNote(chosen) : "Needed to make mock data.";
  };
  return (
    <div class={styles.choice}>
      <div class={styles.controls}>
        <Select
          label="Rows are about"
          aria-label={`Rows are about, in ${props.table}`}
          placeholder="Choose one"
          value={unit()}
          options={UNITS}
          onChange={(value) =>
            props.edit(
              setSourceUnit(props.draft, props.sourceIndex, value as Unit),
            )
          }
        />
      </div>
      <Show when={note()}>{(text) => <p class={styles.note}>{text()}</p>}</Show>
    </div>
  );
}
