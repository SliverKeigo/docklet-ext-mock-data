use std::io::{self, Read, Write};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    #[serde(default)]
    dialect: String,
    #[serde(default)]
    options: Value,
    #[serde(default)]
    data: DataInput,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DataInput {
    #[serde(default)]
    source_table: Option<TableInput>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TableInput {
    #[serde(default)]
    schema: String,
    table: String,
    #[serde(default)]
    dialect: Option<String>,
    #[serde(default)]
    columns: Vec<ColumnInput>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ColumnInput {
    name: String,
    #[serde(default)]
    data_type: String,
    #[serde(default = "default_true")]
    nullable: bool,
    #[serde(default)]
    primary_key: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ExtView {
    Sql {
        label: String,
        sql: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        hint: Option<String>,
    },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ExtExport {
    label: String,
    file_name: String,
    ext: String,
    content: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Response {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    subtitle: Option<String>,
    views: Vec<ExtView>,
    exports: Vec<ExtExport>,
}

struct Rng(u64);

impl Rng {
    fn from_seed_str(s: &str) -> Self {
        let mut h: u64 = 0x9e37_79b9_7f4a_7c15;
        if let Ok(n) = s.trim().parse::<u64>() {
            h ^= n.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        } else {
            for b in s.bytes() {
                h = h.wrapping_mul(0x1000_0000_01b3) ^ u64::from(b);
            }
        }
        Self(h.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn range(&mut self, max: usize) -> usize {
        if max == 0 { 0 } else { (self.next_u64() as usize) % max }
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.range(items.len())]
    }
}

fn quote_ident(name: &str, dialect: &str) -> String {
    match dialect {
        "mysql" => format!("`{}`", name.replace('`', "``")),
        "mssql" => format!("[{}]", name.replace(']', "]]")),
        "oracle" => {
            let simple = !name.is_empty()
                && name.bytes().enumerate().all(|(i, b)| {
                    if i == 0 {
                        b.is_ascii_uppercase()
                    } else {
                        b.is_ascii_uppercase() || b.is_ascii_digit() || matches!(b, b'_' | b'$' | b'#')
                    }
                });
            if simple { name.to_string() } else { format!("\"{}\"", name.replace('"', "\"\"")) }
        }
        _ => format!("\"{}\"", name.replace('"', "\"\"")),
    }
}

fn quote_string(s: &str, dialect: &str) -> String {
    if dialect == "mysql" {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "''"))
    } else if dialect == "mssql" && !s.is_ascii() {
        format!("N'{}'", s.replace('\'', "''"))
    } else {
        format!("'{}'", s.replace('\'', "''"))
    }
}

fn parse_type_params(dt: &str) -> (String, Option<usize>, Option<usize>) {
    let upper = dt.trim().to_uppercase();
    let Some(open) = upper.find('(') else {
        return (upper, None, None);
    };
    let base = upper[..open].trim().to_string();
    let inside = upper[open + 1..].split(')').next().unwrap_or("");
    let mut parts = inside.split(',');
    let p = parts
        .next()
        .and_then(|s| s.split_whitespace().next())
        .and_then(|s| s.parse::<usize>().ok());
    let s = parts
        .next()
        .and_then(|s| s.split_whitespace().next())
        .and_then(|s| s.parse::<usize>().ok());
    (base, p, s)
}

fn clamp_chars(s: &str, max_len: Option<usize>) -> String {
    match max_len {
        Some(n) if n > 0 => s.chars().take(n).collect(),
        _ => s.to_string(),
    }
}

const FIRST_NAMES: &[&str] = &["Alex", "Maya", "Liam", "Chloe", "Noah", "Hana", "Owen", "Nora", "Eric", "Iris", "Evan", "Luna"];
const LAST_NAMES: &[&str] = &["Chen", "Wang", "Lin", "Park", "Sato", "Miller", "Garcia", "Kim", "Brown", "Davis"];
const CITIES: &[&str] = &["Shanghai", "Shenzhen", "Tokyo", "Singapore", "Seattle", "Berlin", "Toronto", "Sydney"];
const STATUSES: &[&str] = &["ACTIVE", "PENDING", "COMPLETED", "ARCHIVED"];
const DOMAINS: &[&str] = &["example.com", "demo.org", "docklet.dev", "sample.io"];

fn gen_uuid(rng: &mut Rng) -> String {
    let a = rng.next_u64();
    let b = rng.next_u64();
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (a >> 32) as u32,
        ((a >> 16) & 0xffff) as u16,
        (a & 0x0fff) as u16,
        0x8000 | ((b >> 48) & 0x3fff) as u16,
        b & 0xffff_ffff_ffff
    )
}

fn gen_value(col: &ColumnInput, row_idx: usize, rng: &mut Rng, dialect: &str, null_rate: usize) -> String {
    if col.nullable && !col.primary_key && null_rate > 0 && rng.range(100) < null_rate {
        return "NULL".into();
    }

    let (base, p1, p2) = parse_type_params(&col.data_type);
    let first_word = base.split_whitespace().next().unwrap_or("");
    let lower_name = col.name.to_lowercase();

    // 1. Binary types
    if matches!(base.as_str(), "BLOB" | "BYTEA" | "RAW" | "VARBINARY" | "BINARY" | "IMAGE") {
        let hex = format!("{:08X}", rng.next_u64() as u32);
        return match dialect {
            "oracle" => format!("HEXTORAW('{hex}')"),
            "postgres" => format!("'\\x{}'::bytea", hex.to_lowercase()),
            "mssql" => format!("0x{hex}"),
            _ => format!("X'{hex}'"),
        };
    }

    // 2. Boolean types
    if base == "BOOLEAN" || base == "BOOL" || base == "BIT" || lower_name.starts_with("is_") || lower_name.starts_with("has_") {
        let flag = rng.range(2) == 1;
        if base == "BOOLEAN" || base == "BOOL" {
            return match dialect {
                "postgres" | "mysql" => if flag { "TRUE" } else { "FALSE" }.into(),
                _ => if flag { "1" } else { "0" }.into(),
            };
        }
        if matches!(first_word, "TINYINT" | "SMALLINT" | "INT" | "INTEGER" | "BIGINT" | "NUMBER" | "BIT") {
            return if flag { "1" } else { "0" }.into();
        }
    }

    // 3. Date, Time & Timestamp types
    if base.contains("TIMESTAMP") || base.contains("DATETIME") {
        let month = 1 + rng.range(12);
        let day = 1 + rng.range(28);
        let hh = rng.range(24);
        let mm = rng.range(60);
        let ss = rng.range(60);
        let ts = format!("2026-{month:02}-{day:02} {hh:02}:{mm:02}:{ss:02}");
        return if dialect == "oracle" {
            format!("TIMESTAMP '{ts}'")
        } else {
            quote_string(&ts, dialect)
        };
    }
    if base == "DATE" {
        let month = 1 + rng.range(12);
        let day = 1 + rng.range(28);
        let d = format!("2026-{month:02}-{day:02}");
        return if dialect == "oracle" {
            format!("DATE '{d}'")
        } else {
            quote_string(&d, dialect)
        };
    }
    if base == "TIME" || base.starts_with("TIME ") {
        let hh = rng.range(24);
        let mm = rng.range(60);
        let ss = rng.range(60);
        let t = format!("{hh:02}:{mm:02}:{ss:02}");
        return quote_string(&t, dialect);
    }

    // 4. JSON / JSONB / UUID
    if base == "UNIQUEIDENTIFIER" || base == "UUID" {
        return quote_string(&gen_uuid(rng), dialect);
    }
    if base == "JSON" || base == "JSONB" || lower_name.contains("json") || lower_name.contains("payload") {
        let tag = rng.pick(STATUSES);
        let raw = format!(r#"{{"seq":{},"tag":"{tag}"}}"#, row_idx + 1);
        return quote_string(&clamp_chars(&raw, p1), dialect);
    }

    // 5. Numeric types (exact integer match excludes INTERVAL and POINT)
    let is_tinyint = first_word == "TINYINT";
    let is_smallint = matches!(first_word, "SMALLINT" | "INT2");
    let is_int = matches!(
        first_word,
        "INT"
            | "INTEGER"
            | "TINYINT"
            | "SMALLINT"
            | "MEDIUMINT"
            | "BIGINT"
            | "INT2"
            | "INT4"
            | "INT8"
            | "INT16"
            | "INT32"
            | "INT64"
            | "SERIAL"
            | "SMALLSERIAL"
            | "BIGSERIAL"
    );
    let is_numeric = is_int
        || first_word.starts_with("NUMBER")
        || first_word.starts_with("NUMERIC")
        || first_word.starts_with("DECIMAL")
        || first_word.starts_with("FLOAT")
        || first_word.starts_with("DOUBLE")
        || base.starts_with("BINARY_FLOAT")
        || base.starts_with("BINARY_DOUBLE")
        || first_word == "REAL"
        || first_word == "MONEY"
        || first_word == "SMALLMONEY";
    if is_numeric {
        let scale = p2.unwrap_or(0);
        let precision = p1.unwrap_or(10);
        let int_digits = if scale > 0 {
            precision.saturating_sub(scale).min(9)
        } else {
            precision.clamp(1, 9)
        };
        let mut max_int: u64 = if int_digits == 0 {
            0
        } else {
            10u64.pow(int_digits as u32).saturating_sub(1).max(1)
        };
        if is_tinyint {
            max_int = max_int.min(127);
        } else if is_smallint {
            max_int = max_int.min(30_000);
        }
        if scale == 0 && (col.primary_key || lower_name == "id" || lower_name.ends_with("_id")) {
            let v = if col.primary_key { (row_idx as u64 + 1).min(max_int) } else { (1 + rng.range(50.min(max_int as usize).max(1))) as u64 };
            return v.to_string();
        }
        if scale > 0
            || base.starts_with("FLOAT")
            || base.starts_with("DOUBLE")
            || base.starts_with("BINARY_FLOAT")
            || base.starts_with("BINARY_DOUBLE")
            || first_word == "REAL"
            || first_word == "MONEY"
            || first_word == "SMALLMONEY"
            || (!is_int && (lower_name.contains("price") || lower_name.contains("amount") || lower_name.contains("salary")))
        {
            let whole = if int_digits == 0 {
                0
            } else {
                let cap = max_int.min(99_999) as usize;
                1 + rng.range(cap.max(1))
            };
            let dec_scale = if scale > 0 { scale.min(4) } else { 2 };
            let frac_mod = 10usize.pow(dec_scale as u32);
            let frac = rng.range(frac_mod);
            return format!("{whole}.{frac:0width$}", width = dec_scale);
        }
        if is_tinyint {
            let v = rng.range((max_int as usize).min(127) + 1);
            return v.to_string();
        }
        let default_cap = if is_smallint { 30_000usize } else { 10_000usize };
        let cap = if lower_name.contains("age") {
            65usize.min(max_int as usize)
        } else if lower_name.contains("qty") || lower_name.contains("count") {
            500usize.min(max_int as usize)
        } else {
            default_cap.min(max_int as usize)
        };
        let v = 1 + rng.range(cap.max(1));
        return v.to_string();
    }

    // 6. String / VARCHAR / TEXT semantic inference
    let text = if lower_name.contains("uuid") || lower_name.contains("guid") {
        gen_uuid(rng)
    } else if lower_name.contains("email") || lower_name.contains("mail") {
        let f = rng.pick(FIRST_NAMES).to_lowercase();
        let d = rng.pick(DOMAINS);
        format!("{f}{}@{d}", row_idx + 1)
    } else if lower_name.contains("phone") || lower_name.contains("mobile") || lower_name.contains("tel") {
        format!("138{:08}", 10_000_000 + rng.range(89_999_999))
    } else if lower_name.contains("status") || lower_name.contains("state") {
        (*rng.pick(STATUSES)).to_string()
    } else if lower_name.contains("city") || lower_name.contains("location") {
        (*rng.pick(CITIES)).to_string()
    } else if lower_name.contains("url") || lower_name.contains("link") {
        format!("https://example.com/item/{}", row_idx + 1)
    } else if lower_name.contains("ip") {
        format!("10.0.{}.{}", rng.range(255), 1 + rng.range(253))
    } else if lower_name.contains("first_name") {
        (*rng.pick(FIRST_NAMES)).to_string()
    } else if lower_name.contains("last_name") {
        (*rng.pick(LAST_NAMES)).to_string()
    } else if lower_name.contains("name") || lower_name.contains("user") {
        format!("{} {}", rng.pick(FIRST_NAMES), rng.pick(LAST_NAMES))
    } else if lower_name.contains("code") || lower_name.contains("sku") || col.primary_key {
        format!("CODE-{:04}", row_idx + 1)
    } else {
        format!("sample_{}_{}", lower_name, row_idx + 1)
    };

    quote_string(&clamp_chars(&text, p1), dialect)
}

fn handle(req: Request) -> Response {
    let Some(table) = req.data.source_table else {
        return Response {
            ok: false,
            error: Some("未收到表结构元数据，请在左侧表上右键调用此扩展".into()),
            title: "测试数据生成器".into(),
            subtitle: None,
            views: vec![],
            exports: vec![],
        };
    };
    if table.columns.is_empty() {
        return Response {
            ok: false,
            error: Some(format!("表「{}」没有任何列信息", table.table)),
            title: "测试数据生成器".into(),
            subtitle: None,
            views: vec![],
            exports: vec![],
        };
    }

    let dialect = table
        .dialect
        .as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or(if req.dialect.is_empty() { "oracle" } else { &req.dialect })
        .to_lowercase();
    let row_count = req
        .options
        .get("rowCount")
        .and_then(|v| v.as_str().and_then(|s| s.parse::<usize>().ok()).or_else(|| v.as_u64().map(|n| n as usize)))
        .unwrap_or(20)
        .clamp(1, 500);
    let null_rate = req
        .options
        .get("nullRate")
        .and_then(|v| v.as_str().and_then(|s| s.parse::<usize>().ok()).or_else(|| v.as_u64().map(|n| n as usize)))
        .unwrap_or(10)
        .min(80);
    let seed = req.options.get("seed").and_then(Value::as_str).unwrap_or("42");

    let mut rng = Rng::from_seed_str(seed);
    let qualified = if table.schema.is_empty() {
        quote_ident(&table.table, &dialect)
    } else {
        format!("{}.{}", quote_ident(&table.schema, &dialect), quote_ident(&table.table, &dialect))
    };
    let col_list: String = table.columns.iter().map(|c| quote_ident(&c.name, &dialect)).collect::<Vec<_>>().join(", ");

    let mut lines = Vec::with_capacity(row_count + 2);
    lines.push(format!(
        "-- 测试数据脚本：{qualified}（共 {row_count} 行 · 方言 {dialect} · 种子 {seed}）"
    ));
    for i in 0..row_count {
        let vals: Vec<String> = table
            .columns
            .iter()
            .map(|c| gen_value(c, i, &mut rng, &dialect, null_rate))
            .collect();
        lines.push(format!("INSERT INTO {qualified} ({col_list}) VALUES ({});", vals.join(", ")));
    }
    let sql = lines.join("\n");
    let safe_tbl: String = table
        .table
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();

    Response {
        ok: true,
        error: None,
        title: format!("测试数据：{}", table.table),
        subtitle: Some(format!("已生成 {row_count} 条 {dialect} INSERT 语句")),
        views: vec![ExtView::Sql {
            label: format!("INSERT 脚本 ({row_count} 行)"),
            sql: sql.clone(),
            hint: Some("生成的测试 SQL 尚未写入数据库，点击右侧「在新建查询中打开」审阅后再运行".into()),
        }],
        exports: vec![ExtExport {
            label: "导出测试数据脚本 (.sql)…".into(),
            file_name: format!("{safe_tbl}-mock-{row_count}.sql"),
            ext: "sql".into(),
            content: sql,
        }],
    }
}

fn main() {
    let mut input = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut input) {
        let _ = writeln!(io::stderr(), "read stdin: {e}");
        std::process::exit(1);
    }
    let req: Request = match serde_json::from_str(&input) {
        Ok(r) => r,
        Err(e) => {
            let err = Response {
                ok: false,
                error: Some(format!("请求 JSON 无效：{e}")),
                title: "测试数据生成器".into(),
                subtitle: None,
                views: vec![],
                exports: vec![],
            };
            println!("{}", serde_json::to_string(&err).unwrap());
            return;
        }
    };
    let resp = handle(req);
    let out = serde_json::to_string(&resp).expect("serialize response");
    let _ = io::stdout().write_all(out.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn generates_deterministic_dialect_accurate_inserts_respecting_lengths() {
        for dialect in ["oracle", "postgres", "mysql", "mssql", "sqlite"] {
            let req_json = json!({
                "dialect": dialect,
                "options": { "rowCount": "10", "nullRate": "0", "seed": "7" },
                "data": {
                    "sourceTable": {
                        "schema": "app",
                        "table": "users",
                        "dialect": dialect,
                        "columns": [
                            { "name": "id", "dataType": "INTEGER", "nullable": false, "primaryKey": true },
                            { "name": "email", "dataType": "VARCHAR(12)", "nullable": false, "primaryKey": false },
                            { "name": "salary", "dataType": "DECIMAL(8,2)", "nullable": false, "primaryKey": false },
                            { "name": "created_at", "dataType": "TIMESTAMP", "nullable": false, "primaryKey": false },
                            { "name": "is_active", "dataType": "BOOLEAN", "nullable": false, "primaryKey": false }
                        ]
                    }
                }
            });
            let r1 = handle(serde_json::from_value(req_json.clone()).unwrap());
            let r2 = handle(serde_json::from_value(req_json).unwrap());
            assert!(r1.ok);
            let ExtView::Sql { sql: s1, .. } = &r1.views[0];
            let ExtView::Sql { sql: s2, .. } = &r2.views[0];
            assert_eq!(s1, s2, "same seed must be deterministic");
            assert_eq!(s1.lines().filter(|l| l.starts_with("INSERT INTO")).count(), 10);
            if dialect == "oracle" {
                assert!(s1.contains("TIMESTAMP '2026-"));
            }
            if dialect == "mysql" {
                assert!(s1.contains("`app`.`users`"));
            }
            if dialect == "mssql" {
                assert!(s1.contains("[app].[users]"));
            }
        }
    }

    #[test]
    fn generates_mssql_specific_types_cleanly() {
        let req_json = json!({
            "dialect": "mssql",
            "options": { "rowCount": "3", "nullRate": "0", "seed": "42" },
            "data": {
                "sourceTable": {
                    "schema": "dbo",
                    "table": "Orders",
                    "dialect": "mssql",
                    "columns": [
                        { "name": "OrderGuid", "dataType": "UNIQUEIDENTIFIER", "nullable": false, "primaryKey": true },
                        { "name": "Payload", "dataType": "VARBINARY(MAX)", "nullable": false, "primaryKey": false },
                        { "name": "Total", "dataType": "MONEY", "nullable": false, "primaryKey": false },
                        { "name": "IsPaid", "dataType": "BIT", "nullable": false, "primaryKey": false },
                        { "name": "CreatedAt", "dataType": "DATETIME2(3)", "nullable": false, "primaryKey": false }
                    ]
                }
            }
        });
        let resp = handle(serde_json::from_value(req_json).unwrap());
        assert!(resp.ok);
        let ExtView::Sql { sql, .. } = &resp.views[0];
        assert!(sql.contains("INSERT INTO [dbo].[Orders] ([OrderGuid], [Payload], [Total], [IsPaid], [CreatedAt])"));
        assert!(sql.contains("0x"));
        assert!(sql.contains("'2026-"));
        assert_eq!(quote_string("你好", "mssql"), "N'你好'");
        assert_eq!(quote_string("hello", "mssql"), "'hello'");
    }

    #[test]
    fn handles_time_tinyint_smallint_decimal_4_4_interval_and_oracle_underscore_ident() {
        let mut rng = Rng::from_seed_str("99");

        // TIME emits 'HH:MM:SS'
        let time_col = ColumnInput { name: "open_at".into(), data_type: "TIME".into(), nullable: false, primary_key: false };
        let tv = gen_value(&time_col, 0, &mut rng, "postgres", 0);
        assert!(tv.starts_with('\'') && tv.ends_with('\'') && tv.len() == 10 && &tv[3..4] == ":" && &tv[6..7] == ":", "got {tv}");

        // TINYINT stays within 0..=127 and SMALLINT stays within 1..=30000 across many rows
        let tiny_col = ColumnInput { name: "flag_lvl".into(), data_type: "TINYINT".into(), nullable: false, primary_key: false };
        let small_col = ColumnInput { name: "rank_no".into(), data_type: "SMALLINT".into(), nullable: false, primary_key: false };
        for i in 0..50 {
            let tv: i64 = gen_value(&tiny_col, i, &mut rng, "mysql", 0).parse().unwrap();
            assert!((0..=127).contains(&tv), "TINYINT overflow: {tv}");
            let sv: i64 = gen_value(&small_col, i, &mut rng, "mysql", 0).parse().unwrap();
            assert!((1..=30_000).contains(&sv), "SMALLINT overflow: {sv}");
        }

        // DECIMAL(4,4) must emit 0.xxxx (< 1.0) without overflowing precision
        let dec_col = ColumnInput { name: "ratio".into(), data_type: "DECIMAL(4,4)".into(), nullable: false, primary_key: false };
        for i in 0..20 {
            let dv = gen_value(&dec_col, i, &mut rng, "postgres", 0);
            assert!(dv.starts_with("0.") && dv.len() == 6, "DECIMAL(4,4) must be 0.xxxx, got {dv}");
        }

        // INTERVAL and POINT must NOT be matched as numeric integers
        let iv_col = ColumnInput { name: "duration".into(), data_type: "INTERVAL".into(), nullable: false, primary_key: false };
        let pt_col = ColumnInput { name: "coord".into(), data_type: "POINT".into(), nullable: false, primary_key: false };
        assert!(gen_value(&iv_col, 0, &mut rng, "postgres", 0).starts_with('\''));
        assert!(gen_value(&pt_col, 0, &mut rng, "postgres", 0).starts_with('\''));

        // Oracle identifier starting with underscore must be double-quoted
        assert_eq!(quote_ident("_ID", "oracle"), "\"_ID\"");
        assert_eq!(quote_ident("ID", "oracle"), "ID");
    }
}
