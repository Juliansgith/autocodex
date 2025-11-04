use codex_file_search::{run, FileMatch, FileSearchResults};
use std::fs;
use std::num::NonZero;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tempfile::TempDir;

#[test]
fn test_basic_file_search() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let result = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should find test.txt
    assert!(result.total_match_count >= 1);
    assert!(result
        .matches
        .iter()
        .any(|m| m.path.contains("test.txt")));
}

#[test]
fn test_fuzzy_matching() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    // Fuzzy match: "txt" should match "test.txt", "file.txt", etc.
    let result = run(
        "txt",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    assert!(result.total_match_count >= 2);
    assert!(result.matches.iter().any(|m| m.path.contains(".txt")));
}

#[test]
fn test_limit_results() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let limit = NonZero::new(2).unwrap();
    let result = run(
        "file",
        limit,
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should not exceed the limit
    assert!(result.matches.len() <= limit.get());
}

#[test]
fn test_no_matches() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let result = run(
        "nonexistentpattern12345",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    assert_eq!(result.total_match_count, 0);
    assert_eq!(result.matches.len(), 0);
}

#[test]
fn test_cancel_flag() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let cancel_flag = Arc::new(AtomicBool::new(true)); // Already cancelled

    let result = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        cancel_flag,
        false,
        true,
    )
    .unwrap();

    // Should return empty results when cancelled
    assert_eq!(result.total_match_count, 0);
    assert_eq!(result.matches.len(), 0);
}

#[test]
fn test_compute_indices() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let result = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        true, // compute_indices = true
        true,
    )
    .unwrap();

    if let Some(file_match) = result.matches.first() {
        // Indices should be present when compute_indices is true
        assert!(file_match.indices.is_some());
        if let Some(ref indices) = file_match.indices {
            // Indices should be sorted and unique
            let mut sorted_indices = indices.clone();
            sorted_indices.sort_unstable();
            sorted_indices.dedup();
            assert_eq!(*indices, sorted_indices);
        }
    }
}

#[test]
fn test_no_indices_when_disabled() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let result = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false, // compute_indices = false
        true,
    )
    .unwrap();

    // All matches should have None for indices
    for file_match in &result.matches {
        assert!(file_match.indices.is_none());
    }
}

#[test]
fn test_exclude_patterns() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    // Exclude all .txt files
    let result = run(
        "file",
        NonZero::new(10).unwrap(),
        search_dir,
        vec!["*.txt".to_string()],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should not find any .txt files
    for file_match in &result.matches {
        assert!(!file_match.path.ends_with(".txt"));
    }
}

#[test]
fn test_multiple_exclude_patterns() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    // Exclude multiple patterns
    let result = run(
        "",
        NonZero::new(100).unwrap(),
        search_dir,
        vec!["*.txt".to_string(), "*.md".to_string()],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should not find any .txt or .md files
    for file_match in &result.matches {
        assert!(!file_match.path.ends_with(".txt"));
        assert!(!file_match.path.ends_with(".md"));
    }
}

#[test]
fn test_nested_directories() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    // Create nested directory structure
    fs::create_dir_all(search_dir.join("level1/level2/level3")).unwrap();
    fs::write(search_dir.join("level1/file1.txt"), "content").unwrap();
    fs::write(search_dir.join("level1/level2/file2.txt"), "content").unwrap();
    fs::write(search_dir.join("level1/level2/level3/deep.txt"), "content").unwrap();

    let result = run(
        "file",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should find files in nested directories
    assert!(result.total_match_count >= 2);
}

#[test]
fn test_empty_pattern_matches_all() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let result = run(
        "",
        NonZero::new(100).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Empty pattern should match all files
    assert!(result.total_match_count > 0);
}

#[test]
fn test_case_insensitive_matching() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    fs::write(search_dir.join("TestFile.txt"), "content").unwrap();
    fs::write(search_dir.join("testfile.md"), "content").unwrap();

    // Search with lowercase - should match mixed case files
    let result = run(
        "testfile",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    assert!(result.total_match_count >= 2);
}

#[test]
fn test_scores_are_positive() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let result = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    for file_match in &result.matches {
        assert!(file_match.score > 0);
    }
}

#[test]
fn test_results_sorted_by_score() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    let result = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Verify matches are sorted by descending score
    for i in 1..result.matches.len() {
        assert!(result.matches[i - 1].score >= result.matches[i].score);
    }
}

#[test]
fn test_different_thread_counts() {
    let temp_dir = create_test_directory_structure();
    let search_dir = temp_dir.path();

    // Test with 1 thread
    let result1 = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(1).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Test with 4 threads
    let result4 = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(4).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should find the same number of matches regardless of thread count
    assert_eq!(result1.total_match_count, result4.total_match_count);
}

#[test]
fn test_gitignore_respect() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    // Create a .gitignore file
    fs::write(search_dir.join(".gitignore"), "ignored.txt\n").unwrap();
    fs::write(search_dir.join("ignored.txt"), "content").unwrap();
    fs::write(search_dir.join("not_ignored.txt"), "content").unwrap();

    // With gitignore respected (respect_gitignore = true)
    let result = run(
        "txt",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should not find ignored.txt
    assert!(!result
        .matches
        .iter()
        .any(|m| m.path == "ignored.txt"));
    assert!(result
        .matches
        .iter()
        .any(|m| m.path == "not_ignored.txt"));
}

#[test]
fn test_gitignore_not_respected() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    // Create a .gitignore file
    fs::write(search_dir.join(".gitignore"), "ignored.txt\n").unwrap();
    fs::write(search_dir.join("ignored.txt"), "content").unwrap();
    fs::write(search_dir.join("not_ignored.txt"), "content").unwrap();

    // With gitignore NOT respected (respect_gitignore = false)
    let result = run(
        "txt",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        false, // respect_gitignore = false
    )
    .unwrap();

    // Should find both files
    assert!(result
        .matches
        .iter()
        .any(|m| m.path == "ignored.txt"));
    assert!(result
        .matches
        .iter()
        .any(|m| m.path == "not_ignored.txt"));
}

#[test]
fn test_hidden_files_are_included() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    fs::write(search_dir.join(".hidden_file"), "content").unwrap();
    fs::write(search_dir.join("regular_file.txt"), "content").unwrap();

    let result = run(
        "file",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        false, // Don't respect gitignore so we can find hidden files
    )
    .unwrap();

    // Should find both hidden and regular files
    assert!(result.total_match_count >= 2);
}

#[test]
fn test_special_characters_in_pattern() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    fs::write(search_dir.join("file-with-dash.txt"), "content").unwrap();
    fs::write(search_dir.join("file_with_underscore.txt"), "content").unwrap();
    fs::write(search_dir.join("file.with.dots.txt"), "content").unwrap();

    let result = run(
        "dash",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    assert!(result
        .matches
        .iter()
        .any(|m| m.path == "file-with-dash.txt"));
}

#[test]
fn test_empty_directory() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    let result = run(
        "test",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    assert_eq!(result.total_match_count, 0);
    assert_eq!(result.matches.len(), 0);
}

#[test]
fn test_total_match_count_accuracy() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    // Create exactly 5 files matching "file"
    for i in 1..=5 {
        fs::write(search_dir.join(format!("file{}.txt", i)), "content").unwrap();
    }
    // Create 2 files not matching
    fs::write(search_dir.join("other1.txt"), "content").unwrap();
    fs::write(search_dir.join("other2.txt"), "content").unwrap();

    let result = run(
        "file",
        NonZero::new(10).unwrap(),
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should report correct total count
    assert_eq!(result.total_match_count, 5);
}

#[test]
fn test_limit_smaller_than_matches() {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    // Create 10 files
    for i in 1..=10 {
        fs::write(search_dir.join(format!("file{}.txt", i)), "content").unwrap();
    }

    let limit = NonZero::new(3).unwrap();
    let result = run(
        "file",
        limit,
        search_dir,
        vec![],
        NonZero::new(2).unwrap(),
        Arc::new(AtomicBool::new(false)),
        false,
        true,
    )
    .unwrap();

    // Should return only 3 matches
    assert_eq!(result.matches.len(), 3);
    // But total_match_count should be 10
    assert_eq!(result.total_match_count, 10);
}

// Helper function to create a test directory structure
fn create_test_directory_structure() -> TempDir {
    let temp_dir = TempDir::new().unwrap();
    let search_dir = temp_dir.path();

    fs::write(search_dir.join("test.txt"), "test content").unwrap();
    fs::write(search_dir.join("file.txt"), "file content").unwrap();
    fs::write(search_dir.join("README.md"), "readme content").unwrap();
    fs::create_dir(search_dir.join("subdir")).unwrap();
    fs::write(search_dir.join("subdir/nested.txt"), "nested content").unwrap();

    temp_dir
}
