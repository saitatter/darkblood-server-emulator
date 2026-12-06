// SPDX-License-Identifier: AGPL-3.0-only
//! Parser for Dark Blood `schemas/*.jsch` files.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    Scalar(String),
    Wstr,
    Wstrz,
    Astr,
    Wrest,
    Rest,
    Ipv4,
    Raw(usize),
    Lit,
    Vector(Box<TypeKind>),
    Set(Box<TypeKind>),
    Array(Box<TypeKind>),
    Map(Box<TypeKind>, Box<TypeKind>),
    Pairs(Box<TypeKind>),
    Empty(String), // "vector" | "set" | "map" | "array"
    Struct(String),
    Extern(String),
}

#[derive(Debug, Clone)]
pub struct Field {
    pub ty: TypeKind,
    pub name: String, // "_" for anonymous
    pub default: Option<String>,
    pub comment: String,
    pub literal: Vec<u8>,
    pub cond: Option<(bool, String)>, // (is_positive, field_name)
}

impl Field {
    pub fn is_anon(&self) -> bool {
        self.name == "_"
    }
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<Field>,
    pub doc: Vec<String>,
    pub opcode: Option<u32>,
    pub client_name: String,
    pub header: HeaderMode,
    pub ok_index: Option<usize>,
    pub full_results: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderMode {
    None,
    Required,
    Optional,
}

#[derive(Debug, Clone)]
pub struct ExternDef {
    pub name: String,
    pub module: String,
}

#[derive(Debug, Clone)]
pub struct Schema {
    pub domain: String,
    pub doc: String,
    pub externs: HashMap<String, ExternDef>,
    pub imports: HashMap<String, String>,
    pub structs: Vec<StructDef>,
}

pub fn load_opcodes(path: &Path) -> Result<HashMap<u32, String>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut map = HashMap::new();
    for line in text.lines() {
        let mut parts = line.split('\t');
        let (Some(code), Some(name)) = (parts.next(), parts.next()) else {
            continue;
        };
        if let Ok(n) = code.trim().parse::<u32>() {
            map.insert(n, name.trim().to_owned());
        }
    }
    Ok(map)
}

pub fn parse_schema(path: &Path, opcodes: &HashMap<u32, String>) -> Result<Schema, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut schema = Schema {
        domain: String::new(),
        doc: String::new(),
        externs: HashMap::new(),
        imports: HashMap::new(),
        structs: Vec::new(),
    };

    let mut current: Option<StructDef> = None;
    let mut cond: Option<(bool, String)> = None;

    for (idx, raw) in text.lines().enumerate() {
        let where_str = format!(
            "{}:{}",
            path.file_name().unwrap_or_default().to_string_lossy(),
            idx + 1
        );
        let line = raw.trim();
        if line.is_empty() || (line.starts_with('#') && !line.starts_with("##")) {
            continue;
        }

        if let Some(ref mut owner) = current {
            if line == "end" {
                if cond.is_some() {
                    return Err(format!("{where_str}: unclosed if block"));
                }
                let finished = current.take().expect("current");
                schema.structs.push(finished);
                continue;
            }
            if line == "endif" {
                if cond.is_none() {
                    return Err(format!("{where_str}: endif without if"));
                }
                cond = None;
                continue;
            }
            if line == "ok_only" {
                owner.ok_index = Some(owner.fields.len());
                continue;
            }
            if let Some(rest) = line.strip_prefix("if ") {
                if cond.is_some() {
                    return Err(format!("{where_str}: nested if is not supported"));
                }
                let rest = rest.trim();
                let (pos, name) = if let Some(neg) = rest.strip_prefix("not ") {
                    (false, neg.trim().to_owned())
                } else {
                    (true, rest.to_owned())
                };
                cond = Some((pos, name));
                continue;
            }
            if let Some(doc_line) = line.strip_prefix("##") {
                owner.doc.push(doc_line.trim().to_owned());
                continue;
            }
            let field = parse_field(line, &schema, &cond, &where_str)?;
            owner.fields.push(field);
            continue;
        }

        if line.starts_with("##") {
            continue;
        }

        if let Some(rest) = line.strip_prefix("domain ") {
            let mut parts = rest.trim().splitn(2, char::is_whitespace);
            schema.domain = parts.next().unwrap_or("").trim().to_owned();
            schema.doc = parts.next().unwrap_or("").trim().to_owned();
            continue;
        }

        if let Some(rest) = line.strip_prefix("extern ") {
            // extern Name from module [readable] [encode=METHOD]
            let tokens: Vec<&str> = rest.split_whitespace().collect();
            if tokens.len() < 3 || tokens[1] != "from" {
                return Err(format!("{where_str}: invalid extern: {line}"));
            }
            let name = tokens[0].to_owned();
            let module = tokens[2].to_owned();
            schema
                .externs
                .insert(name.clone(), ExternDef { name, module });
            continue;
        }

        if let Some(rest) = line.strip_prefix("import ") {
            let tokens: Vec<&str> = rest.split_whitespace().collect();
            if tokens.len() < 3 || tokens[1] != "from" {
                return Err(format!("{where_str}: invalid import: {line}"));
            }
            schema
                .imports
                .insert(tokens[0].to_owned(), tokens[2].to_owned());
            continue;
        }

        if let Some(rest) = line.strip_prefix("struct ") {
            let name = rest.split_whitespace().next().unwrap_or("").to_owned();
            current = Some(StructDef {
                name,
                fields: Vec::new(),
                doc: Vec::new(),
                opcode: None,
                client_name: String::new(),
                header: HeaderMode::None,
                ok_index: None,
                full_results: Vec::new(),
            });
            continue;
        }

        if let Some(rest) = line.strip_prefix("message ") {
            let tokens: Vec<&str> = rest.split_whitespace().collect();
            if tokens.len() < 2 {
                return Err(format!("{where_str}: invalid message header: {line}"));
            }
            let opcode: u32 = tokens[0]
                .parse()
                .map_err(|_| format!("{where_str}: invalid opcode {}", tokens[0]))?;
            let client_name = opcodes
                .get(&opcode)
                .cloned()
                .ok_or_else(|| format!("{where_str}: opcode {opcode} not in opcodes.tsv"))?;
            let name = tokens[1].to_owned();
            let mut header = HeaderMode::None;
            let mut ok_index = None;
            let mut full_results = Vec::new();
            for &flag in &tokens[2..] {
                if flag == "header" {
                    header = HeaderMode::Required;
                } else if flag == "header?" {
                    header = HeaderMode::Optional;
                } else if flag == "ok_only" {
                    ok_index = Some(1);
                } else if flag == "bare" {
                    // Bare messages still close with `end`
                } else if let Some(codes) = flag.strip_prefix("full=") {
                    for c in codes.split(',') {
                        if let Ok(v) = c.trim().parse::<u32>() {
                            full_results.push(v);
                        }
                    }
                } else {
                    return Err(format!("{where_str}: unknown message flag {flag}"));
                }
            }
            current = Some(StructDef {
                name,
                fields: Vec::new(),
                doc: Vec::new(),
                opcode: Some(opcode),
                client_name,
                header,
                ok_index,
                full_results,
            });
            continue;
        }

        return Err(format!("{where_str}: unexpected line: {line}"));
    }

    if current.is_some() {
        return Err(format!("{}: unclosed struct/message", path.display()));
    }
    if schema.domain.is_empty() {
        return Err(format!("{}: missing domain declaration", path.display()));
    }

    Ok(schema)
}

fn parse_field(
    line: &str,
    schema: &Schema,
    cond: &Option<(bool, String)>,
    where_str: &str,
) -> Result<Field, String> {
    let (code_part, comment_part) = match line.split_once('#') {
        Some((c, cm)) => (c.trim(), cm.trim().to_owned()),
        None => (line.trim(), String::new()),
    };

    if let Some(hex_str) = code_part.strip_prefix("lit ") {
        let hex: String = hex_str.chars().filter(|c| !c.is_whitespace()).collect();
        if !hex.len().is_multiple_of(2) {
            return Err(format!("{where_str}: odd hex literal {hex}"));
        }
        let mut bytes = Vec::with_capacity(hex.len() / 2);
        for i in (0..hex.len()).step_by(2) {
            let b = u8::from_str_radix(&hex[i..i + 2], 16)
                .map_err(|_| format!("{where_str}: bad hex byte {}", &hex[i..i + 2]))?;
            bytes.push(b);
        }
        return Ok(Field {
            ty: TypeKind::Lit,
            name: "_".to_owned(),
            default: None,
            comment: comment_part,
            literal: bytes,
            cond: cond.clone(),
        });
    }

    let (lhs, default) = match code_part.split_once('=') {
        Some((l, d)) => (l.trim(), Some(d.trim().to_owned())),
        None => (code_part, None),
    };

    let mut parts = lhs.split_whitespace();
    let ty_str = parts
        .next()
        .ok_or_else(|| format!("{where_str}: missing field type in {line}"))?;
    let name = parts
        .next()
        .ok_or_else(|| format!("{where_str}: missing field name in {line}"))?
        .to_owned();
    let ty = parse_type(ty_str, schema, where_str)?;

    Ok(Field {
        ty,
        name,
        default,
        comment: comment_part,
        literal: Vec::new(),
        cond: cond.clone(),
    })
}

fn split_type_args(text: &str) -> Vec<&str> {
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut parts = Vec::new();
    for (i, ch) in text.char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts
}

fn parse_type(text: &str, schema: &Schema, where_str: &str) -> Result<TypeKind, String> {
    if let Some(rest) = text.strip_suffix('>')
        && let Some((kind, inner)) = rest.split_once('<')
    {
        if inner == "?" {
            return Ok(TypeKind::Empty(kind.to_owned()));
        }
        let args = split_type_args(inner);
        return match kind {
            "vector" => Ok(TypeKind::Vector(Box::new(parse_type(
                args[0], schema, where_str,
            )?))),
            "set" => Ok(TypeKind::Set(Box::new(parse_type(
                args[0], schema, where_str,
            )?))),
            "array" => Ok(TypeKind::Array(Box::new(parse_type(
                args[0], schema, where_str,
            )?))),
            "pairs" => Ok(TypeKind::Pairs(Box::new(parse_type(
                args[0], schema, where_str,
            )?))),
            "map" => {
                if args.len() != 2 {
                    return Err(format!("{where_str}: map needs 2 type args: {text}"));
                }
                Ok(TypeKind::Map(
                    Box::new(parse_type(args[0], schema, where_str)?),
                    Box::new(parse_type(args[1], schema, where_str)?),
                ))
            }
            _ => Err(format!("{where_str}: unknown container {kind}")),
        };
    }

    if let Some(inner) = text.strip_prefix("raw[").and_then(|s| s.strip_suffix(']')) {
        let size: usize = inner
            .parse()
            .map_err(|_| format!("{where_str}: invalid raw size {text}"))?;
        return Ok(TypeKind::Raw(size));
    }

    match text {
        "i8" | "u8" | "i16" | "u16" | "i32" | "u32" | "i64" | "u64" | "f32" | "f64" | "bool"
        | "h32" => Ok(TypeKind::Scalar(text.to_owned())),
        "wstr" => Ok(TypeKind::Wstr),
        "wstrz" => Ok(TypeKind::Wstrz),
        "astr" => Ok(TypeKind::Astr),
        "wrest" => Ok(TypeKind::Wrest),
        "rest" => Ok(TypeKind::Rest),
        "ipv4" => Ok(TypeKind::Ipv4),
        _ => {
            if schema.externs.contains_key(text) {
                Ok(TypeKind::Extern(text.to_owned()))
            } else if schema
                .structs
                .iter()
                .any(|s| s.name == text && s.opcode.is_none())
            {
                Ok(TypeKind::Struct(text.to_owned()))
            } else {
                Err(format!("{where_str}: unknown type {text:?}"))
            }
        }
    }
}
