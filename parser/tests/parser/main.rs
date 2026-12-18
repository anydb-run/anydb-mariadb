mod ddl;
mod dml;
mod lexer;
mod match_against;
mod parser;
mod psm;
mod show;
mod syntax;
mod types;

use anydb_mariadb_parser::MariaDbParser;
use anydb_sql_ir::{IrStmt, QueryStmt, SelectCore, SetExpr, SqlParserSpi};

/// Parses with default options and panics on failure.
fn parse(sql: &str) -> Vec<IrStmt> {
  MariaDbParser::parse_sql(sql).expect("statement should parse")
}

fn select(sql: &str) -> QueryStmt {
  let mut statements = parse(sql);
  assert_eq!(statements.len(), 1, "expected one statement: {sql}");
  let Some(IrStmt::Select(query)) = statements.pop() else {
    panic!("expected a SELECT statement: {sql}");
  };
  *query
}

fn core(query: &QueryStmt) -> &SelectCore {
  let SetExpr::Select(core) = &query.body else {
    panic!("expected a select core");
  };
  core
}
