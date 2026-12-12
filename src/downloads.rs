pub fn incomplete_download_error(received: u64, expected: Option<u64>) -> Option<String> {
    expected
        .filter(|total| *total > 0 && received < *total)
        .map(|total| format!("Incomplete download: received {received} of {total} bytes"))
}
