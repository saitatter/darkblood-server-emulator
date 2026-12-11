// SPDX-License-Identifier: AGPL-3.0-only
//! Rust source code generator for parsed `schemas/*.jsch` definitions.

use std::collections::BTreeSet;
use std::fmt::Write;

use crate::parser::{Field, HeaderMode, Schema, StructDef, TypeKind};

const RUST_KEYWORDS: &[&str] = &[
    "type", "match", "ref", "move", "in", "use", "box", "loop", "self", "mod", "fn", "pub",
    "struct", "enum", "impl", "trait", "where", "as", "async", "await", "const", "crate", "dyn",
    "else", "extern", "false", "for", "if", "let", "mut", "return", "static", "super", "true",
    "unsafe", "while", "yield", "try", "macro", "final", "override", "abstract",
];

fn rust_ident(name: &str) -> String {
    if RUST_KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_owned()
    }
}

fn rust_type(ty: &TypeKind) -> String {
    match ty {
        TypeKind::Scalar(s) => match s.as_str() {
            "h32" => "u32".to_owned(),
            other => other.to_owned(),
        },
        TypeKind::Wstr | TypeKind::Wstrz | TypeKind::Astr | TypeKind::Wrest => "String".to_owned(),
        TypeKind::Rest => "Vec<u8>".to_owned(),
        TypeKind::Ipv4 => "std::net::Ipv4Addr".to_owned(),
        TypeKind::Raw(n) => format!("[u8; {n}]"),
        TypeKind::Vector(inner)
        | TypeKind::Set(inner)
        | TypeKind::Array(inner)
        | TypeKind::Pairs(inner) => format!("Vec<{}>", rust_type(inner)),
        TypeKind::Map(k, v) => format!(
            "std::collections::BTreeMap<{}, {}>",
            rust_type(k),
            rust_type(v)
        ),
        TypeKind::Struct(name) | TypeKind::Extern(name) => name.clone(),
        TypeKind::Lit | TypeKind::Empty(_) => "()".to_owned(),
    }
}

fn rust_default(field: &Field) -> String {
    if let Some(ref def) = field.default {
        return parse_default_expr(def, &field.ty);
    }
    match &field.ty {
        TypeKind::Scalar(s) => match s.as_str() {
            "bool" => "false".to_owned(),
            "f32" | "f64" => "0.0".to_owned(),
            _ => "0".to_owned(),
        },
        TypeKind::Wstr | TypeKind::Wstrz | TypeKind::Astr | TypeKind::Wrest => {
            "String::new()".to_owned()
        }
        TypeKind::Rest => "Vec::new()".to_owned(),
        TypeKind::Ipv4 => "std::net::Ipv4Addr::LOCALHOST".to_owned(),
        TypeKind::Raw(n) => format!("[0u8; {n}]"),
        TypeKind::Vector(_) | TypeKind::Set(_) | TypeKind::Array(_) | TypeKind::Pairs(_) => {
            "Vec::new()".to_owned()
        }
        TypeKind::Map(_, _) => "std::collections::BTreeMap::new()".to_owned(),
        TypeKind::Struct(name) | TypeKind::Extern(name) => format!("{name}::default()"),
        TypeKind::Lit | TypeKind::Empty(_) => "()".to_owned(),
    }
}

fn parse_default_expr(def: &str, ty: &TypeKind) -> String {
    let def = def.trim();
    if def == "layer_net_id()" {
        return "crate::types::default_layer_net_id()".to_owned();
    }
    if def == "default_world_details()" {
        return "crate::messages::character::CharacterWorldDetails::default()".to_owned();
    }
    if let Some(inner) = def
        .strip_prefix("layer_net_id(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let args: Vec<&str> = inner.split(',').map(str::trim).collect();
        if args.len() == 2 {
            let sq = args[0].trim_matches('\'');
            return format!("crate::types::layer_net_id({sq:?}, {})", args[1]);
        }
        if args.len() == 1 && !args[0].is_empty() {
            let sq = args[0].trim_matches('\'');
            return format!("crate::types::layer_net_id({sq:?}, 0)");
        }
        return "crate::types::default_layer_net_id()".to_owned();
    }
    if let Some(struct_name) = def.strip_suffix("()") {
        return format!("{struct_name}::default()");
    }
    if def == "DyeBlock(0, 0, 0)" {
        return "DyeBlock { part: 0, color: 0, effect: 0 }".to_owned();
    }
    if def.starts_with("Item(") {
        return "Item::default()".to_owned();
    }
    if def.starts_with("Bag(") {
        return "Bag::default()".to_owned();
    }
    if let Some((ctor, rest)) = def.split_once('(')
        && let Some(args_str) = rest.strip_suffix(')')
        && args_str.contains('=')
    {
        let fields: Vec<String> = args_str
            .split(',')
            .map(|pair| {
                let (k, v) = pair.split_once('=').expect("k=v");
                format!("{}: {}", rust_ident(k.trim()), v.trim())
            })
            .collect();
        return format!("{ctor} {{ {}, ..Default::default() }}", fields.join(", "));
    }
    if def.starts_with('\'') && def.ends_with('\'') {
        let inner = &def[1..def.len() - 1];
        if matches!(ty, TypeKind::Ipv4) {
            let parts: Vec<&str> = inner.split('.').collect();
            if parts.len() == 4 {
                return format!(
                    "std::net::Ipv4Addr::new({}, {}, {}, {})",
                    parts[0], parts[1], parts[2], parts[3]
                );
            }
        }
        return format!("{inner:?}.to_owned()");
    }
    match ty {
        TypeKind::Scalar(s) => match s.as_str() {
            "bool" => def.to_lowercase(),
            "f32" | "f64" => {
                if def.contains('.') {
                    def.to_owned()
                } else {
                    format!("{def}.0")
                }
            }
            "u8" | "u16" | "u32" | "u64" | "h32" => {
                if def.starts_with('-') {
                    // e.g. -1 as u32 -> (-1i32) as u32
                    let target = if s == "h32" { "u32" } else { s.as_str() };
                    let signed = match target {
                        "u8" => "i8",
                        "u16" => "i16",
                        "u32" => "i32",
                        "u64" => "i64",
                        _ => "i32",
                    };
                    format!("({def}{signed}) as {target}")
                } else {
                    def.to_owned()
                }
            }
            "i8" | "i16" | "i32" | "i64" => {
                if def.starts_with("0x") || def.starts_with("0X") {
                    let unsigned = match s.as_str() {
                        "i8" => "u8",
                        "i16" => "u16",
                        "i32" => "u32",
                        "i64" => "u64",
                        _ => "u32",
                    };
                    format!("({def}_{unsigned}) as {s}")
                } else {
                    def.to_owned()
                }
            }
            _ => def.to_owned(),
        },
        _ => def.to_owned(),
    }
}

fn extern_use_path(name: &str, module: &str) -> String {
    if module == "types" {
        format!("crate::types::{name}")
    } else if let Some(dom) = module.strip_prefix("darkblood.games.network.messages.") {
        format!("crate::messages::{dom}::{name}")
    } else if module.contains('.') {
        format!("crate::types::{name}")
    } else {
        format!("crate::messages::{module}::{name}")
    }
}

fn emit_write_expr(ty: &TypeKind, expr: &str, out: &mut String, indent: &str) {
    match ty {
        TypeKind::Scalar(s) => match s.as_str() {
            "i8" => writeln!(out, "{indent}w.write_i8({expr});").unwrap(),
            "u8" => writeln!(out, "{indent}w.write_u8({expr});").unwrap(),
            "i16" => writeln!(out, "{indent}w.write_i16({expr});").unwrap(),
            "u16" => writeln!(out, "{indent}w.write_u16({expr});").unwrap(),
            "i32" => writeln!(out, "{indent}w.write_i32({expr});").unwrap(),
            "u32" | "h32" => writeln!(out, "{indent}w.write_u32({expr});").unwrap(),
            "i64" => writeln!(out, "{indent}w.write_i64({expr});").unwrap(),
            "u64" => writeln!(out, "{indent}w.write_u64({expr});").unwrap(),
            "f32" => writeln!(out, "{indent}w.write_f32({expr});").unwrap(),
            "f64" => writeln!(out, "{indent}w.write_f64({expr});").unwrap(),
            "bool" => writeln!(out, "{indent}w.write_bool({expr});").unwrap(),
            _ => unreachable!(),
        },
        TypeKind::Wstr => writeln!(out, "{indent}w.write_wstring(&{expr});").unwrap(),
        TypeKind::Wstrz => writeln!(out, "{indent}w.write_wstring_z(&{expr});").unwrap(),
        TypeKind::Astr => writeln!(out, "{indent}w.write_astring(&{expr});").unwrap(),
        TypeKind::Wrest => writeln!(out, "{indent}w.write_wrest(&{expr});").unwrap(),
        TypeKind::Rest => writeln!(out, "{indent}w.write_bytes(&{expr});").unwrap(),
        TypeKind::Ipv4 => writeln!(out, "{indent}w.write_ipv4({expr});").unwrap(),
        TypeKind::Raw(_) => writeln!(out, "{indent}w.write_bytes(&{expr});").unwrap(),
        TypeKind::Struct(_) | TypeKind::Extern(_) => {
            writeln!(out, "{indent}{expr}.encode(w);").unwrap();
        }
        TypeKind::Vector(inner) => {
            writeln!(out, "{indent}w.write_u8(crate::jser::TAG_VECTOR);").unwrap();
            writeln!(out, "{indent}w.write_varuint({expr}.len() as u32);").unwrap();
            writeln!(out, "{indent}for item in &{expr} {{").unwrap();
            emit_write_ref(inner, "item", out, &format!("{indent}    "));
            writeln!(out, "{indent}}}").unwrap();
        }
        TypeKind::Set(inner) => {
            writeln!(out, "{indent}w.write_u8(crate::jser::TAG_SET);").unwrap();
            writeln!(out, "{indent}w.write_varuint({expr}.len() as u32);").unwrap();
            writeln!(out, "{indent}for item in &{expr} {{").unwrap();
            emit_write_ref(inner, "item", out, &format!("{indent}    "));
            writeln!(out, "{indent}}}").unwrap();
        }
        TypeKind::Array(inner) => {
            writeln!(out, "{indent}w.write_varuint({expr}.len() as u32);").unwrap();
            writeln!(out, "{indent}for item in &{expr} {{").unwrap();
            emit_write_ref(inner, "item", out, &format!("{indent}    "));
            writeln!(out, "{indent}}}").unwrap();
        }
        TypeKind::Pairs(inner) => {
            writeln!(out, "{indent}w.write_u8(crate::jser::TAG_MAP);").unwrap();
            writeln!(out, "{indent}w.write_varuint({expr}.len() as u32);").unwrap();
            writeln!(out, "{indent}for item in &{expr} {{").unwrap();
            emit_write_ref(inner, "item", out, &format!("{indent}    "));
            writeln!(out, "{indent}}}").unwrap();
        }
        TypeKind::Map(k, v) => {
            writeln!(out, "{indent}w.write_u8(crate::jser::TAG_MAP);").unwrap();
            writeln!(out, "{indent}w.write_varuint({expr}.len() as u32);").unwrap();
            writeln!(out, "{indent}for (k, v) in &{expr} {{").unwrap();
            writeln!(out, "{indent}    w.write_u8(crate::jser::TAG_PAIR);").unwrap();
            emit_write_ref(k, "k", out, &format!("{indent}    "));
            emit_write_ref(v, "v", out, &format!("{indent}    "));
            writeln!(out, "{indent}}}").unwrap();
        }
        TypeKind::Empty(kind) => {
            let tag = match kind.as_str() {
                "vector" => "Some(crate::jser::TAG_VECTOR)",
                "set" => "Some(crate::jser::TAG_SET)",
                "map" => "Some(crate::jser::TAG_MAP)",
                _ => "None",
            };
            writeln!(out, "{indent}w.write_empty_container({tag});").unwrap();
        }
        TypeKind::Lit => {}
    }
}

fn emit_write_ref(ty: &TypeKind, var: &str, out: &mut String, indent: &str) {
    match ty {
        TypeKind::Scalar(_) | TypeKind::Ipv4 => {
            emit_write_expr(ty, &format!("*{var}"), out, indent);
        }
        TypeKind::Raw(_) => {
            writeln!(out, "{indent}w.write_bytes({var}.as_slice());").unwrap();
        }
        TypeKind::Wstr | TypeKind::Wstrz | TypeKind::Astr | TypeKind::Wrest | TypeKind::Rest => {
            emit_write_expr(ty, var, out, indent);
        }
        TypeKind::Struct(_) | TypeKind::Extern(_) => {
            writeln!(out, "{indent}{var}.encode(w);").unwrap();
        }
        _ => {
            emit_write_expr(ty, &format!("(*{var})"), out, indent);
        }
    }
}

fn emit_read_expr(ty: &TypeKind) -> String {
    match ty {
        TypeKind::Scalar(s) => match s.as_str() {
            "i8" => "r.read_i8()?".to_owned(),
            "u8" => "r.read_u8()?".to_owned(),
            "i16" => "r.read_i16()?".to_owned(),
            "u16" => "r.read_u16()?".to_owned(),
            "i32" => "r.read_i32()?".to_owned(),
            "u32" | "h32" => "r.read_u32()?".to_owned(),
            "i64" => "r.read_i64()?".to_owned(),
            "u64" => "r.read_u64()?".to_owned(),
            "f32" => "r.read_f32()?".to_owned(),
            "f64" => "r.read_f64()?".to_owned(),
            "bool" => "r.read_bool()?".to_owned(),
            _ => unreachable!(),
        },
        TypeKind::Wstr => "r.read_wstring()?".to_owned(),
        TypeKind::Wstrz => "r.read_wstring_z()?".to_owned(),
        TypeKind::Astr => "r.read_astring()?".to_owned(),
        TypeKind::Wrest => "r.read_wrest()?".to_owned(),
        TypeKind::Rest => "r.read_rest().to_vec()".to_owned(),
        TypeKind::Ipv4 => "r.read_ipv4()?".to_owned(),
        TypeKind::Raw(n) => format!("r.read_array::<{n}>()?"),
        TypeKind::Struct(name) | TypeKind::Extern(name) => format!("{name}::decode(r)?"),
        TypeKind::Vector(inner) => {
            format!("r.read_tagged_vector(|r| Ok({}))?", emit_read_expr(inner))
        }
        TypeKind::Set(inner) => {
            format!("r.read_tagged_set(|r| Ok({}))?", emit_read_expr(inner))
        }
        TypeKind::Array(inner) => {
            format!("r.read_vector(|r| Ok({}))?", emit_read_expr(inner))
        }
        TypeKind::Pairs(inner) => {
            format!(
                "{{ r.expect_tag(crate::jser::TAG_MAP)?; r.read_vector(|r| Ok({}))? }}",
                emit_read_expr(inner)
            )
        }
        TypeKind::Map(k, v) => {
            format!(
                "r.read_tagged_map(|r| Ok({}), |r| Ok({}))?",
                emit_read_expr(k),
                emit_read_expr(v)
            )
        }
        TypeKind::Empty(kind) => {
            let tag = match kind.as_str() {
                "vector" => "Some(crate::jser::TAG_VECTOR)",
                "set" => "Some(crate::jser::TAG_SET)",
                "map" => "Some(crate::jser::TAG_MAP)",
                _ => "None",
            };
            format!("r.read_empty_container({tag})?")
        }
        TypeKind::Lit => "()".to_owned(),
    }
}

pub fn generate_domain_rs(schema: &Schema) -> String {
    let mut out = String::new();
    writeln!(out, "// SPDX-License-Identifier: AGPL-3.0-only").unwrap();
    writeln!(
        out,
        "// DO NOT EDIT — generated from schemas/{}.jsch by darkblood-codegen.",
        schema.domain
    )
    .unwrap();
    writeln!(
        out,
        "#![allow(clippy::all, dead_code, non_snake_case, unused_imports, unused_variables, unused_mut)]"
    )
    .unwrap();
    if !schema.doc.is_empty() {
        writeln!(out, "//! {}", schema.doc).unwrap();
    }
    writeln!(out).unwrap();
    writeln!(
        out,
        "use crate::jser::{{JSerReader, JSerWriter, REQUEST_HEADER, REQUEST_HEADER_BYTES, WireError}};"
    )
    .unwrap();

    // Emit imports for externs (deduplicated & sorted)
    let mut uses = BTreeSet::new();
    for ext in schema.externs.values() {
        uses.insert(extern_use_path(&ext.name, &ext.module));
    }
    for u in uses {
        writeln!(out, "use {u};").unwrap();
    }
    writeln!(out).unwrap();

    for st in &schema.structs {
        emit_struct(st, &mut out);
    }
    out
}

fn emit_struct(st: &StructDef, out: &mut String) {
    if let Some(op) = st.opcode {
        writeln!(out, "/// Opcode {op}: `{}`.", st.client_name).unwrap();
    }
    for line in &st.doc {
        let escaped = line.replace('[', "\\[").replace(']', "\\]");
        writeln!(out, "/// {escaped}").unwrap();
    }
    writeln!(out, "#[derive(Debug, Clone, PartialEq)]").unwrap();
    writeln!(out, "pub struct {} {{", st.name).unwrap();
    if st.header != HeaderMode::None {
        writeln!(out, "    pub header: u32,").unwrap();
    }
    for f in &st.fields {
        if f.is_anon() {
            continue;
        }
        let ident = rust_ident(&f.name);
        let ty = rust_type(&f.ty);
        if !f.comment.is_empty() {
            writeln!(out, "    // {}", f.comment).unwrap();
        }
        writeln!(out, "    pub {ident}: {ty},").unwrap();
    }
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();

    // Default impl
    writeln!(out, "impl Default for {} {{", st.name).unwrap();
    writeln!(out, "    fn default() -> Self {{").unwrap();
    writeln!(out, "        Self {{").unwrap();
    if st.header != HeaderMode::None {
        writeln!(out, "            header: REQUEST_HEADER,").unwrap();
    }
    for f in &st.fields {
        if f.is_anon() {
            continue;
        }
        let ident = rust_ident(&f.name);
        let def = rust_default(f);
        writeln!(out, "            {ident}: {def},").unwrap();
    }
    writeln!(out, "        }}").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();

    // Inherent impl: OPCODE, CLIENT_NAME, encode, to_bytes, decode, from_bytes
    writeln!(out, "impl {} {{", st.name).unwrap();
    if let Some(op) = st.opcode {
        writeln!(out, "    pub const OPCODE: u32 = {op};").unwrap();
        writeln!(
            out,
            "    pub const CLIENT_NAME: &'static str = {:?};",
            st.client_name
        )
        .unwrap();
        writeln!(out).unwrap();
    }

    // encode
    writeln!(out, "    pub fn encode(&self, w: &mut JSerWriter) {{").unwrap();
    if st.header != HeaderMode::None {
        writeln!(out, "        w.write_u32(self.header);").unwrap();
    }
    let result_field_ident = st
        .fields
        .first()
        .filter(|f| !f.is_anon())
        .map(|f| rust_ident(&f.name));

    for (idx, f) in st.fields.iter().enumerate() {
        if let Some(ok_idx) = st.ok_index
            && idx == ok_idx
            && let Some(ref res_ident) = result_field_ident
        {
            if st.full_results.is_empty() {
                writeln!(out, "        if self.{res_ident} != 0 {{ return; }}").unwrap();
            } else {
                let conds: Vec<String> = st
                    .full_results
                    .iter()
                    .map(|c| format!("self.{res_ident} != {c}"))
                    .collect();
                writeln!(
                    out,
                    "        if self.{res_ident} != 0 && {} {{ return; }}",
                    conds.join(" && ")
                )
                .unwrap();
            }
        }

        let base_indent = if let Some((pos, ref cond_name)) = f.cond {
            let ci = rust_ident(cond_name);
            let check = cond_truth_expr(st, &ci, pos, true);
            writeln!(out, "        if {check} {{").unwrap();
            "            "
        } else {
            "        "
        };

        if matches!(f.ty, TypeKind::Lit) {
            let bytes: Vec<String> = f.literal.iter().map(|b| format!("0x{b:02x}")).collect();
            writeln!(out, "{base_indent}w.write_bytes(&[{}]);", bytes.join(", ")).unwrap();
        } else if f.is_anon() {
            let def = rust_default(f);
            emit_write_expr(&f.ty, &def, out, base_indent);
        } else {
            let ident = rust_ident(&f.name);
            emit_write_expr(&f.ty, &format!("self.{ident}"), out, base_indent);
        }

        if f.cond.is_some() {
            writeln!(out, "        }}").unwrap();
        }
    }
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();

    writeln!(out, "    pub fn to_bytes(&self) -> Vec<u8> {{").unwrap();
    writeln!(out, "        let mut w = JSerWriter::new();").unwrap();
    writeln!(out, "        self.encode(&mut w);").unwrap();
    writeln!(out, "        w.into_bytes()").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();

    // decode
    writeln!(
        out,
        "    pub fn decode(r: &mut JSerReader<'_>) -> Result<Self, WireError> {{"
    )
    .unwrap();
    writeln!(out, "        let mut out = Self::default();").unwrap();
    match st.header {
        HeaderMode::Required => {
            writeln!(out, "        let hdr = r.read_u32()?;").unwrap();
            writeln!(
                out,
                "        if hdr != REQUEST_HEADER {{ return Err(WireError::InvalidHeader(hdr)); }}"
            )
            .unwrap();
            writeln!(out, "        out.header = hdr;").unwrap();
        }
        HeaderMode::Optional => {
            writeln!(
                out,
                "        if r.peek(4) == REQUEST_HEADER_BYTES {{ out.header = r.read_u32()?; }}"
            )
            .unwrap();
        }
        HeaderMode::None => {}
    }

    for (idx, f) in st.fields.iter().enumerate() {
        if let Some(ok_idx) = st.ok_index
            && idx == ok_idx
            && let Some(ref res_ident) = result_field_ident
        {
            if st.full_results.is_empty() {
                writeln!(out, "        if out.{res_ident} != 0 {{ return Ok(out); }}").unwrap();
            } else {
                let conds: Vec<String> = st
                    .full_results
                    .iter()
                    .map(|c| format!("out.{res_ident} != {c}"))
                    .collect();
                writeln!(
                    out,
                    "        if out.{res_ident} != 0 && {} {{ return Ok(out); }}",
                    conds.join(" && ")
                )
                .unwrap();
            }
        }

        let base_indent = if let Some((pos, ref cond_name)) = f.cond {
            let ci = rust_ident(cond_name);
            let check = cond_truth_expr(st, &ci, pos, false);
            writeln!(out, "        if {check} {{").unwrap();
            "            "
        } else {
            "        "
        };

        if matches!(f.ty, TypeKind::Lit) {
            let bytes: Vec<String> = f.literal.iter().map(|b| format!("0x{b:02x}")).collect();
            writeln!(
                out,
                "{base_indent}r.expect_bytes(&[{}])?;",
                bytes.join(", ")
            )
            .unwrap();
        } else if f.is_anon() {
            let expr = emit_read_expr(&f.ty);
            writeln!(out, "{base_indent}let _ = {expr};").unwrap();
        } else {
            let ident = rust_ident(&f.name);
            let expr = emit_read_expr(&f.ty);
            writeln!(out, "{base_indent}out.{ident} = {expr};").unwrap();
        }

        if f.cond.is_some() {
            writeln!(out, "        }}").unwrap();
        }
    }
    writeln!(out, "        Ok(out)").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();

    writeln!(
        out,
        "    pub fn from_bytes(data: &[u8]) -> Result<Self, WireError> {{"
    )
    .unwrap();
    writeln!(out, "        let mut r = JSerReader::new(data);").unwrap();
    writeln!(out, "        Self::decode(&mut r)").unwrap();
    writeln!(out, "    }}").unwrap();

    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();

    if st.opcode.is_some() {
        writeln!(out, "impl crate::Message for {} {{", st.name).unwrap();
        writeln!(out, "    const OPCODE: u32 = Self::OPCODE;").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "    fn to_bytes(&self) -> Vec<u8> {{").unwrap();
        writeln!(out, "        Self::to_bytes(self)").unwrap();
        writeln!(out, "    }}").unwrap();
        writeln!(out).unwrap();
        writeln!(
            out,
            "    fn from_bytes(data: &[u8]) -> Result<Self, WireError> {{"
        )
        .unwrap();
        writeln!(out, "        Self::from_bytes(data)").unwrap();
        writeln!(out, "    }}").unwrap();
        writeln!(out, "}}").unwrap();
        writeln!(out).unwrap();
    }
}

fn cond_truth_expr(st: &StructDef, ident: &str, positive: bool, is_self: bool) -> String {
    let prefix = if is_self { "self" } else { "out" };
    let is_bool = st
        .fields
        .iter()
        .find(|f| rust_ident(&f.name) == ident)
        .is_some_and(|f| matches!(&f.ty, TypeKind::Scalar(s) if s == "bool"));
    if is_bool {
        if positive {
            format!("{prefix}.{ident}")
        } else {
            format!("!{prefix}.{ident}")
        }
    } else if positive {
        format!("{prefix}.{ident} != 0")
    } else {
        format!("{prefix}.{ident} == 0")
    }
}

pub fn generate_mod_rs(domains: &[String]) -> String {
    let mut out = String::new();
    writeln!(out, "// SPDX-License-Identifier: AGPL-3.0-only").unwrap();
    writeln!(
        out,
        "// DO NOT EDIT — generated from schemas/*.jsch by darkblood-codegen."
    )
    .unwrap();
    writeln!(out).unwrap();
    for dom in domains {
        writeln!(out, "pub mod {dom};").unwrap();
    }
    out
}
