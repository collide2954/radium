use super::{
    Part, Version, civil_date, part_named, released_changelog, with_workspace_version,
    workspace_version,
};

const MANIFEST: &str = "[workspace]\nmembers = [\"crates/*\"]\n\n[workspace.package]\nedition = \"2024\"\nversion = \"0.1.9\"\n\n[workspace.dependencies]\nversion = \"9.9.9\"\n";

#[test]
fn bumps_each_part() {
    let version = Version {
        major: 1,
        minor: 2,
        patch: 3,
    };
    assert_eq!(version.bumped(Part::Patch).to_string(), "1.2.4");
    assert_eq!(version.bumped(Part::Minor).to_string(), "1.3.0");
    assert_eq!(version.bumped(Part::Major).to_string(), "2.0.0");
}

#[test]
fn reads_versions_and_parts() {
    assert_eq!(
        Version::parse("0.10.2"),
        Some(Version {
            major: 0,
            minor: 10,
            patch: 2
        })
    );
    assert_eq!(Version::parse("0.1"), None);
    assert_eq!(Version::parse("0.1.x"), None);
    assert_eq!(Version::parse("0.1.2.3"), None);
    assert_eq!(part_named("patch"), Some(Part::Patch));
    assert_eq!(part_named("minor"), Some(Part::Minor));
    assert_eq!(part_named("major"), Some(Part::Major));
    assert_eq!(part_named("micro"), None);
}

#[test]
fn reads_and_sets_the_workspace_version() {
    assert_eq!(
        workspace_version(MANIFEST),
        Ok(Version {
            major: 0,
            minor: 1,
            patch: 9
        })
    );
    let changed = with_workspace_version(
        MANIFEST,
        Version {
            major: 0,
            minor: 1,
            patch: 10,
        },
    );
    assert_eq!(changed, Ok(MANIFEST.replace("0.1.9", "0.1.10")));
    assert!(workspace_version("[workspace]\nversion = \"1.0.0\"\n").is_err());
    assert!(workspace_version("[workspace.package]\nversion = \"one\"\n").is_err());
    assert!(
        with_workspace_version(
            "[workspace]\n",
            Version {
                major: 1,
                minor: 0,
                patch: 0
            }
        )
        .is_err()
    );
}

#[test]
fn moves_the_unreleased_changes_to_a_version() {
    let changelog =
        "# Changelog\n\n## [Unreleased]\n\n### Added\n\n- A thing.\n\n## [0.1.0] - 2026-01-01\n";
    let version = Version {
        major: 0,
        minor: 1,
        patch: 1,
    };
    assert_eq!(
        released_changelog(changelog, version, "2026-12-03"),
        Ok("# Changelog\n\n## [Unreleased]\n\n## [0.1.1] - 2026-12-03\n\n### Added\n\n- A thing.\n\n## [0.1.0] - 2026-01-01\n".to_owned())
    );
}

#[test]
fn refuses_a_changelog_without_changes() {
    let version = Version {
        major: 0,
        minor: 1,
        patch: 1,
    };
    let empty = "# Changelog\n\n## [Unreleased]\n\n## [0.1.0] - 2026-01-01\n\n- Old.\n";
    assert!(released_changelog(empty, version, "2026-12-03").is_err());
    assert!(released_changelog("# Changelog\n", version, "2026-12-03").is_err());
}

#[test]
fn writes_civil_dates() {
    assert_eq!(civil_date(0), "1970-01-01");
    assert_eq!(civil_date(11_016), "2000-02-29");
    assert_eq!(civil_date(20_790), "2026-12-03");
    assert_eq!(civil_date(20_818), "2026-12-31");
}
