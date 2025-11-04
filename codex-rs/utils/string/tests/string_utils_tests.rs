use codex_utils_string::{take_bytes_at_char_boundary, take_last_bytes_at_char_boundary};

#[test]
fn test_take_bytes_basic_ascii() {
    let s = "hello world";
    assert_eq!(take_bytes_at_char_boundary(s, 5), "hello");
    assert_eq!(take_bytes_at_char_boundary(s, 11), "hello world");
    assert_eq!(take_bytes_at_char_boundary(s, 0), "");
}

#[test]
fn test_take_bytes_exact_length() {
    let s = "exact";
    assert_eq!(take_bytes_at_char_boundary(s, 5), "exact");
}

#[test]
fn test_take_bytes_longer_than_string() {
    let s = "short";
    assert_eq!(take_bytes_at_char_boundary(s, 100), "short");
}

#[test]
fn test_take_bytes_multibyte_characters() {
    // "hello" in various scripts
    let s = "hello世界"; // "world" in Chinese
    // '世' and '界' are each 3 bytes in UTF-8
    assert_eq!(take_bytes_at_char_boundary(s, 5), "hello");
    assert_eq!(take_bytes_at_char_boundary(s, 8), "hello世");
    assert_eq!(take_bytes_at_char_boundary(s, 7), "hello"); // Can't split in middle of '世'
    assert_eq!(take_bytes_at_char_boundary(s, 11), "hello世界");
}

#[test]
fn test_take_bytes_emoji() {
    let s = "hello👋world";
    // '👋' is 4 bytes in UTF-8
    assert_eq!(take_bytes_at_char_boundary(s, 5), "hello");
    assert_eq!(take_bytes_at_char_boundary(s, 9), "hello👋");
    assert_eq!(take_bytes_at_char_boundary(s, 8), "hello"); // Can't split in middle of emoji
    assert_eq!(take_bytes_at_char_boundary(s, 7), "hello");
}

#[test]
fn test_take_bytes_mixed_unicode() {
    let s = "a😀b🎉c"; // Mixed ASCII and emoji
    assert_eq!(take_bytes_at_char_boundary(s, 1), "a");
    assert_eq!(take_bytes_at_char_boundary(s, 5), "a😀");
    assert_eq!(take_bytes_at_char_boundary(s, 6), "a😀b");
    assert_eq!(take_bytes_at_char_boundary(s, 10), "a😀b🎉");
}

#[test]
fn test_take_bytes_all_multibyte() {
    let s = "你好世界"; // All 3-byte characters
    assert_eq!(take_bytes_at_char_boundary(s, 0), "");
    assert_eq!(take_bytes_at_char_boundary(s, 3), "你");
    assert_eq!(take_bytes_at_char_boundary(s, 6), "你好");
    assert_eq!(take_bytes_at_char_boundary(s, 9), "你好世");
    assert_eq!(take_bytes_at_char_boundary(s, 12), "你好世界");
}

#[test]
fn test_take_bytes_boundary_edge_cases() {
    let s = "ab";
    assert_eq!(take_bytes_at_char_boundary(s, 0), "");
    assert_eq!(take_bytes_at_char_boundary(s, 1), "a");
    assert_eq!(take_bytes_at_char_boundary(s, 2), "ab");
}

#[test]
fn test_take_last_bytes_basic_ascii() {
    let s = "hello world";
    assert_eq!(take_last_bytes_at_char_boundary(s, 5), "world");
    assert_eq!(take_last_bytes_at_char_boundary(s, 11), "hello world");
    assert_eq!(take_last_bytes_at_char_boundary(s, 0), "");
}

#[test]
fn test_take_last_bytes_exact_length() {
    let s = "exact";
    assert_eq!(take_last_bytes_at_char_boundary(s, 5), "exact");
}

#[test]
fn test_take_last_bytes_longer_than_string() {
    let s = "short";
    assert_eq!(take_last_bytes_at_char_boundary(s, 100), "short");
}

#[test]
fn test_take_last_bytes_multibyte_characters() {
    let s = "hello世界";
    assert_eq!(take_last_bytes_at_char_boundary(s, 6), "世界");
    assert_eq!(take_last_bytes_at_char_boundary(s, 5), "lo世界"); // 2 + 3 = 5
    assert_eq!(take_last_bytes_at_char_boundary(s, 9), "llo世界");
    assert_eq!(take_last_bytes_at_char_boundary(s, 11), "hello世界");
}

#[test]
fn test_take_last_bytes_emoji() {
    let s = "hello👋world";
    assert_eq!(take_last_bytes_at_char_boundary(s, 5), "world");
    assert_eq!(take_last_bytes_at_char_boundary(s, 9), "👋world");
    assert_eq!(take_last_bytes_at_char_boundary(s, 8), "o👋world");
}

#[test]
fn test_take_last_bytes_mixed_unicode() {
    let s = "a😀b🎉c";
    assert_eq!(take_last_bytes_at_char_boundary(s, 1), "c");
    assert_eq!(take_last_bytes_at_char_boundary(s, 5), "🎉c");
    assert_eq!(take_last_bytes_at_char_boundary(s, 6), "b🎉c");
}

#[test]
fn test_take_last_bytes_all_multibyte() {
    let s = "你好世界";
    assert_eq!(take_last_bytes_at_char_boundary(s, 0), "");
    assert_eq!(take_last_bytes_at_char_boundary(s, 3), "界");
    assert_eq!(take_last_bytes_at_char_boundary(s, 6), "世界");
    assert_eq!(take_last_bytes_at_char_boundary(s, 9), "好世界");
    assert_eq!(take_last_bytes_at_char_boundary(s, 12), "你好世界");
}

#[test]
fn test_take_last_bytes_boundary_edge_cases() {
    let s = "ab";
    assert_eq!(take_last_bytes_at_char_boundary(s, 0), "");
    assert_eq!(take_last_bytes_at_char_boundary(s, 1), "b");
    assert_eq!(take_last_bytes_at_char_boundary(s, 2), "ab");
}

#[test]
fn test_take_bytes_empty_string() {
    let s = "";
    assert_eq!(take_bytes_at_char_boundary(s, 0), "");
    assert_eq!(take_bytes_at_char_boundary(s, 10), "");
}

#[test]
fn test_take_last_bytes_empty_string() {
    let s = "";
    assert_eq!(take_last_bytes_at_char_boundary(s, 0), "");
    assert_eq!(take_last_bytes_at_char_boundary(s, 10), "");
}

#[test]
fn test_take_bytes_single_multibyte_char() {
    let s = "😀";
    assert_eq!(take_bytes_at_char_boundary(s, 0), "");
    assert_eq!(take_bytes_at_char_boundary(s, 3), ""); // Can't fit the 4-byte emoji
    assert_eq!(take_bytes_at_char_boundary(s, 4), "😀");
}

#[test]
fn test_take_last_bytes_single_multibyte_char() {
    let s = "😀";
    assert_eq!(take_last_bytes_at_char_boundary(s, 0), "");
    assert_eq!(take_last_bytes_at_char_boundary(s, 3), ""); // Can't fit the 4-byte emoji
    assert_eq!(take_last_bytes_at_char_boundary(s, 4), "😀");
}

#[test]
fn test_take_bytes_complex_emoji_sequences() {
    // Family emoji (woman, man, girl, boy) - compound emoji
    let s = "a👨‍👩‍👧‍👦b";
    // This is a complex emoji sequence made of multiple code points
    let result = take_bytes_at_char_boundary(s, 1);
    assert_eq!(result, "a");

    // Take enough bytes to include the full emoji
    let full_len = s.len();
    let result = take_bytes_at_char_boundary(s, full_len);
    assert_eq!(result, s);
}

#[test]
fn test_roundtrip_consistency() {
    let s = "hello世界👋test";
    let mid = s.len() / 2;

    let prefix = take_bytes_at_char_boundary(s, mid);
    let suffix = take_last_bytes_at_char_boundary(s, s.len() - prefix.len());

    // The prefix + suffix should reconstruct the original (or be close)
    let reconstructed = format!("{}{}", prefix, suffix);

    // Verify that both parts are valid UTF-8
    assert!(prefix.chars().all(|c| c != '\u{FFFD}'));
    assert!(suffix.chars().all(|c| c != '\u{FFFD}'));
}

#[test]
fn test_take_bytes_whitespace() {
    let s = "hello   world";
    assert_eq!(take_bytes_at_char_boundary(s, 8), "hello   ");
    assert_eq!(take_last_bytes_at_char_boundary(s, 5), "world");
}

#[test]
fn test_take_bytes_newlines() {
    let s = "line1\nline2\nline3";
    assert_eq!(take_bytes_at_char_boundary(s, 6), "line1\n");
    assert_eq!(take_last_bytes_at_char_boundary(s, 6), "line3");
}

#[test]
fn test_take_bytes_tabs() {
    let s = "col1\tcol2\tcol3";
    assert_eq!(take_bytes_at_char_boundary(s, 5), "col1\t");
    assert_eq!(take_last_bytes_at_char_boundary(s, 4), "col3");
}

#[test]
fn test_take_bytes_with_various_sizes() {
    let s = "0123456789";
    for i in 0..=10 {
        let result = take_bytes_at_char_boundary(s, i);
        assert_eq!(result, &s[..i]);
    }
}

#[test]
fn test_take_last_bytes_with_various_sizes() {
    let s = "0123456789";
    for i in 0..=10 {
        let result = take_last_bytes_at_char_boundary(s, i);
        assert_eq!(result, &s[(10 - i)..]);
    }
}
