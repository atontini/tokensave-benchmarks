//! Regression tests for the members of a Java enum: fields, constructors,
//! methods and nested types declared after its constants.

use std::fs;

use tempfile::TempDir;
use tokensave_core::extraction::{JavaExtractor, LanguageExtractor};
use tokensave_core::tokensave::TokenSave;
use tokensave_core::types::{EdgeKind, NodeKind};

const PLANET_SRC: &str = r#"package probe;

interface Sized { double radius(); }

class Units {
    static double km(double value) { return value; }
}

enum Planet implements Sized {
    MERCURY(2439.7),
    EARTH(6371.0);

    private final double radius;

    Planet(double radius) {
        this.radius = radius;
    }

    @Override
    public double radius() {
        return Units.km(radius);
    }

    static class Catalog {
        Planet first() { return MERCURY; }
    }
}

class Outer {
    enum Nested { A; void run() { Units.km(1.0); } }
}
"#;

#[test]
fn enum_members_are_extracted_under_the_enum() {
    let result = JavaExtractor.extract("src/probe/Planet.java", PLANET_SRC);
    let find = |kind: NodeKind, qualified: &str| {
        result
            .nodes
            .iter()
            .find(|node| node.kind == kind && node.qualified_name.ends_with(qualified))
            .unwrap_or_else(|| {
                panic!(
                    "{kind:?} {qualified} not found in {:?}",
                    result
                        .nodes
                        .iter()
                        .map(|node| (&node.kind, &node.qualified_name))
                        .collect::<Vec<_>>()
                )
            })
    };
    let planet = find(NodeKind::Enum, "::Planet");
    let members = [
        find(NodeKind::EnumVariant, "::Planet::EARTH"),
        find(NodeKind::Field, "::Planet::radius"),
        find(NodeKind::Constructor, "::Planet::Planet"),
        find(NodeKind::Method, "::Planet::radius"),
        find(NodeKind::InnerClass, "::Planet::Catalog"),
    ];
    for member in members {
        assert!(
            result
                .edges
                .iter()
                .any(|edge| edge.kind == EdgeKind::Contains
                    && edge.source == planet.id
                    && edge.target == member.id),
            "{} is not contained in the enum",
            member.qualified_name
        );
    }
    find(NodeKind::Method, "::Outer::Nested::run");
    assert!(
        result
            .unresolved_refs
            .iter()
            .any(|reference| reference.reference_kind == EdgeKind::Implements
                && reference.from_node_id == planet.id
                && reference.reference_name == "Sized"),
        "the enum's `implements` clause is not recorded"
    );
}

#[tokio::test]
async fn calls_from_enum_methods_resolve() {
    let dir = TempDir::new().expect("create temp dir");
    let path = dir.path().join("src/probe/Planet.java");
    fs::create_dir_all(path.parent().expect("parent")).expect("create dirs");
    fs::write(&path, PLANET_SRC).expect("write fixture");
    let ts = TokenSave::init(dir.path()).await.expect("init");
    ts.sync().await.expect("sync");

    let nodes = ts.get_all_nodes().await.expect("nodes");
    let km = nodes
        .iter()
        .find(|node| node.qualified_name.ends_with("::Units::km"))
        .expect("Units.km");
    let mut callers: Vec<String> = ts
        .get_callers(&km.id, 1)
        .await
        .expect("callers")
        .into_iter()
        .map(|(node, _)| node.qualified_name)
        .collect();
    callers.sort();
    assert_eq!(
        callers,
        vec![
            "src/probe/Planet.java::Outer::Nested::run".to_string(),
            "src/probe/Planet.java::Planet::radius".to_string(),
        ]
    );
}
