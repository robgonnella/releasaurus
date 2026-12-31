//! Tests for release data retrieval.
//!
//! Tests for:
//! - get_current_releases method
//! - get_next_releases method
//! - Filtering by package name

use super::common::*;
use crate::result::Error;
use releasaurus_config::package::PackageConfigBuilder;
use releasaurus_forge::{request::ReleaseResponse, traits::MockForge};
use releasaurus_types::{ForgeCommitBuilder, Tag};

#[tokio::test]
async fn get_current_releases_retrieves_release_data() {
    // Set up mock forge expectations FIRST
    let mut mock_forge = MockForge::new();

    mock_forge
        .expect_get_latest_tags_for_prefix()
        .returning(|_, _, _, _| {
            Ok(vec![Tag {
                name: "v1.0.0".to_string(),
                ..Default::default()
            }])
        });

    mock_forge
        .expect_get_release()
        .times(1)
        .withf(|tag| tag == "v1.0.0")
        .returning(|_| {
            Ok(Some(ReleaseResponse {
                tag: "v1.0.0".to_string(),
                sha: "abc123".to_string(),
                notes: "Release notes".to_string(),
            }))
        });

    let orchestrator = create_test_orchestrator(mock_forge);

    let releases = orchestrator.get_current_releases(None).await.unwrap();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].tag, "v1.0.0");
}

#[tokio::test]
async fn get_current_releases_omits_a_package_whose_tag_has_no_release() {
    let mut mock_forge = MockForge::new();

    mock_forge.expect_get_latest_tags_for_prefix().returning(
        |prefix, _, _, _| {
            Ok(vec![Tag {
                name: format!("{prefix}1.0.0"),
                ..Default::default()
            }])
        },
    );

    mock_forge.expect_get_release().returning(|tag| {
        Ok((tag == "pkg-b-v1.0.0").then(|| ReleaseResponse {
            tag: tag.to_string(),
            ..Default::default()
        }))
    });

    let orchestrator = create_test_orchestrator_with_config(
        mock_forge,
        vec![
            PackageConfigBuilder::default()
                .name("pkg-a")
                .path("packages/pkg-a")
                .tag_prefix("pkg-a-v")
                .build()
                .unwrap(),
            PackageConfigBuilder::default()
                .name("pkg-b")
                .path("packages/pkg-b")
                .tag_prefix("pkg-b-v")
                .build()
                .unwrap(),
        ],
        None,
    );

    let releases = orchestrator.get_current_releases(None).await.unwrap();

    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].name, "pkg-b");
}

#[tokio::test]
async fn get_release_errors_when_the_tag_has_no_release() {
    let mut mock_forge = MockForge::new();
    mock_forge.expect_get_release().returning(|_| Ok(None));

    let orchestrator = create_test_orchestrator(mock_forge);

    let result = orchestrator.get_release("v1.0.0").await;

    assert!(matches!(result, Err(Error::Other(_))));
}

#[tokio::test]
async fn get_next_releases_filters_by_package_name() {
    // Set up mock forge expectations FIRST
    let mut mock_forge = MockForge::new();

    mock_forge
        .expect_get_latest_tags_for_prefix()
        .returning(|_, _, _, _| Ok(vec![]));

    mock_forge.expect_get_commits().returning(|_, _| {
        Ok(vec![
            ForgeCommitBuilder::default()
                .id("commit1")
                .short_id("c1")
                .message("feat: new feature")
                .timestamp(1000)
                .files(vec![
                    "packages/pkg-a/src/main.rs".to_string(),
                    "packages/pkg-b/src/main.rs".to_string(),
                ])
                .build()
                .unwrap(),
        ])
    });

    // Create orchestrator with two packages
    let orchestrator = create_test_orchestrator_with_config(
        mock_forge,
        vec![
            PackageConfigBuilder::default()
                .name("pkg-a")
                .path("packages/pkg-a")
                .build()
                .unwrap(),
            PackageConfigBuilder::default()
                .name("pkg-b")
                .path("packages/pkg-b")
                .build()
                .unwrap(),
        ],
        None,
    );

    // Filter by pkg-a only
    let releases = orchestrator.get_next_releases(Some("pkg-a")).await.unwrap();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].name, "pkg-a");
}
