use duckdb::{Connection, Result, ResultType};

#[test]
fn result_type_tracks_the_last_execution() -> Result<()> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("CREATE TABLE t (id INTEGER)")?;

    let mut select = conn.prepare("SELECT id FROM t")?;
    assert_eq!(select.result_type(), None);
    let rows = select.query([])?;
    assert_eq!(rows.as_ref().unwrap().result_type(), Some(ResultType::QueryResult));
    drop(rows);

    let mut insert = conn.prepare("INSERT INTO t VALUES (1)")?;
    assert_eq!(insert.result_type(), None);
    insert.execute([])?;
    assert_eq!(insert.result_type(), Some(ResultType::ChangedRows));

    let mut returning = conn.prepare("INSERT INTO t VALUES (2) RETURNING id")?;
    let rows = returning.query([])?;
    assert_eq!(rows.as_ref().unwrap().result_type(), Some(ResultType::QueryResult));
    Ok(())
}

#[test]
fn result_type_tracks_failures_and_reexecution() -> Result<()> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("CREATE TABLE t (id INTEGER UNIQUE)")?;
    let mut insert = conn.prepare("INSERT INTO t VALUES (?)")?;
    insert.execute([1])?;
    assert_eq!(insert.result_type(), Some(ResultType::ChangedRows));
    assert!(insert.execute([]).is_err());
    assert_eq!(insert.result_type(), Some(ResultType::ChangedRows));
    assert!(insert.execute([1]).is_err());
    assert_eq!(insert.result_type(), None);
    insert.execute([2])?;
    assert_eq!(insert.result_type(), Some(ResultType::ChangedRows));
    Ok(())
}

#[test]
fn cached_statement_starts_without_an_executed_result() -> Result<()> {
    let conn = Connection::open_in_memory()?;
    {
        let mut stmt = conn.prepare_cached("SELECT 1 AS x")?;
        let rows = stmt.query([])?;
        assert_eq!(rows.as_ref().unwrap().result_type(), Some(ResultType::QueryResult));
    }
    let stmt = conn.prepare_cached("SELECT 1 AS x")?;
    assert_eq!(stmt.result_type(), None);
    assert_eq!(stmt.column_name(0)?, "x");
    Ok(())
}
