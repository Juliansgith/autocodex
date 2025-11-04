use codex_utils_cache::{sha1_digest, BlockingLruCache};
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::thread;

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_basic_operations() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    // Initially empty
    assert_eq!(cache.get(&"key1"), None);

    // Insert and retrieve
    cache.insert("key1", "value1");
    assert_eq!(cache.get(&"key1"), Some("value1"));

    // Update existing key
    cache.insert("key1", "value2");
    assert_eq!(cache.get(&"key1"), Some("value2"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_get_or_insert_with() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    let mut call_count = 0;
    let value = cache.get_or_insert_with("key1", || {
        call_count += 1;
        "computed_value"
    });

    assert_eq!(value, "computed_value");
    assert_eq!(call_count, 1);

    // Second call should use cached value
    let value2 = cache.get_or_insert_with("key1", || {
        call_count += 1;
        "should_not_be_called"
    });

    assert_eq!(value2, "computed_value");
    assert_eq!(call_count, 1); // Not called again
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_get_or_try_insert_with_success() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    let result: Result<i32, String> = cache.get_or_try_insert_with("key1", || Ok(42));
    assert_eq!(result, Ok(42));

    // Should return cached value
    let result2: Result<i32, String> =
        cache.get_or_try_insert_with("key1", || Err("should_not_be_called".to_string()));
    assert_eq!(result2, Ok(42));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_get_or_try_insert_with_failure() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    let result: Result<i32, String> =
        cache.get_or_try_insert_with("key1", || Err("error".to_string()));
    assert_eq!(result, Err("error".to_string()));

    // Error should not be cached
    let result2: Result<i32, String> = cache.get_or_try_insert_with("key1", || Ok(42));
    assert_eq!(result2, Ok(42));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_remove() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    cache.insert("key1", "value1");
    assert_eq!(cache.get(&"key1"), Some("value1"));

    let removed = cache.remove(&"key1");
    assert_eq!(removed, Some("value1"));
    assert_eq!(cache.get(&"key1"), None);

    // Removing non-existent key
    let removed2 = cache.remove(&"key2");
    assert_eq!(removed2, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_clear() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    cache.insert("key1", "value1");
    cache.insert("key2", "value2");
    cache.insert("key3", "value3");

    cache.clear();

    assert_eq!(cache.get(&"key1"), None);
    assert_eq!(cache.get(&"key2"), None);
    assert_eq!(cache.get(&"key3"), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_lru_eviction() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(3).unwrap());

    cache.insert("a", 1);
    cache.insert("b", 2);
    cache.insert("c", 3);

    // All three should be present
    assert_eq!(cache.get(&"a"), Some(1));
    assert_eq!(cache.get(&"b"), Some(2));
    assert_eq!(cache.get(&"c"), Some(3));

    // Access "a" to make it recently used
    cache.get(&"a");

    // Insert "d" - should evict "b" (least recently used)
    cache.insert("d", 4);

    assert_eq!(cache.get(&"a"), Some(1)); // Still present (was accessed)
    assert_eq!(cache.get(&"b"), None); // Evicted
    assert_eq!(cache.get(&"c"), Some(3)); // Still present
    assert_eq!(cache.get(&"d"), Some(4)); // New entry
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_capacity_one() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(1).unwrap());

    cache.insert("a", 1);
    assert_eq!(cache.get(&"a"), Some(1));

    cache.insert("b", 2);
    assert_eq!(cache.get(&"a"), None); // Evicted
    assert_eq!(cache.get(&"b"), Some(2));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_try_with_capacity_zero() {
    let cache: Option<BlockingLruCache<String, i32>> = BlockingLruCache::try_with_capacity(0);
    assert!(cache.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_try_with_capacity_nonzero() {
    let cache: Option<BlockingLruCache<String, i32>> = BlockingLruCache::try_with_capacity(5);
    assert!(cache.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_with_different_types() {
    // Test with integer keys
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());
    cache.insert(1, "one");
    cache.insert(2, "two");
    assert_eq!(cache.get(&1), Some("one"));
    assert_eq!(cache.get(&2), Some("two"));

    // Test with string values
    let cache2 = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());
    cache2.insert("key", String::from("value"));
    assert_eq!(cache2.get(&"key"), Some(String::from("value")));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_with_complex_values() {
    #[derive(Clone, PartialEq, Debug)]
    struct ComplexValue {
        id: i32,
        name: String,
        data: Vec<u8>,
    }

    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    let value = ComplexValue {
        id: 1,
        name: "test".to_string(),
        data: vec![1, 2, 3, 4, 5],
    };

    cache.insert("key1", value.clone());
    assert_eq!(cache.get(&"key1"), Some(value));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_with_mut() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    cache.insert("key1", 1);
    cache.insert("key2", 2);

    let sum = cache.with_mut(|lru| {
        let mut total = 0;
        for (_, val) in lru.iter() {
            total += val;
        }
        total
    });

    assert_eq!(sum, 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_blocking_lock() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    cache.insert("key1", 1);

    {
        let mut guard = cache.blocking_lock();
        guard.put("key2", 2);
        assert_eq!(guard.get(&"key1"), Some(&1));
        assert_eq!(guard.get(&"key2"), Some(&2));
    }

    assert_eq!(cache.get(&"key2"), Some(2));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_concurrent_access() {
    let cache = Arc::new(BlockingLruCache::new(NonZeroUsize::new(100).unwrap()));

    let mut handles = vec![];

    for i in 0..10 {
        let cache_clone = Arc::clone(&cache);
        let handle = tokio::spawn(async move {
            for j in 0..10 {
                let key = format!("key{}_{}", i, j);
                let value = i * 10 + j;
                cache_clone.insert(key.clone(), value);

                let retrieved = cache_clone.get(&key);
                assert_eq!(retrieved, Some(value));
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await.unwrap();
    }

    // Verify some values are still present
    assert!(cache.get(&"key0_0").is_some());
}

#[test]
fn test_cache_from_regular_thread() {
    // Test that cache works from non-async context
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    cache.insert("key1", "value1");
    assert_eq!(cache.get(&"key1"), Some("value1"));
}

#[test]
fn test_sha1_digest_empty() {
    let digest = sha1_digest(b"");
    // SHA-1 of empty string is a well-known value
    assert_eq!(digest.len(), 20);
    assert_eq!(
        digest,
        [
            0xda, 0x39, 0xa3, 0xee, 0x5e, 0x6b, 0x4b, 0x0d, 0x32, 0x55, 0xbf, 0xef, 0x95, 0x60,
            0x18, 0x90, 0xaf, 0xd8, 0x07, 0x09
        ]
    );
}

#[test]
fn test_sha1_digest_simple_string() {
    let digest = sha1_digest(b"hello");
    assert_eq!(digest.len(), 20);
    // SHA-1 of "hello" is a well-known value
    assert_eq!(
        digest,
        [
            0xaa, 0xf4, 0xc6, 0x1d, 0xdc, 0xc5, 0xe8, 0xa2, 0xda, 0xbe, 0xde, 0x0f, 0x3b, 0x48,
            0x2c, 0xd9, 0xae, 0xa9, 0x43, 0x4d
        ]
    );
}

#[test]
fn test_sha1_digest_different_inputs() {
    let digest1 = sha1_digest(b"hello");
    let digest2 = sha1_digest(b"world");
    let digest3 = sha1_digest(b"hello");

    // Same input produces same digest
    assert_eq!(digest1, digest3);
    // Different input produces different digest
    assert_ne!(digest1, digest2);
}

#[test]
fn test_sha1_digest_binary_data() {
    let data = vec![0x00, 0xFF, 0x01, 0xFE, 0x02, 0xFD];
    let digest = sha1_digest(&data);
    assert_eq!(digest.len(), 20);

    // Verify it's deterministic
    let digest2 = sha1_digest(&data);
    assert_eq!(digest, digest2);
}

#[test]
fn test_sha1_digest_large_input() {
    let large_data = vec![0x42; 10000];
    let digest = sha1_digest(&large_data);
    assert_eq!(digest.len(), 20);

    // Verify consistency
    let digest2 = sha1_digest(&large_data);
    assert_eq!(digest, digest2);
}

#[test]
fn test_sha1_digest_as_cache_key() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    let data1 = b"some content";
    let data2 = b"other content";

    let key1 = sha1_digest(data1);
    let key2 = sha1_digest(data2);

    cache.insert(key1, "value1");
    cache.insert(key2, "value2");

    assert_eq!(cache.get(&key1), Some("value1"));
    assert_eq!(cache.get(&key2), Some("value2"));
}

#[test]
fn test_cache_update_resets_lru_order() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(3).unwrap());

    cache.insert("a", 1);
    cache.insert("b", 2);
    cache.insert("c", 3);

    // Update "a" - should make it most recently used
    cache.insert("a", 10);

    // Insert "d" - should evict "b" (now least recently used)
    cache.insert("d", 4);

    assert_eq!(cache.get(&"a"), Some(10)); // Updated and still present
    assert_eq!(cache.get(&"b"), None); // Evicted
    assert_eq!(cache.get(&"c"), Some(3));
    assert_eq!(cache.get(&"d"), Some(4));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_cache_insert_returns_old_value() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    let old = cache.insert("key1", "value1");
    assert_eq!(old, None);

    let old2 = cache.insert("key1", "value2");
    assert_eq!(old2, Some("value1"));
}

#[test]
fn test_cache_with_string_keys() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    cache.insert(String::from("key1"), "value1");
    cache.insert(String::from("key2"), "value2");

    // Test with borrowed str
    assert_eq!(cache.get("key1"), Some("value1"));
    assert_eq!(cache.get("key2"), Some("value2"));
}

#[tokio::test(flavor = "current_thread")]
async fn test_cache_in_single_threaded_runtime() {
    let cache = BlockingLruCache::new(NonZeroUsize::new(10).unwrap());

    cache.insert("key1", "value1");
    assert_eq!(cache.get(&"key1"), Some("value1"));

    let value = cache.get_or_insert_with("key2", || "value2");
    assert_eq!(value, "value2");
}
