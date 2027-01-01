import { Show } from "solid-js";
import type { ProjectData, ProjectSource } from "./project_data";
import styles from "./SourceCard.module.css";
import { setSourceUnit } from "./source_edits";
import { Select } from "./ui/Select";

type Unit = NonNullable<ProjectSource["unit"]>;

const UNITS: { id: Unit; name: string }[] = [
  { id: "person", name: "Persons" },
  { id: "firm", name: "Firms" },
];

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
  return (
    <div class={styles.choice}>
      <div class={styles.controls}>
        <Select
          label="Rows are about"
          aria-label={`Rows are about, in ${props.table}`}
          placeholder="Choose persons or firms"
          value={unit()}
          options={UNITS}
          onChange={(value) =>
            props.edit(
              setSourceUnit(props.draft, props.sourceIndex, value as Unit),
            )
          }
        />
      </div>
      <Show when={!unit()}>
        <p class={styles.note}>Needed to make mock data.</p>
      </Show>
    </div>
  );
}
