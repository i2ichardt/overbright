//! The small part of JSON Schema the tools' input schemas use, and a checker for it: `type`, `enum`, `const`,
//! `minimum`/`maximum`, `minLength`/`maxLength`, `minItems`/`maxItems`, `items`, `properties`, `required`,
//! `additionalProperties: false` and `oneOf`. A call's arguments are checked against its tool's schema before
//! anything runs, so a wrong argument is refused with the field's name and never reaches the command.

use serde_json::Value;

const KEYWORDS: &[&str] = &[
    "type",
    "description",
    "enum",
    "const",
    "minimum",
    "maximum",
    "minLength",
    "maxLength",
    "minItems",
    "maxItems",
    "items",
    "properties",
    "required",
    "additionalProperties",
    "oneOf",
    "default",
    "$schema",
    "title",
];
const TYPES: &[&str] = &["string", "integer", "number", "boolean", "array", "object"];

/// Whether `schema` is a schema of the supported kind: every keyword known, every type a JSON type, the
/// sub-schemas well formed too.
pub fn well_formed(schema: &Value, at: &str) -> Result<(), String> {
    let Some(o) = schema.as_object() else { return Err(format!("{at}: a schema is an object")) };
    for (k, v) in o {
        if !KEYWORDS.contains(&k.as_str()) {
            return Err(format!("{at}: unknown keyword `{k}`"));
        }
        match k.as_str() {
            "type" if !v.as_str().is_some_and(|t| TYPES.contains(&t)) => return Err(format!("{at}: bad type {v}")),
            "enum" if !v.as_array().is_some_and(|a| !a.is_empty()) => return Err(format!("{at}: enum is a list")),
            "required" if !v.as_array().is_some_and(|a| a.iter().all(Value::is_string)) => {
                return Err(format!("{at}: required is a list of names"));
            }
            "minimum" | "maximum" if !v.is_number() => return Err(format!("{at}: {k} is a number")),
            "minLength" | "maxLength" | "minItems" | "maxItems" if v.as_u64().is_none() => {
                return Err(format!("{at}: {k} is a whole number"));
            }
            "items" => well_formed(v, &format!("{at}/items"))?,
            "oneOf" => {
                let Some(list) = v.as_array().filter(|a| !a.is_empty()) else {
                    return Err(format!("{at}: oneOf is a list"));
                };
                for (i, s) in list.iter().enumerate() {
                    well_formed(s, &format!("{at}/oneOf/{i}"))?;
                }
            }
            "properties" => {
                let Some(p) = v.as_object() else { return Err(format!("{at}: properties is an object")) };
                for (n, s) in p {
                    well_formed(s, &format!("{at}/{n}"))?;
                }
            }
            _ => {}
        }
    }
    if let Some(req) = o.get("required").and_then(Value::as_array) {
        let props = o.get("properties").and_then(Value::as_object);
        for r in req.iter().filter_map(Value::as_str) {
            if !props.is_some_and(|p| p.contains_key(r)) {
                return Err(format!("{at}: `{r}` is required but has no property"));
            }
        }
    }
    Ok(())
}

fn type_ok(v: &Value, t: &str) -> bool {
    match t {
        "string" => v.is_string(),
        "boolean" => v.is_boolean(),
        "number" => v.is_number(),
        "integer" => v.is_i64() || v.is_u64() || v.as_f64().is_some_and(|f| f.fract() == 0.0 && f.abs() < 9e15),
        "array" => v.is_array(),
        "object" => v.is_object(),
        _ => false,
    }
}

/// `Ok` when `value` satisfies `schema`, else the first offence with the path of the value (`position/2`).
pub fn validate(value: &Value, schema: &Value, at: &str) -> Result<(), String> {
    let name = if at.is_empty() { "the arguments" } else { at };
    let Some(o) = schema.as_object() else { return Ok(()) };
    if let Some(t) = o.get("type").and_then(Value::as_str)
        && !type_ok(value, t)
    {
        return Err(format!("{name}: expected {}, got {}", article(t), shown(value)));
    }
    if let Some(c) = o.get("const")
        && c != value
    {
        return Err(format!("{name}: must be {c}"));
    }
    if let Some(e) = o.get("enum").and_then(Value::as_array)
        && !e.contains(value)
    {
        let words: Vec<String> = e.iter().map(|w| w.as_str().map_or(w.to_string(), str::to_string)).collect();
        return Err(format!("{name}: expected one of {}, got {}", words.join(", "), shown(value)));
    }
    if let (Some(n), Some(min)) = (value.as_f64(), o.get("minimum").and_then(Value::as_f64))
        && n < min
    {
        return Err(format!("{name}: {n} is below the least, {min}"));
    }
    if let (Some(n), Some(max)) = (value.as_f64(), o.get("maximum").and_then(Value::as_f64))
        && n > max
    {
        return Err(format!("{name}: {n} is above the most, {max}"));
    }
    if let Some(s) = value.as_str() {
        let len = s.chars().count() as u64;
        if o.get("minLength").and_then(Value::as_u64).is_some_and(|m| len < m) {
            return Err(format!("{name}: too short"));
        }
        if o.get("maxLength").and_then(Value::as_u64).is_some_and(|m| len > m) {
            return Err(format!("{name}: too long"));
        }
    }
    if let Some(a) = value.as_array() {
        let n = a.len() as u64;
        if let Some(m) = o.get("minItems").and_then(Value::as_u64)
            && n < m
        {
            return Err(format!("{name}: needs at least {m} items, has {n}"));
        }
        if let Some(m) = o.get("maxItems").and_then(Value::as_u64)
            && n > m
        {
            return Err(format!("{name}: takes at most {m} items, has {n}"));
        }
        if let Some(item) = o.get("items") {
            for (i, v) in a.iter().enumerate() {
                validate(v, item, &format!("{at}/{i}").trim_start_matches('/').to_string())?;
            }
        }
    }
    if let Some(m) = value.as_object() {
        let props = o.get("properties").and_then(Value::as_object);
        for r in o.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            if !m.contains_key(r) {
                return Err(format!("{name}: `{r}` is needed"));
            }
        }
        for (k, v) in m {
            match props.and_then(|p| p.get(k)) {
                Some(s) => validate(v, s, &format!("{at}/{k}").trim_start_matches('/').to_string())?,
                None if o.get("additionalProperties") == Some(&Value::Bool(false)) => {
                    return Err(format!("{name}: unknown argument `{k}`"));
                }
                None => {}
            }
        }
    }
    if let Some(list) = o.get("oneOf").and_then(Value::as_array) {
        let ok = list.iter().filter(|s| validate(value, s, at).is_ok()).count();
        if ok != 1 {
            return Err(format!("{name}: {} does not fit exactly one of the allowed forms", shown(value)));
        }
    }
    Ok(())
}

fn article(t: &str) -> String {
    match t {
        "integer" | "array" | "object" => format!("an {t}"),
        _ => format!("a {t}"),
    }
}

fn shown(v: &Value) -> String {
    let t = v.to_string();
    if t.chars().count() > 60 { format!("{}...", t.chars().take(57).collect::<String>()) } else { t }
}
