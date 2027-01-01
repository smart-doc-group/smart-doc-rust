//! Markdown documentation generation aligned with the smart-doc REST API Markdown
//! template (`AllInOne.md` / `ApiDoc.md` from the Java smart-doc project)

use std::collections::BTreeMap;
use std::fmt::Write;

use serde_json::Value;
use smart_doc_core::config::Config;
use smart_doc_core::model::{Api, ApiDoc, Field, TypeRef};
use smart_doc_mock::MockGenerator;

/// Default content type when the model does not carry one
const CONTENT_TYPE: &str = "application/json";
/// Placement shown when a field has no doc comment (same text as smart-doc)
const NO_COMMENTS: &str = "No comments found.";
/// Placement shown in the `Since` column when no version is known
const NO_SINCE: &str = "-";
/// Nested field indentation: 5 `&nbsp;` per level, same as smart-doc's `FIELD_SPACE`
const FIELD_SPACE: &str = "&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;";
/// Nested field marker, same as smart-doc's `PARAM_PREFIX`
const PARAM_PREFIX: &str = "└─";
/// Maximum nesting depth when flattening data models
const MAX_DEPTH: usize = 5;

/// Sorted unique group names present in the document
pub fn groups(doc: &ApiDoc) -> Vec<String> {
    let mut groups: Vec<String> = doc.apis.iter().map(|a| a.group.clone()).collect();
    groups.sort_unstable();
    groups.dedup();
    groups
}

/// Generate Markdown API documentation (single AllInOne file)
pub fn generate(doc: &ApiDoc, config: &Config) -> String {
    let mut out = String::new();
    if !doc.project_name.is_empty() {
        let _ = writeln!(out, "# {}\n", doc.project_name);
    }

    let mock = MockGenerator::new(&config.mock).with_types(config.types.clone());
    let groups = groups(doc);
    // Like smart-doc's `apiDocListOnlyHasDefaultGroup`: omit the group heading
    // when all endpoints belong to a single group
    let has_multiple_groups = groups.len() > 1;

    for group in &groups {
        if has_multiple_groups {
            let heading = if group.is_empty() { "Ungrouped" } else { group.as_str() };
            let _ = writeln!(out, "# {heading}\n");
        }
        for api in doc.apis.iter().filter(|a| a.group == *group) {
            render_api(&mut out, api, doc, config, &mock);
        }
    }
    out
}

/// Generate a Markdown document for a single group (`<group>Api.md`), following
/// smart-doc's per-controller `ApiDoc.md` template: `# {group}` then `## {endpoint}`
pub fn generate_group(doc: &ApiDoc, config: &Config, group: &str) -> String {
    let mut out = String::new();
    let heading = if group.is_empty() { "Ungrouped" } else { group };
    let _ = writeln!(out, "# {heading}\n");
    let mock = MockGenerator::new(&config.mock).with_types(config.types.clone());
    for api in doc.apis.iter().filter(|a| a.group == group) {
        render_api(&mut out, api, doc, config, &mock);
    }
    out
}

fn render_api(out: &mut String, api: &Api, doc: &ApiDoc, config: &Config, mock: &MockGenerator) {
    // smart-doc uses the first line of the comment as the heading (desc)
    // and the remaining text as the description (detail)
    let (summary, detail) = split_description(&api.description);
    let summary = if summary.is_empty() {
        format!("{} {}", api.method, api.path)
    } else {
        summary
    };
    if api.deprecated {
        let _ = writeln!(out, "## ~~{summary}~~\n");
    } else {
        let _ = writeln!(out, "## {summary}\n");
    }

    let _ = writeln!(out, "**URL:** {}\n", full_url(api, config));
    let _ = writeln!(out, "**Type:** {}\n", api.method);
    let _ = writeln!(out, "**Content-Type:** {}\n", content_type_of(api));
    if !detail.is_empty() {
        let _ = writeln!(out, "**Description:** {detail}\n");
    }

    if !api.headers.is_empty() {
        let rows = flatten_fields(&api.headers, doc, mock, &config.types);
        render_param_table(out, "Request-headers:", "Header", &rows);
    }
    if !api.path_variables.is_empty() {
        let rows = flatten_fields(&api.path_variables, doc, mock, &config.types);
        render_param_table(out, "Path-parameters:", "Parameter", &rows);
    }
    if !api.query_params.is_empty() {
        let rows = flatten_fields(&api.query_params, doc, mock, &config.types);
        render_param_table(out, "Query-parameters:", "Parameter", &rows);
    }
    if let Some(body) = &api.request_body {
        if !body.fields.is_empty() {
            let rows = flatten_fields(&body.fields, doc, mock, &config.types);
            render_param_table(out, "Body-parameters:", "Parameter", &rows);
        }
    }

    if config.mock.enabled {
        let _ = writeln!(
            out,
            "**Request-example:**\n```bash\n{}\n```\n",
            build_curl(api, doc, config, mock)
        );
    }

    if let Some(body) = api.responses.iter().find_map(|r| r.body.as_ref()) {
        if !body.fields.is_empty() {
            let rows = flatten_fields(&body.fields, doc, mock, &config.types);
            render_response_fields(out, &rows);
        }
        if config.mock.enabled {
            let example = mock.mock_schema(body, &doc.schemas);
            let _ = writeln!(
                out,
                "**Response-example:**\n```json\n{}\n```\n",
                serde_json::to_string_pretty(&example).unwrap_or_default()
            );
        }
    }
}

/// A flattened parameter / field row for table rendering
struct Row {
    name: String,
    ty: String,
    required: bool,
    description: String,
    example: String,
}

/// Flatten fields into table rows, expanding nested object / array-of-object fields
/// with tree prefixes (`&nbsp;...└─name`), like smart-doc does
fn flatten_fields(
    fields: &[Field],
    doc: &ApiDoc,
    mock: &MockGenerator,
    types: &BTreeMap<String, String>,
) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut stack = Vec::new();
    flatten_into(fields, doc, mock, types, 0, &mut stack, &mut rows);
    rows
}

#[allow(clippy::too_many_arguments)]
fn flatten_into(
    fields: &[Field],
    doc: &ApiDoc,
    mock: &MockGenerator,
    types: &BTreeMap<String, String>,
    depth: usize,
    stack: &mut Vec<String>,
    out: &mut Vec<Row>,
) {
    for field in fields {
        let inner = field.ty.strip_option();
        let (ty_display, child_ty) = if inner.is_vec() {
            ("array".to_string(), inner.inner())
        } else {
            (md_type(inner, doc, types), Some(inner))
        };
        let name = if depth == 0 {
            field.name.clone()
        } else {
            format!("{}{PARAM_PREFIX}{}", FIELD_SPACE.repeat(depth), field.name)
        };
        let description = if field.description.trim().is_empty() {
            NO_COMMENTS.to_string()
        } else {
            field.description.clone()
        };
        out.push(Row {
            name,
            ty: ty_display,
            required: field.required,
            description,
            example: example_value(field, doc, mock),
        });

        if depth >= MAX_DEPTH {
            continue;
        }
        // Expand named struct types (also the item type of `Vec<T>`) into child rows
        if let Some(child) = child_ty {
            // Look up instantiated schemas for generic types, e.g. `Page<Order>`
            let key = child.type_key();
            // Circular reference: do not expand a schema that is already being expanded
            if stack.iter().any(|name| name == &key) {
                continue;
            }
            if let Some(schema) = doc.schemas.get(&key) {
                if !schema.is_enum() && !schema.fields.is_empty() {
                    stack.push(key);
                    flatten_into(&schema.fields, doc, mock, types, depth + 1, stack, out);
                    stack.pop();
                }
            }
        }
    }
}

/// Render a parameter table with the smart-doc column layout
fn render_param_table(out: &mut String, title: &str, first_col: &str, rows: &[Row]) {
    let _ = writeln!(out, "**{title}**\n");
    let _ = writeln!(
        out,
        "| {first_col} | Type | Required | Description | Since | Example |"
    );
    out.push_str("|-----------|------|----------|-------------|-------|---------|\n");
    for row in rows {
        let _ = writeln!(
            out,
            "|{}|{}|{}|{}|{}|{}|",
            row.name,
            row.ty,
            row.required,
            escape_cell(&row.description),
            NO_SINCE,
            escape_cell(&row.example),
        );
    }
    out.push('\n');
}

/// Render the response field table (no Required column, as in the smart-doc template)
fn render_response_fields(out: &mut String, rows: &[Row]) {
    out.push_str("**Response-fields:**\n\n");
    out.push_str("| Field | Type | Description | Since | Example |\n");
    out.push_str("|-------|------|-------------|-------|---------|\n");
    for row in rows {
        let _ = writeln!(
            out,
            "|{}|{}|{}|{}|{}|",
            row.name,
            row.ty,
            escape_cell(&row.description),
            NO_SINCE,
            escape_cell(&row.example),
        );
    }
    out.push('\n');
}

/// Split a description into a short summary (first line) and the detail (remaining lines)
fn split_description(description: &str) -> (String, String) {
    let mut lines = description.lines();
    let summary = lines.next().unwrap_or("").trim().to_string();
    let detail = lines.collect::<Vec<_>>().join("\n").trim().to_string();
    (summary, detail)
}

/// Build a curl request example in the smart-doc style:
/// `curl -X POST -H "Content-Type: application/json" -i '<url>' --data '<json>'`
fn build_curl(api: &Api, doc: &ApiDoc, config: &Config, mock: &MockGenerator) -> String {
    let url = build_url(api, doc, config, mock);
    let mut cmd = format!("curl -X {}", api.method.as_str());
    if url.starts_with("https") {
        cmd.push_str(" -k");
    }
    cmd.push_str(&format!(" -H \"Content-Type: {}\"", content_type_of(api)));
    for header in &api.headers {
        let value = example_value(header, doc, mock);
        if value.is_empty() {
            cmd.push_str(&format!(" -H \"{}\"", header.name));
        } else {
            cmd.push_str(&format!(" -H \"{}:{value}\"", header.name));
        }
    }
    cmd.push_str(&format!(" -i '{url}'"));
    if let Some(body) = &api.request_body {
        let data = if is_form(api) {
            // url-encoded form body: `name=value&name=value`
            body.fields
                .iter()
                .map(|field| format!("{}={}", field.name, example_value(field, doc, mock)))
                .collect::<Vec<_>>()
                .join("&")
        } else {
            // Pretty-printed JSON body, matching smart-doc's request example
            serde_json::to_string_pretty(&mock.mock_schema(body, &doc.schemas)).unwrap_or_default()
        };
        let escaped = data.replace('\'', "'\\''");
        cmd.push_str(&format!(" --data '{escaped}'"));
    }
    cmd
}

/// Effective request content type of an endpoint
fn content_type_of(api: &Api) -> &str {
    if api.content_type.is_empty() {
        CONTENT_TYPE
    } else {
        api.content_type.as_str()
    }
}

fn is_form(api: &Api) -> bool {
    api.content_type.starts_with("application/x-www-form-urlencoded")
}

/// Full request URL for the `**URL:**` line: server address + path template
fn full_url(api: &Api, config: &Config) -> String {
    let base = config.server.url.trim_end_matches('/');
    if base.is_empty() {
        api.path.clone()
    } else {
        format!("{base}{}", api.path)
    }
}

/// Build the curl URL: fill path variables with example values and append query parameters
fn build_url(api: &Api, doc: &ApiDoc, config: &Config, mock: &MockGenerator) -> String {
    let mut path = api.path.clone();
    for var in &api.path_variables {
        let value = example_value(var, doc, mock);
        let value = if value.is_empty() {
            "1".to_string()
        } else {
            value
        };
        path = path.replace(&format!("{{{}}}", var.name), &value);
        path = path.replace(&format!(":{}", var.name), &value);
    }
    if !api.query_params.is_empty() {
        let query: Vec<String> = api
            .query_params
            .iter()
            .map(|field| format!("{}={}", field.name, example_value(field, doc, mock)))
            .collect();
        path.push(if path.contains('?') { '&' } else { '?' });
        path.push_str(&query.join("&"));
    }
    let base = config.server.url.trim_end_matches('/');
    if base.is_empty() {
        path
    } else {
        format!("{base}{path}")
    }
}

/// Display type for tables, using smart-doc style names
/// (`string`, `int32`, `int64`, `boolean`, `object`, `array`, ...);
/// `[types]` mappings from the config take priority (e.g. `Uuid = "string:uuid"`)
fn md_type(ty: &TypeRef, doc: &ApiDoc, types: &BTreeMap<String, String>) -> String {
    let ty = ty.strip_option();
    if ty.is_vec() {
        return "array".to_string();
    }
    if ty.is_map() {
        return "object".to_string();
    }
    if let Some(spec) = types.get(&ty.name) {
        return spec.split(':').next().unwrap_or("string").to_string();
    }
    match ty.name.as_str() {
        "String" | "str" | "char" | "DateTime" | "NaiveDateTime" | "NaiveDate" | "NaiveTime"
        | "Uuid" => "string".to_string(),
        "bool" => "boolean".to_string(),
        "i8" | "i16" | "i32" | "u8" | "u16" | "u32" | "isize" | "usize" => "int32".to_string(),
        "i64" | "u64" | "i128" | "u128" => "int64".to_string(),
        "f32" => "float".to_string(),
        "f64" => "double".to_string(),
        _ => match doc.schemas.get(&ty.name) {
            Some(schema) if schema.is_enum() => "string".to_string(),
            Some(_) => "object".to_string(),
            None => type_display(ty),
        },
    }
}

/// Example cell value: `@example` if present, otherwise the default value for the type
/// (integers `0`, strings empty, objects/arrays empty — same as smart-doc)
fn example_value(field: &Field, doc: &ApiDoc, mock: &MockGenerator) -> String {
    if let Some(example) = &field.example {
        return strip_quotes(example);
    }
    match mock.mock_type(&field.ty, &doc.schemas, 0) {
        Value::String(s) => s,
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn strip_quotes(s: &str) -> String {
    s.trim_matches('"').to_string()
}

/// Human-readable form of a type reference, e.g. `Option<Vec<User>>`
pub(crate) fn type_display(ty: &TypeRef) -> String {
    if ty.generics.is_empty() {
        ty.name.clone()
    } else {
        let generics = ty
            .generics
            .iter()
            .map(type_display)
            .collect::<Vec<_>>()
            .join(", ");
        format!("{}<{}>", ty.name, generics)
    }
}

fn escape_cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', "<br>")
}

#[cfg(test)]
mod tests {
    use smart_doc_core::model::{Api, ApiDoc, ApiResponse, Field, HttpMethod, Schema, TypeRef};

    use super::*;

    fn field(name: &str, ty: TypeRef, required: bool, description: &str) -> Field {
        Field {
            name: name.to_string(),
            ty,
            required,
            description: description.to_string(),
            ..Default::default()
        }
    }

    fn sample_doc() -> ApiDoc {
        ApiDoc {
            project_name: "demo".to_string(),
            apis: vec![Api {
                name: "get_user".to_string(),
                group: "user".to_string(),
                method: HttpMethod::Get,
                path: "/users/{id}".to_string(),
                description: "Get user\n\nReturns a single user.".to_string(),
                path_variables: vec![Field {
                    name: "id".to_string(),
                    ty: TypeRef::new("String"),
                    required: true,
                    description: "User ID".to_string(),
                    example: Some("1".to_string()),
                    ..Default::default()
                }],
                query_params: vec![field("verbose", TypeRef::new("bool"), false, "Include details")],
                request_body: Some(Schema {
                    name: "CreateUserRequest".to_string(),
                    fields: vec![
                        field("user_name", TypeRef::new("String"), true, "Username"),
                        field("email", TypeRef::option(TypeRef::new("String")), false, "Email"),
                    ],
                    ..Default::default()
                }),
                responses: vec![ApiResponse {
                    status: 200,
                    description: "OK".to_string(),
                    body: Some(Schema {
                        name: "User".to_string(),
                        fields: vec![field("id", TypeRef::new("i64"), true, "User ID")],
                        ..Default::default()
                    }),
                }],
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn renders_smart_doc_style_sections() {
        let md = generate(&sample_doc(), &Config::default());
        assert!(md.starts_with("# demo\n"));
        // First description line is the heading; the rest goes into Description
        assert!(md.contains("## Get user\n"));
        assert!(md.contains("**URL:** http://localhost:8080/users/{id}"));
        assert!(md.contains("**Type:** GET"));
        assert!(md.contains("**Content-Type:** application/json"));
        assert!(md.contains("**Description:** Returns a single user."));

        assert!(md.contains("**Path-parameters:**"));
        assert!(md.contains("| Parameter | Type | Required | Description | Since | Example |"));
        assert!(md.contains("|id|string|true|User ID|-|1|"));

        assert!(md.contains("**Query-parameters:**"));
        assert!(md.contains("|verbose|boolean|false|Include details|-|false|"));

        // Body parameters: Option wrapper stripped, type names use smart-doc style
        assert!(md.contains("**Body-parameters:**"));
        assert!(md.contains("|user_name|string|true|Username|-||"));
        assert!(md.contains("|email|string|false|Email|-||"));

        assert!(md.contains("**Request-example:**"));
        assert!(md.contains(
            "curl -X GET -H \"Content-Type: application/json\" -i 'http://localhost:8080/users/1?verbose=false'"
        ));

        assert!(md.contains("**Response-fields:**"));
        assert!(md.contains("| Field | Type | Description | Since | Example |"));
        assert!(md.contains("|id|int64|User ID|-|0|"));
        assert!(md.contains("**Response-example:**"));
        assert!(md.contains("\"id\": 0"));
    }

    #[test]
    fn post_with_body_builds_curl_data() {
        let doc = sample_doc();
        let mut api = doc.apis[0].clone();
        api.method = HttpMethod::Post;
        api.path = "/users".to_string();
        api.path_variables.clear();
        api.query_params.clear();
        let md_doc = ApiDoc { apis: vec![api], ..doc };
        let md = generate(&md_doc, &Config::default());
        // Request body is pretty-printed JSON, like smart-doc
        assert!(md.contains(
            "curl -X POST -H \"Content-Type: application/json\" -i 'http://localhost:8080/users' --data '{\n"
        ));
        assert!(md.contains("  \"user_name\": \"\""));
    }

    #[test]
    fn nested_fields_use_tree_prefix() {
        let mut doc = sample_doc();
        doc.schemas.insert(
            "RolePage".to_string(),
            Schema {
                name: "RolePage".to_string(),
                fields: vec![
                    field("role_id", TypeRef::new("i32"), false, "Role ID"),
                    field("role_name", TypeRef::new("String"), false, ""),
                ],
                ..Default::default()
            },
        );
        doc.schemas.insert(
            "PageData".to_string(),
            Schema {
                name: "PageData".to_string(),
                fields: vec![field("total", TypeRef::new("i64"), false, "Total count")],
                ..Default::default()
            },
        );
        let api = doc.apis[0].clone();
        let body = Schema {
            name: "QueryRequest".to_string(),
            fields: vec![
                field("page", TypeRef::new("RolePage"), false, ""),
                field("data1", TypeRef::vec(TypeRef::new("PageData")), false, ""),
            ],
            ..Default::default()
        };
        let api = Api { request_body: Some(body), ..api };
        let md = generate(&ApiDoc { apis: vec![api], ..doc }, &Config::default());
        // Parent rows
        assert!(md.contains("|page|object|false|No comments found.|-||"));
        assert!(md.contains("|data1|array|false|No comments found.|-||"));
        // Nested rows: 5 &nbsp; + └─ prefix, missing comments replaced
        assert!(md.contains("|&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;└─role_id|int32|false|Role ID|-|0|"));
        assert!(md.contains(
            "|&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;└─role_name|string|false|No comments found.|-||"
        ));
        assert!(md.contains("|&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;└─total|int64|false|Total count|-|0|"));
    }

    #[test]
    fn deprecated_endpoint_uses_strikethrough_and_single_group_omits_heading() {
        let mut doc = sample_doc();
        doc.apis[0].deprecated = true;
        let md = generate(&doc, &Config::default());
        // Only one group -> no group heading, like smart-doc's default group handling
        assert!(!md.contains("# user\n"));
        assert!(md.contains("## ~~Get user~~"));
    }

    #[test]
    fn circular_reference_is_not_expanded_repeatedly() {
        let doc = ApiDoc {
            schemas: std::collections::BTreeMap::from([(
                "Category".to_string(),
                Schema {
                    name: "Category".to_string(),
                    fields: vec![
                        field("id", TypeRef::new("i64"), true, "Category ID"),
                        field("children", TypeRef::vec(TypeRef::new("Category")), true, "Child categories"),
                    ],
                    ..Default::default()
                },
            )]),
            apis: vec![Api {
                name: "tree".to_string(),
                method: HttpMethod::Get,
                path: "/categories".to_string(),
                responses: vec![ApiResponse {
                    status: 200,
                    description: "OK".to_string(),
                    body: doc_schema_category(),
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let md = generate(&doc, &Config::default());
        // `children` is expanded one level, then the self-reference stops
        assert_eq!(md.matches("└─id").count(), 1);
        assert_eq!(md.matches("└─children").count(), 1);
    }

    fn doc_schema_category() -> Option<Schema> {
        Some(Schema {
            name: "Category".to_string(),
            fields: vec![
                field("id", TypeRef::new("i64"), true, "Category ID"),
                field("children", TypeRef::vec(TypeRef::new("Category")), true, "Child categories"),
            ],
            ..Default::default()
        })
    }

    #[test]
    fn multiple_groups_emit_group_headings() {
        let mut doc = sample_doc();
        let mut other = doc.apis[0].clone();
        other.group = "order".to_string();
        other.path = "/orders".to_string();
        other.description = "List orders".to_string();
        other.path_variables.clear();
        other.query_params.clear();
        other.request_body = None;
        other.responses.clear();
        doc.apis.push(other);
        let md = generate(&doc, &Config::default());
        assert!(md.contains("# order\n"));
        assert!(md.contains("# user\n"));
        assert!(md.contains("## List orders\n"));
    }
}
