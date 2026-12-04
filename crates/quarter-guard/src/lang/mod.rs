//! Per-language rule detection (C1 to C7). C0 and suppression live in `suppress`. The two
//! front ends (Python, and JavaScript with TypeScript) share the Finding type and the name
//! rules, but each walks its own grammar.
pub mod js;
pub mod python;

use crate::finding::{Finding, Rule, Source};
use crate::names::Extra;
use crate::walk::Lang;

/// What a detector carries around: the source, the printed path, and the extra amount names.
pub struct Ctx<'a> {
    pub src: &'a Source,
    pub path: &'a str,
    pub extra: &'a Extra,
    pub findings: Vec<Finding>,
}

impl<'a> Ctx<'a> {
    fn push(&mut self, rule: Rule, node: tree_sitter::Node) {
        let pos = node.start_position();
        self.findings.push(Finding {
            rule,
            path: self.path.to_string(),
            line: pos.row + 1,
            column: self.src.char_column(node.start_byte()),
            match_line: self.src.line(pos.row).to_string(),
        });
    }

    fn text(&self, node: tree_sitter::Node) -> &'a str {
        node.utf8_text(self.src.text.as_bytes()).unwrap_or("")
    }
}

/// Visit every node in preorder.
fn each<'tree>(root: tree_sitter::Node<'tree>, mut f: impl FnMut(tree_sitter::Node<'tree>)) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        f(node);
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            stack.push(child);
        }
    }
}

/// Strip wrapping parentheses (one or more layers).
fn unwrap_parens<'tree>(
    mut node: tree_sitter::Node<'tree>,
    kind: &str,
) -> tree_sitter::Node<'tree> {
    while node.kind() == kind {
        if let Some(inner) = node.named_child(0) {
            node = inner;
        } else {
            break;
        }
    }
    node
}

pub fn detect(lang: Lang, src: &Source, path: &str, extra: &Extra) -> Vec<Finding> {
    let language: tree_sitter::Language = match lang {
        Lang::Python => tree_sitter_python::LANGUAGE.into(),
        Lang::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
        Lang::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        Lang::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
    };
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&language).expect("load grammar");
    let Some(tree) = parser.parse(&src.text, None) else {
        return Vec::new();
    };
    let root = tree.root_node();

    let mut ctx = Ctx {
        src,
        path,
        extra,
        findings: Vec::new(),
    };
    match lang {
        Lang::Python => python::detect(&mut ctx, root),
        _ => js::detect(&mut ctx, root),
    }

    // C0 and suppression are language-shared.
    let (mut c0, supp) = crate::suppress::scan(root, src, path);
    ctx.findings.retain(|f| !supp.is_suppressed(f.line, f.rule));
    ctx.findings.append(&mut c0);
    ctx.findings
}
