//! `sitemap`: the pages the site asks a search engine to index. Registers and tables
//! only: variable ids can still move, so the sitemap leaves their addresses out.

use std::collections::BTreeSet;

use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;

use super::{Cache, Operation, Params, Server, component};
use crate::{Error, rows};

pub const OPERATIONS: &[Operation] = &[Operation {
    name: "sitemap",
    paths: &["/api/sitemap"],
    tool: None,
    description: "The public id of every register and table, for the site's sitemap.",
    params: &[],
    cache: Cache::Minute,
    run: sitemap,
    result: component::<Sitemap>,
}];

#[derive(Serialize, ToSchema)]
pub struct Sitemap {
    /// In id order. An implicit table shares its register's id, which is listed once.
    refs: Vec<String>,
}

fn sitemap(server: &Server, _: &Params) -> Result<Value, Error> {
    let base = server.catalog.connect()?;
    // A steward's own registers and tables are in its holdings.
    let held = server.catalog.connect_holdings()?;
    let mut refs = BTreeSet::new();
    for conn in std::iter::once(&base).chain(&held) {
        for (kind, sql) in [
            ("register", "SELECT pid FROM register"),
            ("table", "SELECT pid FROM tbl"),
        ] {
            let ids: Vec<String> = rows(conn, sql, [], |row| row.get(0))?;
            refs.extend(ids.into_iter().filter(|id| server.catalog.shows(kind, id)));
        }
    }
    let refs = refs.into_iter().collect();
    Ok(serde_json::to_value(Sitemap { refs }).expect("Sitemap serializes"))
}
