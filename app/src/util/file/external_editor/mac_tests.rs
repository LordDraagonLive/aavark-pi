use super::is_product_bundle;

#[test]
fn is_product_bundle_recognises_warp_channels() {
    assert!(is_product_bundle("dev.warp.Warp"));
    assert!(is_product_bundle("dev.warp.WarpDev"));
    assert!(is_product_bundle("dev.warp.WarpPreview"));
}

#[test]
fn is_product_bundle_recognises_aarvak() {
    assert!(is_product_bundle("dev.aarvak.AARVAK"));
}

#[test]
fn is_product_bundle_rejects_other_apps() {
    assert!(!is_product_bundle("com.microsoft.VSCode"));
    assert!(!is_product_bundle("com.apple.TextEdit"));
    assert!(!is_product_bundle("dev.zed.Zed"));
    assert!(!is_product_bundle("invalid"));
    assert!(!is_product_bundle(""));
}
