//! `MATCH ... AGAINST` parsing and lowering.

use anydb_mariadb_parser::MariaDbParser;
use anydb_sql_ir::{FuncCall, IrExpr, QueryStmt, SqlParserSpi};

use super::{core, select};

fn match_call(query: &QueryStmt) -> &FuncCall {
  let IrExpr::FuncCall(call) = &core(query).item_li[0].expr else {
    panic!("expected a function call");
  };
  call
}

fn text_of(expr: &IrExpr) -> &str {
  let IrExpr::Text(text) = expr else {
    panic!("expected a text literal");
  };
  text.as_str()
}

#[test]
fn default_mode_lowers_to_natural_language() {
  let query = select("SELECT MATCH(title, body) AGAINST ('quick fox') FROM article");
  let call = match_call(&query);
  assert_eq!(
    call.name.last().map(|name| name.as_str()),
    Some("match_against")
  );
  assert_eq!(call.arg_li.len(), 4);
  assert!(matches!(
    &call.arg_li[0],
    IrExpr::Column { name, .. } if name.as_str() == "title"
  ));
  assert!(matches!(
    &call.arg_li[1],
    IrExpr::Column { name, .. } if name.as_str() == "body"
  ));
  assert_eq!(text_of(&call.arg_li[2]), "quick fox");
  assert_eq!(text_of(&call.arg_li[3]), "natural");
}

#[test]
fn boolean_mode_is_carried_as_the_trailing_literal() {
  let query =
    select("SELECT MATCH(title) AGAINST ('+apple -macintosh' IN BOOLEAN MODE) FROM article");
  let call = match_call(&query);
  assert_eq!(call.arg_li.len(), 3);
  assert_eq!(text_of(&call.arg_li[1]), "+apple -macintosh");
  assert_eq!(text_of(&call.arg_li[2]), "boolean");
}

#[test]
fn natural_language_with_query_expansion_is_recognised() {
  let query = select(
    "SELECT MATCH(body) AGAINST ('fox' IN NATURAL LANGUAGE MODE WITH QUERY EXPANSION) FROM t",
  );
  let expanded = match_call(&query);
  assert_eq!(text_of(&expanded.arg_li[2]), "natural_expansion");

  let query = select("SELECT MATCH(body) AGAINST ('fox' WITH QUERY EXPANSION) FROM t");
  let direct = match_call(&query);
  assert_eq!(text_of(&direct.arg_li[2]), "natural_expansion");
}

#[test]
fn match_against_can_appear_in_a_where_clause() {
  let query =
    select("SELECT id FROM article WHERE MATCH(title, body) AGAINST ('search' IN BOOLEAN MODE)");
  let Some(predicate) = &core(&query).where_clause else {
    panic!("expected a WHERE predicate");
  };
  assert!(matches!(predicate.as_ref(), IrExpr::FuncCall(_)));
}

#[test]
fn malformed_match_against_is_rejected() {
  for sql in [
    "SELECT MATCH() AGAINST ('x') FROM t",
    "SELECT MATCH(a) AGAINST ('x' IN BOOLEAN) FROM t",
    "SELECT MATCH(a) AGAINST ('x' IN NATURAL MODE) FROM t",
    "SELECT MATCH(a) AGAINST ('x' IN) FROM t",
  ] {
    assert!(MariaDbParser::parse_sql(sql).is_err(), "{sql}");
  }
}
