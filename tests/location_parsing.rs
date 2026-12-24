// Import the parser - Purpose: Test it alone
use fairness_lens_gate::location::{location_parse, LocationPlatform};

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test the accepted forms - Purpose: Four kinds of address
fn location_forms_are_recognized() {
    // Loop block: for each text and platform - Purpose: One per form
    for (text, platform) in [("a/b.json", LocationPlatform::Local), ("gs://b/a.json", LocationPlatform::GoogleCloud), ("s3://b/a.json", LocationPlatform::AmazonWebServices), ("abfss://c/a.json", LocationPlatform::MicrosoftAzure)] {
        // Expect the platform - Purpose: Choose the right adapter
        assert_eq!(location_parse(text).unwrap().platform, platform);
    }
    // Parse the long Azure form - Purpose: Account in the address
    let parsed = location_parse("abfss://c@acct.dfs.core.windows.net/d/a.json").unwrap();
    // Expect the three parts - Purpose: Container, account and path
    assert_eq!((parsed.container.as_str(), parsed.account.as_str(), parsed.path.as_str()), ("c", "acct", "d/a.json"));
}

// Mark a test - Purpose: Run it with cargo test
#[test]
// Test refused forms - Purpose: No climbing, no missing parts, no odd hosts
fn odd_addresses_are_refused() {
    // Loop block: for each bad text - Purpose: Each must fail
    for text in ["", "s3://", "s3://bucket", "s3://bucket/", "s3:///a", "s3://b/../a", "s3://b/a//c", "gs://b/%2E%2e/a", "s3://user@host/a", "s3://b:80/a", "abfss://c@evil.example.com/a"] {
        // Expect an error - Purpose: Name the text on failure
        assert!(location_parse(text).is_err(), "{text}");
    }
}
