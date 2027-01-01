# Privacy Policy

This policy covers the `regkit` plugin, its local tools, the website `https://regkit.se`
and the data stewards' catalogs the plugin author hosts, such as `https://data.swecov.se`.
The plugin is a bundle for Codex and Claude Code. It ships skills and connects to a hosted
register metadata catalog operated by the plugin author: the global catalog at
`https://regkit.se/mcp`. The website is the toolkit's pages and the catalog browser.

## Data handling

- **Queries leave your machine.** When your agent calls a catalog tool, the tool's
  arguments are sent to the hosted server: search terms, register and variable names,
  column names passed to `resolve`, and any `project_data.json` document passed to
  `order`. Do not put personal data or confidential material in these arguments.
  The local tools `reg-mock order` and `reg-mock fetch` call a catalog themselves and send
  it the whole `project_data.json`, from your machine.
  Each call goes to the server it names: in a project that adds a steward's catalog (its
  `steward-catalog` server), a call to it goes to the steward, and a call to the
  plugin's global `catalog`, still available there, goes to the global server.
- The server answers from register metadata only (schemas, value codes, documentation),
  not microdata.
- **Usage statistics.** The hosted catalogs (`https://regkit.se` and each steward catalog
  the plugin author hosts, with their catalog browsers and `/mcp`) record one entry per
  request, kept 3 months,
  read only by the plugin author to see what is used and what fails. An entry holds the
  catalog, the tool or operation, the register or variable ids the request names (for
  the MCP `order` tool, the variables in the project), the search text with any run of
  six or more digits and anything shaped like an email address replaced by `<redacted>`,
  the number of results, the error code, the response status, size and time, whether the
  edge cache answered, the client family read from the User-Agent (for example Claude,
  Cursor, a browser) and the country. It holds no IP address, user id, cookie or raw User-Agent,
  and nothing that links one request to another. Search text is never shown to other
  users. Nothing else from a `project_data.json` is recorded. The regkit.se start page
  itself is not recorded; the catalog API calls it makes (the site's settings, the lists of
  data holders and classifications, and the check of a project that is open in the
  browser, below) are counted like any other browsing.
- **Monthly totals, kept longer than 3 months.** Once a month, totals of these entries are
  saved in a private repository of the plugin author, with no time limit: the number of
  requests per catalog, operation and way in (the catalog browser, `/mcp` or the HTTP
  API), and the catalog ids opened or added to a project most (at most 200 rows, each
  with its way in and count). Of what a request names, only values written like a catalog
  id are saved. The totals hold no search text, country or client family.
- **The catalog browser** (on regkit.se and the stewards' hosts) handles a project draft in
  four ways:
  - **Kept in the browser.** The draft is saved in the browser's local storage, on your
    machine only. So are the copy you last downloaded, to show whether the draft has
    changed since, and a count of the page's recent requests to the catalog, to stay under
    the server's limit.
  - **Sent for checking.** While a project is open in the browser, the browser sends it
    to the catalog's server to check it. A project with tables is sent whole: each time
    the site is opened or reloaded, when you open a project file, about a third of a
    second after each edit, when you press "Retry", and when you press "Generate order"
    on a data steward's site. A project without tables is sent
    whole in the same way if it was made for another catalog than the site's. On the page
    of a variable or a group, the browser also sends, when the page opens, when the
    project changes, when you change "Years to add" and when you press "Retry", the
    project's study years and settings (not its name) with that page's variables and
    everything the project holds for the tables on that page except their other variables:
    their years, deliveries, unit and unit key, the folder, file names and file layout
    entered for them, and those variables' own settings. This is to see which can be added.
    Each request is recorded only as a usage entry
    (above) with the request statistics: none of the draft's variables or other content,
    and the draft itself is not stored. Keep personal data and confidential material out
    of a draft you open in the hosted browser.
  - **Read from the catalog.** To show a project, the project page asks the catalog about
    the registers, tables and variables the project names. These are ordinary catalog
    requests, recorded like any other browsing: the usage entry holds the register or
    table id, and that id can be counted in the monthly totals. Of a project's values,
    these requests send only text written like a catalog id (of a register, or of a
    table or variable in one: two or three parts of lowercase letters `a` to `z`,
    digits and hyphens, with `/` between them); any other value is not sent, and the
    page shows it as written. The register part (the first two parts) of a `table` in a
    file the page has opened is asked about when that part is written like an id, even
    if the rest is not. For a file it cannot open, the page reads `table`, `variable` and
    `classification` where each error is, and asks about the register part only of a
    value that is wholly written like an id. An id is sent whether or not the catalog
    has it, and the usage entry records it, cut to 200 characters and with digits
    replaced as in search text. A request the catalog refuses is not counted in the
    monthly totals.
  - **Pick record.** Adding a variable records the variable id, the browser family and
    the country, kept 3 months; the id can also be counted in the monthly totals. An
    `order` call your agent makes over MCP is recorded the same way: beside the request's
    own entry, one entry for each variable in the project (at most 100), with the client
    family in place of the browser's.

  The `data.swecov.se` website also uses Cloudflare Web Analytics, which sets no cookie.
- **Sites with a password.** A data steward's site that asks for a password sets one
  cookie when you give it, so that you stay signed in for 30 days. The cookie holds the
  time it runs out and a signature, nothing about you. It is removed from each request
  before the catalog server sees it, and it is not recorded.
- **Feedback.** The global catalog's `feedback` tool sends the plugin author a note your
  agent writes, only after you have seen the exact text and agreed. The catalog browser
  on regkit.se has the same as "Report a problem": a form that sends your text with the
  page's address and the catalog version, both shown before you send. In both, runs of
  six or more digits and anything shaped like an email address in the text are replaced
  by `<redacted>`. The note is emailed to the plugin author with the catalog version, the
  client family, the country and the time, and read by a person; it is not stored
  anywhere else. The form takes an email address for a reply if you give one: it goes
  only into that email, so the author can answer, and is not recorded or stored
  anywhere else. The tool has no reply (file an issue for one).

- Apart from that, the catalog server keeps only a short-lived per-client-address
  counter for rate limiting. Cloudflare and Fly.io, which host it, may log requests and
  connection metadata such as IP addresses under their own policies.
- **Update check.** In Claude Code the plugin asks GitHub for the toolkit's latest release
  when a session starts, and keeps the answer for a day. The request goes to
  `api.github.com` and holds nothing about you or your project; GitHub sees your IP
  address, as for any request. `REG_NO_UPDATE_CHECK=1` turns the check off. Installing or
  updating the local tools also downloads from GitHub. When the GitHub CLI (`gh`) is
  signed in, the installer also checks each file's build attestation, which contacts
  GitHub and Sigstore (`tuf-repo-cdn.sigstore.dev`, `tuf-repo.github.com` and
  `tmaproduction.blob.core.windows.net`).
- **The runner (`reg-run`).** Its commands talk to the research server you name, over
  your own ssh connection, and to no server of the plugin author. They send the code you
  push and your commands, and bring back status codes, a person's notes and the results a
  person has approved. `reg-run update` asks GitHub for the toolkit's release, through the
  GitHub CLI, and copies it to that server. On the server, the runner downloads R packages
  from the package repositories its owner allows.
- The plugin is designed so that row-level MONA data must not leave MONA. Only aggregate
  statistics may be exported, and the researcher remains responsible for reviewing every
  export before it leaves MONA.

The agent host you run the plugin in (Codex or Claude Code) applies its own data
handling policy to the conversation, including the tool results.

## Contact

Questions can be directed to Adam Altmejd at `adam@altmejd.se`. Bug reports and
documentation fixes are welcome at
<https://github.com/adamaltmejd/regkit/issues>.
