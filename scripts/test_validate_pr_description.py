import unittest

from validate_pr_description import validate


def valid_body(video_url="https://github.com/user-attachments/assets/abc123"):
    return f"""### Summary
Adds contribution documentation and metadata checks.
### Related issue
N/A
### Type of change
- [x] Documentation
### Problem statement
Contributor expectations were spread across existing short documents.
### Implementation
Adds templates, guidance, and a description validator.
### Architectural impact
Documentation and GitHub workflow only; application implementation is unchanged.
### Mandatory video demonstration
Video URL: {video_url}
### Screenshots
None; the video demonstrates the documentation and checks.
### Testing
Python validator tests and YAML structure checks passed locally.
### Performance impact
No runtime performance impact is expected because browser code is unchanged.
### Security and privacy impact
The workflow uses read-only permissions and does not receive repository secrets.
### Environment
- Operating system: Linux
- Desktop environment: Hyprland
- Display server: Wayland
- GTK version: 3
- WebKitGTK version: 4.1
- Lumen version: 0.0.5
- Hardware information: Not relevant
### Contributor checklist
- [x] I have read CONTRIBUTING.md.
- [x] My changes are focused on the stated issue.
- [x] I have performed applicable testing and listed actual results.
- [x] I have reviewed my own changes.
- [x] I have checked for security and privacy concerns.
- [x] I have attached the mandatory demonstration video.
- [x] My video is accessible to maintainers.
- [x] My changes do not contain sensitive information.
"""


class PullRequestDescriptionTests(unittest.TestCase):
    def test_accepts_complete_description_and_github_video(self):
        self.assertEqual(validate("docs: add contributor workflow", valid_body()), [])

    def test_rejects_missing_video(self):
        errors = validate("docs: add contributor workflow", valid_body(""))
        self.assertIn("Provide exactly one machine-readable `Video URL: https://...` line.", errors)

    def test_rejects_image_link(self):
        errors = validate("docs: add contributor workflow", valid_body("https://example.net/demo.png"))
        self.assertIn("An image link is not a video demonstration.", errors)

    def test_rejects_unselected_acknowledgment(self):
        body = valid_body().replace("- [x] My video is accessible", "- [ ] My video is accessible")
        errors = validate("docs: add contributor workflow", body)
        self.assertTrue(any("video is accessible" in error.lower() for error in errors))

    def test_rejects_incomplete_section(self):
        body = valid_body().replace("No runtime performance impact is expected because browser code is unchanged.", "")
        errors = validate("docs: add contributor workflow", body)
        self.assertIn("Complete the Performance impact section.", errors)

    def test_rejects_image_only_url(self):
        errors = validate("docs: add contributor workflow", valid_body("https://cdn.example.net/demo.png"))
        self.assertIn("An image link is not a video demonstration.", errors)

    def test_rejects_generic_title(self):
        errors = validate("Update", valid_body())
        self.assertTrue(any("meaningful pull request title" in error for error in errors))


if __name__ == "__main__":
    unittest.main()
