use anydb_mariadb_parser::MariaDbParser;
use anydb_sql_ir::{IrExpr, SetScope, SqlParserSpi};

use super::{core, parse, select};

fn parse_err(sql: &str) {
  assert!(MariaDbParser::parse_sql(sql).is_err(), "{sql}");
}

#[test]
fn scoped_variables_keep_their_typed_node() {
  let session = select("SELECT @@session.sql_mode");
  assert_eq!(
    core(&session).item_li[0].expr,
    IrExpr::SystemVar {
      scope: Some(SetScope::Session),
      name: "sql_mode".into(),
    }
  );

  let global = select("SELECT @@global.max_connections");
  assert_eq!(
    core(&global).item_li[0].expr,
    IrExpr::SystemVar {
      scope: Some(SetScope::Global),
      name: "max_connections".into(),
    }
  );

  let bare = select("SELECT @@sql_mode");
  assert_eq!(
    core(&bare).item_li[0].expr,
    IrExpr::SystemVar {
      scope: None,
      name: "sql_mode".into(),
    }
  );

  let user = select("SELECT @counter");
  assert_eq!(
    core(&user).item_li[0].expr,
    IrExpr::UserVar("counter".into())
  );
}

#[test]
fn comment_only_scripts_are_rejected() {
  parse_err("-- only a comment");
  parse_err("/* only a comment */");
}

#[test]
fn deeply_nested_expressions_are_rejected_by_the_depth_budget() {
  let deep = format!("SELECT {}1{}", "(".repeat(200), ")".repeat(200));
  parse_err(&deep);
  let shallow = format!("SELECT {}1{}", "(".repeat(20), ")".repeat(20));
  parse(&shallow);
}

#[test]
fn collate_without_a_collation_name_is_rejected() {
  parse_err("SELECT 'a' COLLATE");
  parse_err("CREATE TABLE t (a VARCHAR(10) COLLATE)");
}

#[test]
fn dangling_transaction_keywords_are_rejected() {
  parse_err("COMMIT AND");
  parse_err("COMMIT NO");
  parse_err("BEGIN WITH");
  parse_err("BEGIN READ");
  parse_err("ROLLBACK AND");
}

#[test]
fn complete_transaction_qualifiers_are_accepted() {
  parse("COMMIT AND NO CHAIN NO RELEASE");
  parse("COMMIT AND CHAIN RELEASE");
  parse("BEGIN READ ONLY");
  parse("BEGIN READ WRITE");
  parse("START TRANSACTION WITH CONSISTENT SNAPSHOT");
  parse("ROLLBACK WORK AND NO CHAIN NO RELEASE");
}

#[test]
fn dangling_group_by_rollup_is_rejected() {
  parse_err("SELECT * FROM t GROUP BY a WITH");
  parse("SELECT * FROM t GROUP BY a WITH ROLLUP");
}

#[test]
fn unterminated_partition_lists_and_index_hints_are_rejected() {
  parse_err("SELECT * FROM t PARTITION (p");
  parse_err("SELECT * FROM t USE INDEX (a");
  parse_err("SELECT * FROM t PARTITION p");
  parse("SELECT * FROM t PARTITION (p0)");
  parse("SELECT * FROM t USE INDEX (a)");
  parse("SELECT * FROM t FORCE INDEX FOR ORDER BY (a)");
}

#[test]
fn missing_column_and_option_identifiers_are_rejected() {
  parse_err("CREATE TABLE t (a INT CHARACTER SET)");
  parse_err("CREATE TABLE t (a INT SRID)");
  parse_err("CREATE TABLE t (a INT) ENGINE=");
  parse_err("CREATE TABLE t (a INT) COMMENT");
}
