use base64::Engine;
use chrono::{DateTime, Local, TimeZone, Utc};
use md5::Md5;
use qrcode::{render::unicode, QrCode};
use rand::{distributions::Alphanumeric, Rng};
use regex::Regex;
use serde_json::{json, Value};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use std::collections::{BTreeMap, BTreeSet};
use ulid::Ulid;
use url::Url;
use uuid::Uuid;

pub fn format_json(input: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input).map_err(|err| json_error_message(input, err))?;
    serde_json::to_string_pretty(&value).map_err(|err| err.to_string())
}

pub fn minify_json(input: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input).map_err(|err| json_error_message(input, err))?;
    serde_json::to_string(&value).map_err(|err| err.to_string())
}

fn json_error_message(input: &str, err: serde_json::Error) -> String {
    let line = err.line();
    let column = err.column();
    let location = if line > 0 && column > 0 {
        format!("line {line}, column {column}")
    } else {
        "unknown location".to_string()
    };
    let mut message = format!("Invalid JSON at {location}");

    if line > 0 {
        if let Some(source_line) = input.lines().nth(line.saturating_sub(1)) {
            let caret_offset = column.saturating_sub(1).min(source_line.chars().count());
            let caret_padding = source_line
                .chars()
                .take(caret_offset)
                .map(|ch| if ch == '\t' { '\t' } else { ' ' })
                .collect::<String>();
            message.push_str("\n\n");
            message.push_str(source_line);
            message.push('\n');
            message.push_str(&caret_padding);
            message.push('^');
        }
    }

    message.push_str("\n\n");
    message.push_str(&err.to_string());
    message
}

pub fn yaml_to_json(input: &str) -> Result<String, String> {
    let value: serde_yaml::Value = serde_yaml::from_str(input).map_err(|err| err.to_string())?;
    serde_json::to_string_pretty(&value).map_err(|err| err.to_string())
}

pub fn json_to_yaml(input: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input).map_err(|err| err.to_string())?;
    serde_yaml::to_string(&value).map_err(|err| err.to_string())
}

pub fn base64_encode(input: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(input.as_bytes())
}

pub fn base64_decode(input: &str) -> Result<String, String> {
    let clean = input.trim();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(clean)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(clean))
        .map_err(|err| err.to_string())?;
    String::from_utf8(bytes).map_err(|err| err.to_string())
}

pub fn url_encode(input: &str) -> String {
    urlencoding::encode(input).to_string()
}

pub fn url_decode(input: &str) -> Result<String, String> {
    urlencoding::decode(input)
        .map(|cow| cow.to_string())
        .map_err(|err| err.to_string())
}

pub fn url_parse(input: &str) -> Result<String, String> {
    let url = Url::parse(input.trim()).map_err(|err| err.to_string())?;
    let query: BTreeMap<String, String> = url
        .query_pairs()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let value = json!({
        "scheme": url.scheme(),
        "host": url.host_str(),
        "port": url.port(),
        "path": url.path(),
        "query": query,
        "fragment": url.fragment(),
    });
    serde_json::to_string_pretty(&value).map_err(|err| err.to_string())
}

pub fn query_to_json(input: &str) -> Result<String, String> {
    let query = input.trim().trim_start_matches('?');
    let mut map = serde_json::Map::new();
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (raw_key, raw_value) = pair.split_once('=').unwrap_or((pair, ""));
        let key = urlencoding::decode(raw_key)
            .map_err(|err| err.to_string())?
            .to_string();
        let value = urlencoding::decode(raw_value)
            .map_err(|err| err.to_string())?
            .to_string();
        map.insert(key, Value::String(value));
    }
    serde_json::to_string_pretty(&Value::Object(map)).map_err(|err| err.to_string())
}

pub fn html_entity_encode(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn html_entity_decode(input: &str) -> String {
    input
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

pub fn generate_hashes(input: &str) -> String {
    let md5 = Md5::digest(input.as_bytes());
    let sha1 = Sha1::digest(input.as_bytes());
    let sha256 = Sha256::digest(input.as_bytes());
    let sha512 = Sha512::digest(input.as_bytes());

    format!(
        "MD5\n{:x}\n\nSHA1\n{:x}\n\nSHA256\n{:x}\n\nSHA512\n{:x}",
        md5, sha1, sha256, sha512
    )
}

pub fn generate_ids() -> String {
    format!(
        "UUID v4\n{}\n\nULID\n{}\n\nNano ID style\n{}",
        Uuid::new_v4(),
        Ulid::new(),
        random_alnum(21)
    )
}

pub fn random_string(input: &str) -> String {
    let len = input.trim().parse::<usize>().unwrap_or(32).clamp(4, 4096);
    random_alnum(len)
}

fn random_alnum(len: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect()
}

pub fn lorem_ipsum(input: &str) -> String {
    let count = input.trim().parse::<usize>().unwrap_or(2).clamp(1, 12);
    let para = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Integer commodo, nisl at pulvinar facilisis, justo erat luctus neque, vitae suscipit mi sem non urna. Donec vel sapien sed massa luctus cursus.";
    (0..count).map(|_| para).collect::<Vec<_>>().join("\n\n")
}

pub fn unix_time(input: &str) -> Result<String, String> {
    let trimmed = input.trim().replace(',', "");
    let timestamp: i64 = trimmed
        .parse()
        .map_err(|_| "Enter a Unix timestamp, e.g. 1714500000".to_string())?;

    let seconds = if timestamp > 9_999_999_999 {
        timestamp / 1000
    } else {
        timestamp
    };

    let utc: DateTime<Utc> = Utc
        .timestamp_opt(seconds, 0)
        .single()
        .ok_or_else(|| "Timestamp is out of range.".to_string())?;
    let local: DateTime<Local> = DateTime::from(utc);

    Ok(format!(
        "Input: {timestamp}\nDetected seconds: {seconds}\n\nUTC\n{}\n\nLocal\n{}\n\nISO 8601\n{}",
        utc.format("%Y-%m-%d %H:%M:%S %Z"),
        local.format("%Y-%m-%d %H:%M:%S %Z"),
        utc.to_rfc3339()
    ))
}

pub fn regex_test(input: &str) -> Result<String, String> {
    let mut lines = input.lines();
    let pattern = lines
        .next()
        .ok_or_else(|| "First line must be a regular expression.".to_string())?;
    let body = lines.collect::<Vec<_>>().join("\n");
    let re = Regex::new(pattern).map_err(|err| err.to_string())?;

    let matches: Vec<String> = re
        .find_iter(&body)
        .enumerate()
        .map(|(index, matched)| {
            format!(
                "{}. {:?} @ {}..{}",
                index + 1,
                matched.as_str(),
                matched.start(),
                matched.end()
            )
        })
        .collect();

    if matches.is_empty() {
        Ok("No matches.".to_string())
    } else {
        Ok(format!(
            "{} match(es):\n\n{}",
            matches.len(),
            matches.join("\n")
        ))
    }
}

pub fn jwt_debug(input: &str) -> Result<String, String> {
    let parts: Vec<&str> = input.trim().split('.').collect();
    if parts.len() != 3 {
        return Err("JWT must contain exactly three dot-separated segments.".to_string());
    }

    let header = decode_base64_url_json(parts[0])?;
    let payload = decode_base64_url_json(parts[1])?;
    let signature_present = if parts[2].is_empty() { "no" } else { "yes" };

    Ok(format!(
        "Header\n{}\n\nPayload\n{}\n\nSignature present: {}\nSignature verification: decode-only in this build",
        header, payload, signature_present
    ))
}

fn decode_base64_url_json(segment: &str) -> Result<String, String> {
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(segment)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(segment))
        .map_err(|err| format!("Invalid base64url segment: {err}"))?;
    let text = String::from_utf8(bytes).map_err(|err| err.to_string())?;
    match serde_json::from_str::<Value>(&text) {
        Ok(value) => serde_json::to_string_pretty(&value).map_err(|err| err.to_string()),
        Err(_) => Ok(text),
    }
}

pub fn text_diff(input: &str) -> Result<String, String> {
    let (left, right) = input
        .split_once("\n---\n")
        .or_else(|| input.split_once("\r\n---\r\n"))
        .ok_or_else(|| {
            "Separate the two text blocks with a line containing only ---".to_string()
        })?;

    let left_lines: Vec<&str> = left.lines().collect();
    let right_lines: Vec<&str> = right.lines().collect();
    let max_len = left_lines.len().max(right_lines.len());
    let mut out = Vec::new();

    for index in 0..max_len {
        match (left_lines.get(index), right_lines.get(index)) {
            (Some(a), Some(b)) if a == b => out.push(format!("  {a}")),
            (Some(a), Some(b)) => {
                out.push(format!("- {a}"));
                out.push(format!("+ {b}"));
            }
            (Some(a), None) => out.push(format!("- {a}")),
            (None, Some(b)) => out.push(format!("+ {b}")),
            (None, None) => {}
        }
    }

    Ok(out.join("\n"))
}

pub fn string_case_convert(input: &str) -> String {
    let words = words(input);
    if words.is_empty() {
        return String::new();
    }

    let lower_words: Vec<String> = words.iter().map(|word| word.to_lowercase()).collect();
    let pascal = lower_words
        .iter()
        .map(|word| capitalize(word))
        .collect::<Vec<_>>()
        .join("");
    let mut camel = pascal.clone();
    if let Some(first) = camel.get_mut(0..1) {
        first.make_ascii_lowercase();
    }

    format!(
        "camelCase: {}\nPascalCase: {}\nsnake_case: {}\nkebab-case: {}\nCONSTANT_CASE: {}\nTitle Case: {}\nTrain-Case: {}",
        camel,
        pascal,
        lower_words.join("_"),
        lower_words.join("-"),
        lower_words.join("_").to_uppercase(),
        lower_words.iter().map(|word| capitalize(word)).collect::<Vec<_>>().join(" "),
        lower_words.iter().map(|word| capitalize(word)).collect::<Vec<_>>().join("-")
    )
}

fn words(input: &str) -> Vec<String> {
    input
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn capitalize(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn line_sort_dedupe(input: &str) -> String {
    let lines: BTreeSet<String> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect();
    lines.into_iter().collect::<Vec<_>>().join("\n")
}

pub fn cron_parse_lite(input: &str) -> Result<String, String> {
    let fields: Vec<&str> = input.split_whitespace().collect();
    if fields.len() != 5 {
        return Err(format!(
            "Expected 5 cron fields: minute hour day-of-month month day-of-week. Got {}.",
            fields.len()
        ));
    }

    Ok(format!(
        "Valid 5-field cron expression\n\nMinute: {}\nHour: {}\nDay of month: {}\nMonth: {}\nDay of week: {}\n\nPreset hints: */5 = every 5 units, * = every unit.",
        fields[0], fields[1], fields[2], fields[3], fields[4]
    ))
}

pub fn number_base_convert(input: &str) -> Result<String, String> {
    let trimmed = input.trim().replace('_', "");
    let (radix, digits) = if let Some(rest) = trimmed.strip_prefix("0x") {
        (16, rest)
    } else if let Some(rest) = trimmed.strip_prefix("0b") {
        (2, rest)
    } else if let Some(rest) = trimmed.strip_prefix("0o") {
        (8, rest)
    } else {
        (10, trimmed.as_str())
    };
    let value = i128::from_str_radix(digits, radix).map_err(|err| err.to_string())?;
    Ok(format!(
        "Decimal\n{}\n\nHex\n0x{:X}\n\nBinary\n0b{:b}\n\nOctal\n0o{:o}",
        value, value, value, value
    ))
}

pub fn json_to_csv(input: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(input).map_err(|err| err.to_string())?;
    let rows = value
        .as_array()
        .ok_or_else(|| "Expected JSON array of objects.".to_string())?;
    let mut headers = BTreeSet::new();
    for row in rows {
        if let Some(obj) = row.as_object() {
            headers.extend(obj.keys().cloned());
        }
    }
    let headers: Vec<String> = headers.into_iter().collect();
    let mut out = vec![headers.join(",")];
    for row in rows {
        let obj = row
            .as_object()
            .ok_or_else(|| "Expected every row to be an object.".to_string())?;
        let line = headers
            .iter()
            .map(|h| csv_escape(obj.get(h).map(value_to_cell).unwrap_or_default()))
            .collect::<Vec<_>>()
            .join(",");
        out.push(line);
    }
    Ok(out.join("\n"))
}

fn value_to_cell(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        _ => value.to_string(),
    }
}

fn csv_escape(cell: String) -> String {
    if cell.contains(',') || cell.contains('"') || cell.contains('\n') {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell
    }
}

pub fn csv_to_json(input: &str) -> Result<String, String> {
    let mut lines = input.lines();
    let headers: Vec<String> = lines
        .next()
        .ok_or_else(|| "CSV must include a header row.".to_string())?
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();
    let rows: Vec<Value> = lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut obj = serde_json::Map::new();
            for (header, value) in headers.iter().zip(line.split(',')) {
                obj.insert(header.clone(), Value::String(value.trim().to_string()));
            }
            Value::Object(obj)
        })
        .collect();
    serde_json::to_string_pretty(&Value::Array(rows)).map_err(|err| err.to_string())
}

pub fn html_to_jsx(input: &str) -> String {
    input
        .replace(" class=", " className=")
        .replace(" for=", " htmlFor=")
        .replace(" tabindex=", " tabIndex=")
        .replace(" readonly", " readOnly")
}

pub fn ascii_to_hex(input: &str) -> String {
    input
        .as_bytes()
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn hex_to_ascii(input: &str) -> Result<String, String> {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    if cleaned.len() % 2 != 0 {
        return Err("Hex input must contain an even number of digits.".to_string());
    }
    let bytes = (0..cleaned.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&cleaned[i..i + 2], 16).map_err(|err| err.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|err| err.to_string())
}

pub fn backslash_escape(input: &str) -> String {
    input.escape_default().to_string()
}

pub fn backslash_unescape(input: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some(other) => return Err(format!("Unsupported escape: \\{other}")),
            None => return Err("Trailing backslash.".to_string()),
        }
    }
    Ok(out)
}

pub fn string_inspector(input: &str) -> String {
    let bytes = input.as_bytes().len();
    let chars = input.chars().count();
    let words = input.split_whitespace().count();
    let lines = input.lines().count();
    format!(
        "Characters: {chars}\nBytes: {bytes}\nWords: {words}\nLines: {lines}\nEmpty: {}",
        input.is_empty()
    )
}

pub fn markdown_preview(input: &str) -> String {
    input
        .lines()
        .map(|line| {
            if let Some(title) = line.strip_prefix("# ") {
                format!("TITLE: {title}")
            } else if let Some(title) = line.strip_prefix("## ") {
                format!("SECTION: {title}")
            } else if let Some(item) = line.strip_prefix("- ") {
                format!("• {item}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn color_converter(input: &str) -> Result<String, String> {
    let s = input.trim().trim_start_matches('#');
    let (r, g, b) = if s.len() == 6 {
        (
            u8::from_str_radix(&s[0..2], 16).map_err(|err| err.to_string())?,
            u8::from_str_radix(&s[2..4], 16).map_err(|err| err.to_string())?,
            u8::from_str_radix(&s[4..6], 16).map_err(|err| err.to_string())?,
        )
    } else {
        let nums: Vec<u8> = input
            .split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .map(|p| p.parse::<u8>().map_err(|err| err.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        if nums.len() < 3 {
            return Err("Enter #RRGGBB or rgb(r,g,b).".to_string());
        }
        (nums[0], nums[1], nums[2])
    };
    Ok(format!("HEX\n#{r:02X}{g:02X}{b:02X}\n\nRGB\nrgb({r}, {g}, {b})\n\nCSS variables\n--color: #{r:02X}{g:02X}{b:02X};"))
}

pub fn certificate_decoder(input: &str) -> Result<String, String> {
    let body: String = input
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect::<Vec<_>>()
        .join("");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(body.trim())
        .map_err(|err| err.to_string())?;
    Ok(format!(
        "X.509 certificate container decoded\n\nDER bytes: {}\nPEM headers: {}\n\nFull ASN.1 field parsing is not implemented yet.",
        bytes.len(),
        input.lines().filter(|line| line.starts_with("-----")).count()
    ))
}

pub fn qr_code_text(input: &str) -> String {
    let payload = input.trim();
    if payload.is_empty() {
        return "Enter text or a URL to generate a QR code.".to_string();
    }

    match QrCode::new(payload.as_bytes()) {
        Ok(code) => {
            let preview = code
                .render::<unicode::Dense1x2>()
                .quiet_zone(true)
                .module_dimensions(2, 1)
                .build();
            format!(
                "QR Code\n\nPayload bytes: {}\nVersion: {:?}\n\n{}",
                payload.len(),
                code.version(),
                preview
            )
        }
        Err(error) => format!("Could not generate QR code: {error}"),
    }
}

pub fn xml_beautify(input: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut indent = 0usize;
    for token in xml_tokens(input) {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        if token.starts_with("</") {
            indent = indent.saturating_sub(1);
        }
        out.push_str(&"  ".repeat(indent));
        out.push_str(token);
        out.push('\n');
        if token.starts_with('<')
            && !token.starts_with("</")
            && !token.starts_with("<?")
            && !token.starts_with("<!--")
            && !token.ends_with("/>")
            && !token.contains("</")
        {
            indent += 1;
        }
    }
    if out.trim().is_empty() || !input.contains('<') {
        Err("Enter XML-like markup to beautify.".to_string())
    } else {
        Ok(out.trim_end().to_string())
    }
}

pub fn xml_minify(input: &str) -> Result<String, String> {
    if !input.contains('<') {
        return Err("Enter XML-like markup to minify.".to_string());
    }
    Ok(xml_tokens(input)
        .into_iter()
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(""))
}

fn xml_tokens(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_tag = false;
    for ch in input.chars() {
        if ch == '<' {
            if !current.trim().is_empty() {
                tokens.push(current.clone());
            }
            current.clear();
            in_tag = true;
        }
        current.push(ch);
        if ch == '>' && in_tag {
            tokens.push(current.clone());
            current.clear();
            in_tag = false;
        }
    }
    if !current.trim().is_empty() {
        tokens.push(current);
    }
    tokens
}

pub fn sql_format_lite(input: &str) -> String {
    let mut sql = input.trim().to_string();
    for kw in [
        "select",
        "from",
        "where",
        "join",
        "left join",
        "right join",
        "inner join",
        "group by",
        "order by",
        "having",
        "limit",
        "values",
        "set",
    ] {
        let upper = kw.to_uppercase();
        sql = replace_keyword_ascii_case(&sql, kw, &format!("\n{upper}"));
    }
    sql = sql.replace(',', ",\n  ");
    sql.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn replace_keyword_ascii_case(input: &str, needle: &str, replacement: &str) -> String {
    let re = Regex::new(&format!(r"(?i)\b{}\b", regex::escape(needle))).expect("valid regex");
    re.replace_all(input, replacement).to_string()
}

pub fn css_minify(input: &str) -> String {
    collapse_code_whitespace(&strip_block_comments(input))
        .replace(" {", "{")
        .replace("{ ", "{")
        .replace("; }", "}")
        .replace(": ", ":")
        .replace(", ", ",")
}

pub fn js_minify_lite(input: &str) -> String {
    collapse_code_whitespace(&strip_line_comments(&strip_block_comments(input)))
        .replace(" = ", "=")
        .replace(" + ", "+")
        .replace("; ", ";")
        .replace(" {", "{")
        .replace(" }", "}")
}

pub fn html_minify(input: &str) -> String {
    let without_comments = Regex::new(r"(?s)<!--.*?-->")
        .expect("valid html comment regex")
        .replace_all(input, "");
    Regex::new(r">\s+<")
        .expect("valid tag gap regex")
        .replace_all(without_comments.trim(), "><")
        .to_string()
}

fn strip_block_comments(input: &str) -> String {
    Regex::new(r"(?s)/\*.*?\*/")
        .expect("valid block comment regex")
        .replace_all(input, "")
        .to_string()
}

fn strip_line_comments(input: &str) -> String {
    input
        .lines()
        .map(|line| line.split_once("//").map(|(left, _)| left).unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn collapse_code_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn json_string_escape(input: &str) -> String {
    serde_json::to_string(input).unwrap_or_else(|_| "\"\"".to_string())
}

pub fn json_string_unescape(input: &str) -> Result<String, String> {
    serde_json::from_str::<String>(input.trim()).map_err(|err| err.to_string())
}

pub fn basic_auth_encode(input: &str) -> String {
    format!("Basic {}", base64_encode(input.trim()))
}

pub fn basic_auth_decode(input: &str) -> Result<String, String> {
    let token = input.trim().strip_prefix("Basic ").unwrap_or(input.trim());
    base64_decode(token)
}

pub fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in input.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

pub fn uuid_ulid_inspect(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    if let Ok(uuid) = Uuid::parse_str(trimmed) {
        return Ok(format!(
            "UUID\n{}\n\nVersion: {:?}\nHyphenated: {}\nSimple: {}",
            uuid,
            uuid.get_version(),
            uuid.hyphenated(),
            uuid.simple()
        ));
    }
    if let Ok(ulid) = trimmed.parse::<Ulid>() {
        return Ok(format!(
            "ULID\n{}\n\nTimestamp ms: {}",
            ulid,
            ulid.timestamp_ms()
        ));
    }
    Err("Enter a UUID or ULID.".to_string())
}

pub fn base64_image_info(input: &str) -> Result<String, String> {
    let trimmed = input.trim();
    let (declared_mime, raw) = if let Some(data_uri) = trimmed.strip_prefix("data:") {
        let (meta, payload) = data_uri
            .split_once(',')
            .ok_or_else(|| "Data URI is missing a comma before the Base64 payload.".to_string())?;
        let mime = meta
            .split(';')
            .next()
            .filter(|part| !part.is_empty())
            .unwrap_or("unknown/unknown");
        (Some(mime), payload)
    } else {
        (None, trimmed)
    };

    let bytes = base64::engine::general_purpose::STANDARD
        .decode(raw)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(raw))
        .map_err(|err| err.to_string())?;
    let metadata = image_metadata(&bytes);
    let mime = declared_mime.unwrap_or(metadata.mime);
    let dimensions = metadata
        .dimensions
        .map(|(width, height)| format!("{width} × {height}px"))
        .unwrap_or_else(|| "unknown".to_string());

    Ok(format!(
        "Base64 image metadata\n\nType: {}\nMIME: {}\nDimensions: {}\nBytes: {}\n\nPreview: decoded metadata only; bitmap rendering is not implemented yet.",
        metadata.kind,
        mime,
        dimensions,
        bytes.len()
    ))
}

struct ImageMetadata {
    kind: &'static str,
    mime: &'static str,
    dimensions: Option<(u32, u32)>,
}

fn image_metadata(bytes: &[u8]) -> ImageMetadata {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return ImageMetadata {
            kind: "PNG",
            mime: "image/png",
            dimensions: png_dimensions(bytes),
        };
    }
    if bytes.starts_with(b"\xff\xd8\xff") {
        return ImageMetadata {
            kind: "JPEG",
            mime: "image/jpeg",
            dimensions: jpeg_dimensions(bytes),
        };
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return ImageMetadata {
            kind: "GIF",
            mime: "image/gif",
            dimensions: gif_dimensions(bytes),
        };
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return ImageMetadata {
            kind: "WEBP",
            mime: "image/webp",
            dimensions: webp_dimensions(bytes),
        };
    }
    ImageMetadata {
        kind: "Unknown binary",
        mime: "application/octet-stream",
        dimensions: None,
    }
}

fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    Some((
        u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?),
        u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?),
    ))
}

fn gif_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    Some((
        u16::from_le_bytes(bytes.get(6..8)?.try_into().ok()?) as u32,
        u16::from_le_bytes(bytes.get(8..10)?.try_into().ok()?) as u32,
    ))
}

fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut index = 2usize;
    while index + 9 < bytes.len() {
        if bytes[index] != 0xFF {
            index += 1;
            continue;
        }
        let marker = bytes[index + 1];
        index += 2;
        if matches!(marker, 0xD8 | 0xD9 | 0x01) || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        let length = u16::from_be_bytes(bytes.get(index..index + 2)?.try_into().ok()?) as usize;
        if length < 2 || index + length > bytes.len() {
            return None;
        }
        if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
            let height =
                u16::from_be_bytes(bytes.get(index + 3..index + 5)?.try_into().ok()?) as u32;
            let width =
                u16::from_be_bytes(bytes.get(index + 5..index + 7)?.try_into().ok()?) as u32;
            return Some((width, height));
        }
        index += length;
    }
    None
}

fn webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    match bytes.get(12..16)? {
        b"VP8 " => {
            let width = u16::from_le_bytes(bytes.get(26..28)?.try_into().ok()?) & 0x3FFF;
            let height = u16::from_le_bytes(bytes.get(28..30)?.try_into().ok()?) & 0x3FFF;
            Some((width as u32, height as u32))
        }
        b"VP8L" => {
            let b0 = *bytes.get(21)? as u32;
            let b1 = *bytes.get(22)? as u32;
            let b2 = *bytes.get(23)? as u32;
            let b3 = *bytes.get(24)? as u32;
            let width = 1 + (((b1 & 0x3F) << 8) | b0);
            let height = 1 + ((b3 << 6) | (b2 << 2) | (b1 >> 6));
            Some((width, height))
        }
        b"VP8X" => {
            let width =
                1 + u32::from_le_bytes([*bytes.get(24)?, *bytes.get(25)?, *bytes.get(26)?, 0]);
            let height =
                1 + u32::from_le_bytes([*bytes.get(27)?, *bytes.get(28)?, *bytes.get(29)?, 0]);
            Some((width, height))
        }
        _ => None,
    }
}

pub fn svg_to_css_data_uri(input: &str) -> Result<String, String> {
    let svg = input.trim();
    if !svg.starts_with("<svg") {
        return Err("Enter inline SVG beginning with <svg.".to_string());
    }
    let compact = html_minify(svg)
        .replace('"', "'")
        .replace('%', "%25")
        .replace('#', "%23")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace(' ', "%20");
    Ok(format!(
        "background-image: url(\"data:image/svg+xml,{compact}\");"
    ))
}

pub fn mime_lookup(input: &str) -> String {
    let ext = input.trim().trim_start_matches('.').to_lowercase();
    let mime = match ext.as_str() {
        "json" => "application/json",
        "yaml" | "yml" => "application/yaml",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "pdf" => "application/pdf",
        "txt" => "text/plain",
        "csv" => "text/csv",
        "wasm" => "application/wasm",
        _ => "unknown/unknown",
    };
    format!("Extension: .{ext}\nMIME type: {mime}")
}

pub fn detect_tools(input: &str) -> Vec<&'static str> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return vec!["Paste content to get smart suggestions"];
    }

    let mut suggestions = Vec::new();

    if serde_json::from_str::<Value>(trimmed).is_ok() {
        suggestions.push("JSON Format/Validate");
        suggestions.push("JSON Minify");
        suggestions.push("JSON to YAML");
        suggestions.push("JSON to CSV");
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        suggestions.push("URL Parser");
    }
    if trimmed.contains('=') && trimmed.contains('&') && !trimmed.contains('\n') {
        suggestions.push("Query String to JSON");
    }
    if trimmed.split('.').count() == 3 && trimmed.len() > 20 {
        suggestions.push("JWT Debugger");
    }
    if trimmed.parse::<i64>().is_ok() && (trimmed.len() == 10 || trimmed.len() == 13) {
        suggestions.push("Unix Time Converter");
    }
    if base64::engine::general_purpose::STANDARD
        .decode(trimmed)
        .is_ok()
        && trimmed.len() >= 8
    {
        suggestions.push("Base64 String Decode");
    }
    if trimmed.contains('%') {
        suggestions.push("URL Decode");
    }
    if trimmed.contains('\n') {
        suggestions.push("Line Sort/Dedupe");
        suggestions.push("Text Diff Checker");
    }
    if trimmed.contains('&') || trimmed.contains('<') || trimmed.contains('>') {
        suggestions.push("HTML Entity Encode/Decode");
    }
    if trimmed.starts_with('#') || trimmed.starts_with("rgb") {
        suggestions.push("Color Converter");
    }
    if trimmed.starts_with("-----BEGIN CERTIFICATE-----") {
        suggestions.push("Certificate Decoder");
    }
    if trimmed.starts_with('<') && trimmed.contains('>') {
        suggestions.push("XML Beautify");
        suggestions.push("HTML Minify");
    }
    if trimmed.to_lowercase().contains("select ") && trimmed.to_lowercase().contains(" from ") {
        suggestions.push("SQL Formatter");
    }
    if trimmed.starts_with("data:image/")
        || trimmed.starts_with("iVBOR")
        || trimmed.starts_with("/9j/")
    {
        suggestions.push("Base64 Image Info");
    }
    if Uuid::parse_str(trimmed).is_ok() || trimmed.parse::<Ulid>().is_ok() {
        suggestions.push("UUID/ULID Inspector");
    }
    if trimmed.contains(':') && !trimmed.contains('\n') && !trimmed.contains("//") {
        suggestions.push("Basic Auth Encode");
    }

    suggestions.sort();
    suggestions.dedup();

    if suggestions.is_empty() {
        suggestions.push("String Inspector");
        suggestions.push("Hash Generator");
    }

    suggestions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_formatter_pretty_prints_valid_json() {
        let out = format_json(r#"{"b":2,"a":1}"#).unwrap();
        assert_eq!(out, "{\n  \"b\": 2,\n  \"a\": 1\n}");
    }

    #[test]
    fn json_minify_removes_whitespace() {
        assert_eq!(minify_json("{\n  \"a\": 1\n}").unwrap(), r#"{"a":1}"#);
    }

    #[test]
    fn json_errors_include_line_column_and_caret_context() {
        let error = format_json("{\n  \"a\": true,\n}").unwrap_err();
        assert!(error.starts_with("Invalid JSON at line 3, column 1"));
        assert!(error.contains("}\n^"));
        assert!(error.contains("trailing comma"));
    }

    #[test]
    fn base64_roundtrip() {
        let encoded = base64_encode("hello mucaa");
        assert_eq!(encoded, "aGVsbG8gbXVjYWE=");
        assert_eq!(base64_decode(&encoded).unwrap(), "hello mucaa");
    }

    #[test]
    fn query_string_to_json_extracts_pairs() {
        let out = query_to_json("a=1&b=hello%20world").unwrap();
        assert!(out.contains("hello world"));
    }

    #[test]
    fn url_parser_extracts_host() {
        let out = url_parse("https://example.com/a?b=1#top").unwrap();
        assert!(out.contains("example.com"));
        assert!(out.contains("top"));
    }

    #[test]
    fn html_entity_roundtrip_handles_common_entities() {
        let encoded = html_entity_encode("<mucaa & toys>\"");
        assert_eq!(encoded, "&lt;mucaa &amp; toys&gt;&quot;");
        assert_eq!(html_entity_decode(&encoded), "<mucaa & toys>\"");
    }

    #[test]
    fn jwt_debug_decodes_header_and_payload_without_verifying_signature() {
        let token =
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiJtdWNhYSIsImFkbWluIjp0cnVlfQ.signature";
        let out = jwt_debug(token).unwrap();
        assert!(out.contains("Header"));
        assert!(out.contains("\"alg\": \"HS256\""));
        assert!(out.contains("Payload"));
        assert!(out.contains("\"sub\": \"mucaa\""));
        assert!(out.contains("Signature present: yes"));
    }

    #[test]
    fn text_diff_uses_separator_and_marks_changes() {
        let out = text_diff("a\nb\n---\na\nc").unwrap();
        assert!(out.contains("  a"));
        assert!(out.contains("- b"));
        assert!(out.contains("+ c"));
    }

    #[test]
    fn string_case_convert_outputs_common_cases() {
        let out = string_case_convert("hello mucaa toys");
        assert!(out.contains("camelCase: helloMucaaToys"));
        assert!(out.contains("PascalCase: HelloMucaaToys"));
        assert!(out.contains("snake_case: hello_mucaa_toys"));
        assert!(out.contains("kebab-case: hello-mucaa-toys"));
    }

    #[test]
    fn line_sort_dedupe_sorts_and_removes_duplicates() {
        assert_eq!(line_sort_dedupe("banana\napple\nbanana\n"), "apple\nbanana");
    }

    #[test]
    fn cron_parse_lite_validates_five_fields() {
        let out = cron_parse_lite("*/5 * * * *").unwrap();
        assert!(out.contains("Valid 5-field cron expression"));
        assert!(cron_parse_lite("* * *").is_err());
    }

    #[test]
    fn number_base_converter_outputs_all_bases() {
        let out = number_base_convert("0x10").unwrap();
        assert!(out.contains("Decimal\n16"));
        assert!(out.contains("Binary\n0b10000"));
    }

    #[test]
    fn json_csv_roundtrip_basics() {
        let csv = json_to_csv(r#"[{"a":1,"b":"x"}]"#).unwrap();
        assert!(csv.contains("a,b"));
        assert!(csv.contains("1,x"));
        let json = csv_to_json("a,b\n1,x").unwrap();
        assert!(json.contains("\"a\": \"1\""));
    }

    #[test]
    fn hex_ascii_roundtrip() {
        let hex = ascii_to_hex("Hi");
        assert_eq!(hex, "48 69");
        assert_eq!(hex_to_ascii(&hex).unwrap(), "Hi");
    }

    #[test]
    fn color_converter_handles_hex() {
        let out = color_converter("#FF0066").unwrap();
        assert!(out.contains("rgb(255, 0, 102)"));
    }

    #[test]
    fn detect_tools_suggests_likely_tools() {
        assert!(detect_tools(r#"{"name":"mucaa"}"#).contains(&"JSON Format/Validate"));
        assert!(detect_tools("1714500000").contains(&"Unix Time Converter"));
        assert!(detect_tools("aGVsbG8=").contains(&"Base64 String Decode"));
    }

    #[test]
    fn xml_tools_beautify_and_minify_markup() {
        let pretty = xml_beautify("<root><item>one</item></root>").unwrap();
        assert!(pretty.contains("<root>"));
        assert_eq!(
            xml_minify(&pretty).unwrap(),
            "<root><item>one</item></root>"
        );
    }

    #[test]
    fn lite_minifiers_and_sql_formatter_work() {
        assert_eq!(css_minify("body { color: red; }"), "body{color:red}");
        assert_eq!(
            html_minify("<div>\n  <span>x</span>\n</div>"),
            "<div><span>x</span></div>"
        );
        let sql = sql_format_lite("select a,b from users where id = 1");
        assert!(sql.contains("SELECT"));
        assert!(sql.contains("FROM users"));
    }

    #[test]
    fn json_string_escape_roundtrips() {
        let escaped = json_string_escape("hello\n\"mucaa\"");
        assert_eq!(json_string_unescape(&escaped).unwrap(), "hello\n\"mucaa\"");
    }

    #[test]
    fn basic_auth_roundtrip_and_slugify() {
        let encoded = basic_auth_encode("mucaa:toys");
        assert_eq!(encoded, "Basic bXVjYWE6dG95cw==");
        assert_eq!(basic_auth_decode(&encoded).unwrap(), "mucaa:toys");
        assert_eq!(
            slugify("Mucaa’s Toys: Dev Utils!"),
            "mucaa-s-toys-dev-utils"
        );
    }

    #[test]
    fn uuid_ulid_and_base64_image_info_are_honest() {
        let uuid = uuid_ulid_inspect("550e8400-e29b-41d4-a716-446655440000").unwrap();
        assert!(uuid.contains("UUID"));
        let png = base64_image_info(
            "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/p9sAAAAASUVORK5CYII=",
        )
        .unwrap();
        assert!(png.contains("Type: PNG"));
        assert!(png.contains("MIME: image/png"));
        assert!(png.contains("Dimensions: 1 × 1px"));
        assert!(png.contains("Preview: decoded metadata only"));
    }

    #[test]
    fn qr_code_generator_renders_scannable_unicode_preview() {
        let out = qr_code_text("https://devutils.com/");
        assert!(out.contains("QR Code"));
        assert!(out.contains("Payload bytes: 21"));
        assert!(out.contains("Version:"));
        assert!(out.contains('█'));
        assert!(!out.contains("Native image rendering is planned"));
    }

    #[test]
    fn svg_to_css_and_mime_lookup_work() {
        let css = svg_to_css_data_uri(r##"<svg><path fill="#fff"/></svg>"##).unwrap();
        assert!(css.contains("data:image/svg+xml"));
        assert!(css.contains("%23fff"));
        assert!(mime_lookup("json").contains("application/json"));
    }
}
