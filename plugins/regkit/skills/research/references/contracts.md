# Questions and source contracts

## Questions

Each Markdown ticket has stable id, title, status and depends_on frontmatter. Add
evidence or run references and supersession links when there are any. Tickets are plain
Markdown: no validator. Keep question, rationale, method, answer, evidence and
limitations in readable prose.

Use a small status vocabulary, e.g. proposed, ready, awaiting-results, reviewed, closed,
superseded. Distinguish answered, inconclusive and rejected outcomes in prose. Mock
verification is not an empirical answer. Closing hides a ticket from the active board,
not from history. A changed source definition flags dependent findings for review; it
does not invalidate them by itself.

## Source contracts

Document the relevant columns and types, source filename and format, entity or grain,
uniqueness, year coverage, units and encoding, sentinel values, cardinality, timing and
the evidence for each. Keep ids exact; avoid floating-point conversion. Do not assume
every Swedish source uses the same encoding or identifiers. Distinguish absent rows,
missing values, zero, conflicting classifications and suppression. Keep source-validity
bounds apart from analysis eligibility: valid out-of-sample cohorts must not fail global
assertions.

Keep lookup tables the project takes from elsewhere, with their revision and provenance.
Read only the columns and partitions needed. A bridge for an existing input format stays
narrow and on the server; never export individual-level bridge files.
