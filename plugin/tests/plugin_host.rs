//! Loads the built `harper_es.wasm` through `harper-plugin-host`, the way `harper-ls` does.
//! After `plugin/tests/plugin_host.rs` of sk-spell/harper-sk (Apache-2.0).
//!
//! Build it first: `just build-wasm`. Without the module these tests do nothing locally and
//! fail in CI, where it must exist.

use std::path::PathBuf;
use std::time::Instant;

use harper_plugin_api::{LintRequest, PluginLint, PluginSuggestion, Region};
use harper_plugin_host::{LoadedPlugin, PluginHost};

fn wasm_path() -> PathBuf {
    std::env::var_os("HARPER_ES_WASM")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("target/wasm32-unknown-unknown/release/harper_es.wasm")
        })
}

fn load() -> Option<LoadedPlugin> {
    let path = wasm_path();
    if !path.exists() {
        assert!(
            std::env::var_os("CI").is_none(),
            "{} must exist in CI",
            path.display()
        );
        eprintln!(
            "skipping: {} does not exist (run `just build-wasm`)",
            path.display()
        );
        return None;
    }

    let host = PluginHost::new().unwrap();
    let cache = std::env::temp_dir().join("harper-es-test-cache");
    let t = Instant::now();
    let plugin = host.load_file_cached(&path, &cache).unwrap();
    eprintln!("load (compile + instantiate): {:?}", t.elapsed());
    Some(plugin)
}

fn lint(plugin: &LoadedPlugin, text: &str) -> Vec<PluginLint> {
    plugin.lint(&LintRequest::plain(text)).unwrap()
}

fn first_replacement(lint: &PluginLint) -> Option<&str> {
    lint.suggestions.iter().find_map(|s| match s {
        PluginSuggestion::ReplaceWith(w) => Some(w.as_str()),
        _ => None,
    })
}

#[test]
fn reports_what_it_is() {
    let Some(plugin) = load() else { return };
    let info = plugin.info();
    assert_eq!(info.id, "es");
    assert_eq!(info.name, "Español");
    assert_eq!(info.abi, 1);
    let descriptions = plugin.lint_descriptions().unwrap();
    let config = plugin.default_config().unwrap();
    for rule in ["SpanishSpellCheck", "SpanishHaber", "ContraMas"] {
        assert!(descriptions.contains_key(rule), "{rule}");
        assert!(config.contains_key(rule), "{rule}");
    }
}

#[test]
fn finds_a_misspelling_and_suggests_the_fix() {
    let Some(plugin) = load() else { return };
    let t = Instant::now();
    let lints = lint(&plugin, "Escucho una cancion vieja.");
    eprintln!("first lint: {:?}", t.elapsed());

    let spell = lints
        .iter()
        .find(|l| l.rule == "SpanishSpellCheck")
        .expect("a spelling lint");
    assert_eq!(spell.span, (12, 19));
    assert_eq!(first_replacement(spell), Some("canción"), "{spell:?}");

    let t = Instant::now();
    lint(&plugin, "Otra frase sin faltas.");
    eprintln!("second lint: {:?}", t.elapsed());
}

#[test]
fn correct_spanish_is_clean() {
    let Some(plugin) = load() else { return };
    // `Permítame` and `bellísimo` are in no word list: they are built from other words.
    let lints = lint(
        &plugin,
        "Permítame decírselo, Sr. Pérez: ¡es bellísimo! ¿Volverá a EE. UU. el lunes 3 de mayo?",
    );
    assert!(lints.is_empty(), "{lints:?}");
}

#[test]
fn grammar_rules_run() {
    let Some(plugin) = load() else { return };
    for (text, rule) in [
        ("Hubieron muchos problemas.", "SpanishHaber"),
        ("Vinieron padres y hijos.", "SpanishConjunction"),
        ("Contra más come, más quiere.", "ContraMas"),
    ] {
        let lints = lint(&plugin, text);
        assert!(lints.iter().any(|l| l.rule == rule), "{text}: {lints:?}");
    }
}

#[test]
fn regions_report_spans_in_the_whole_text() {
    let Some(plugin) = load() else { return };
    let text = "```\ncode\n```\nUna cancion vieja.";
    let start = text.chars().position(|c| c == 'U').unwrap();
    let mut request = LintRequest::plain(text);
    request.regions = Some(vec![Region {
        start,
        end: text.chars().count(),
        format: "plain".into(),
    }]);
    let lints = plugin.lint(&request).unwrap();
    let spell = lints
        .iter()
        .find(|l| l.rule == "SpanishSpellCheck")
        .expect("a spelling lint");
    assert_eq!(spell.span, (start + 4, start + 11));
}

#[test]
fn detects_spanish_and_not_its_neighbours() {
    let Some(plugin) = load() else { return };
    let spanish = plugin
        .detect("No es que siempre tengamos razón, pero ocurre con mucha frecuencia.")
        .unwrap();
    assert!(spanish.is_some_and(|c| c > 0.5), "{spanish:?}");
    for other in [
        "I am happy in the house. You are tired at school. He is at work.",
        "Não é que tenhamos sempre razão, mas acontece com muita frequência.",
    ] {
        assert_eq!(plugin.detect(other).unwrap(), None, "{other}");
    }
}
