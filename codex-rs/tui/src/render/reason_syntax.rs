use std::sync::OnceLock;
use syntect::parsing::SyntaxDefinition;
use syntect::parsing::SyntaxSet;
use syntect::parsing::SyntaxSetBuilder;

static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();

const REASON_GRAMMAR: &str = include_str!("syntaxes/Reason.sublime-syntax");

pub(super) fn syntax_set() -> &'static SyntaxSet {
    SYNTAX_SET.get_or_init(|| {
        let reason = match SyntaxDefinition::load_from_str(
            REASON_GRAMMAR,
            /*lines_include_newline*/ true,
            /*fallback_name*/ Some("Reason"),
        ) {
            Ok(reason) => reason,
            Err(err) => panic!("bundled Reason syntax definition must parse: {err}"),
        };
        let mut builder = SyntaxSetBuilder::new();
        builder.add(reason);
        builder.build()
    })
}
