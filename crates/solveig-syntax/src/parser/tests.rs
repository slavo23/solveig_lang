use super::*;

use std::fs;
use std::path::{Path, PathBuf};

fn parse_test_events(source: &str) -> (Vec<PosToken>, Vec<Event>) {
    let parsed = parse_source_events(FileId(0), source).expect("test source should lex");
    (parsed.tokens, parsed.events)
}

fn event_balance(events: &[Event]) -> isize {
    events.iter().fold(0isize, |depth, event| match event {
        Event::StartNode(_) => depth + 1,
        Event::FinishNode => depth - 1,
        Event::Token(_) | Event::Error(_) => depth,
    })
}

fn error_event_is_inside_error_node(events: &[Event]) -> bool {
    let mut stack = Vec::new();

    for event in events {
        match event {
            Event::StartNode(kind) => stack.push(*kind),
            Event::FinishNode => {
                stack.pop();
            }
            Event::Error(diagnostic) if diagnostic.code == "PAR0001" => {
                return stack.last().copied() == Some(SyntaxKind::Error);
            }
            Event::Token(_) | Event::Error(_) => {}
        }
    }

    false
}

#[test]
fn parser_emits_balanced_events_over_full_token_stream() {
    let source = "main : Task ()\nmain = do\n    printLine \"ok\"\n";
    let (tokens, events) = parse_test_events(source);

    assert_eq!(event_balance(&events), 0);
    assert!(matches!(
        events.first(),
        Some(Event::StartNode(SyntaxKind::Module))
    ));
    assert!(matches!(events.last(), Some(Event::FinishNode)));
    assert!(events.contains(&Event::StartNode(SyntaxKind::Signature)));
    assert!(events.contains(&Event::StartNode(SyntaxKind::FunctionDef)));
    assert!(events.contains(&Event::StartNode(SyntaxKind::DoExpr)));

    let token_events = events
        .iter()
        .filter_map(|event| match event {
            Event::Token(index) => Some(*index),
            Event::StartNode(_) | Event::FinishNode | Event::Error(_) => None,
        })
        .collect::<Vec<_>>();
    let all_token_indices = (0..tokens.len()).collect::<Vec<_>>();
    assert_eq!(token_events, all_token_indices);
}

#[test]
fn parser_emits_error_event_and_node_during_recovery() {
    let (_, events) = parse_test_events("bad :\nmain = ()\n");

    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Error(diagnostic)
            if diagnostic.code == "PAR0001"))
    );
    assert!(events.contains(&Event::StartNode(SyntaxKind::Error)));
    assert!(error_event_is_inside_error_node(&events));
}

#[test]
fn syntax_nesting_limit_accepts_the_documented_boundary() {
    let source = nested_expression_source(MAX_SYNTAX_NESTING - 1);
    let (tree, diagnostics) =
        parse_cst(FileId(0), &source).expect("boundary nesting fixture should lex");

    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_eq!(tree.reconstruct_text(&source), source);
}

#[test]
fn syntax_nesting_limit_rejects_all_recursive_source_categories() {
    let nested = |prefix: &str, atom: &str, suffix: &str| {
        format!(
            "{prefix}{}{atom}{}{suffix}",
            "(".repeat(MAX_SYNTAX_NESTING),
            ")".repeat(MAX_SYNTAX_NESTING)
        )
    };
    let sources = [
        ("expression", nested("main = ", "1", "\n")),
        ("type", nested("main : ", "Int", "\nmain = 1\n")),
        ("pattern", nested("main ", "value", " = value\n")),
    ];

    for (category, source) in sources {
        let (tree, diagnostics) =
            parse_cst(FileId(0), &source).expect("over-limit nesting fixture should lex");

        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "PAR0001" && diagnostic.labels.iter().any(|label| {
                    label.message
                        == format!(
                            "syntax nesting exceeds the supported maximum of {MAX_SYNTAX_NESTING}"
                        )
                })
            }),
            "{category} did not report the nesting limit: {diagnostics:#?}"
        );
        assert_eq!(tree.reconstruct_text(&source), source);
    }
}

#[test]
fn twenty_thousand_parentheses_return_a_bounded_diagnostic() {
    let source = nested_expression_source(20_000);
    let (tree, diagnostics) =
        parse_cst(FileId(0), &source).expect("adversarial nesting fixture should lex");

    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].code, "PAR0001");
    assert_eq!(
        diagnostics[0].labels[0].message,
        format!("syntax nesting exceeds the supported maximum of {MAX_SYNTAX_NESTING}")
    );
    assert_eq!(tree.reconstruct_text(&source), source);
}

fn nested_expression_source(parentheses: usize) -> String {
    format!(
        "main = {}1{}\n",
        "(".repeat(parentheses),
        ")".repeat(parentheses)
    )
}

#[test]
fn module_header_groups_retain_flexible_source_order() {
    let source = "import alpha\n\
                  export (main)\n\
                  import beta\n\
                  private (helper)\n\
                  reexport gamma(*)\n\
                  main = 0\n\
                  helper = 1\n";
    let (tree, diagnostics) = parse_cst(FileId(0), source).expect("header fixture should lex");

    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    assert_eq!(tree.reconstruct_text(source), source);
    let mut header_kinds = Vec::new();
    for child in tree.children(tree.root()) {
        let crate::cst::NodeOrToken::Node(child) = child else {
            continue;
        };
        if matches!(
            tree.node(*child).kind(),
            SyntaxKind::ImportList | SyntaxKind::ModuleDirectiveList
        ) {
            header_kinds.extend(
                tree.children(*child)
                    .iter()
                    .filter_map(|child| match child {
                        crate::cst::NodeOrToken::Node(child) => Some(tree.node(*child).kind()),
                        crate::cst::NodeOrToken::Token(_) => None,
                    }),
            );
        } else if matches!(
            tree.node(*child).kind(),
            SyntaxKind::ImportDecl
                | SyntaxKind::ExportDecl
                | SyntaxKind::PrivateDecl
                | SyntaxKind::ReexportDecl
        ) {
            header_kinds.push(tree.node(*child).kind());
        }
    }
    assert_eq!(
        header_kinds,
        vec![
            SyntaxKind::ImportDecl,
            SyntaxKind::ExportDecl,
            SyntaxKind::ImportDecl,
            SyntaxKind::PrivateDecl,
            SyntaxKind::ReexportDecl,
        ]
    );
}

#[test]
fn module_header_item_after_a_declaration_is_a_precise_error() {
    let source = "main = 0\nexport (main)\nhelper = 1\n";
    let (tree, diagnostics) = parse_cst(FileId(0), source).expect("late header fixture should lex");

    assert_eq!(tree.reconstruct_text(source), source);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
    assert_eq!(diagnostics[0].code, "PAR0001");
    assert_eq!(
        diagnostics[0].labels[0].message,
        "module header items must appear before the first declaration"
    );
}

#[test]
fn parser_events_cover_every_token_for_repository_sources() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("syntax crate should live under crates/");
    let mut files = Vec::new();
    collect_solveig_sources(repo, &mut files);
    files.sort();

    for path in files {
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
        let parsed = parse_source_events(FileId(0), &source)
            .unwrap_or_else(|err| panic!("failed to parse events for {}: {err:?}", path.display()));
        let token_events = parsed
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Token(index) => Some(*index),
                Event::StartNode(_) | Event::FinishNode | Event::Error(_) => None,
            })
            .collect::<Vec<_>>();
        let all_token_indices = (0..parsed.tokens.len()).collect::<Vec<_>>();

        assert_eq!(
            token_events,
            all_token_indices,
            "parser event stream skipped or duplicated tokens for {}",
            path.display()
        );
    }
}

fn collect_solveig_sources(root: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(root).unwrap_or_else(|err| {
        panic!("failed to read directory {}: {err}", root.display());
    }) {
        let entry = entry.expect("directory entry should be readable");
        let path = entry.path();
        let file_name = path.file_name().and_then(|name| name.to_str());

        if matches!(file_name, Some(".git" | "target")) {
            continue;
        }

        if path.is_dir() {
            collect_solveig_sources(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "sv") {
            files.push(path);
        }
    }
}
