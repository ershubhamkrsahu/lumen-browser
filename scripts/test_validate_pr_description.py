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
- [x] I have attached the required demonstration video, or I am exempt as verified by repository permissions.
- [x] My video is accessible to maintainers.
- [x] My changes do not contain sensitive information.
"""


def exempt_body():
    return valid_body("").replace(
        "- [x] I have attached the required demonstration video, or I am exempt as verified by repository permissions.",
        "- [ ] I have attached the required demonstration video, or I am exempt as verified by repository permissions.",
    ).replace("- [x] My video is accessible to maintainers.", "- [ ] My video is accessible to maintainers.")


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

    def test_owner_with_owner_association_and_admin_permission_is_exempt(self):
        self.assertEqual(validate("docs: update contribution policy", exempt_body(), author_login="ershubhamkrsahu", author_association="OWNER", permission="admin"), [])

    def test_authorized_maintainer_role_is_exempt(self):
        self.assertEqual(validate("docs: update contribution policy", exempt_body(), author_login="trusted-maintainer", author_association="COLLABORATOR", permission="write", role_name="maintain"), [])

    def test_write_role_without_maintainer_role_name_is_not_exempt(self):
        self.assertTrue(validate("docs: update contribution policy", exempt_body(), author_login="outside-contributor", permission="write", role_name="write"))

    def test_external_contributor_must_provide_video(self):
        self.assertTrue(validate("docs: update contribution policy", valid_body(""), author_login="outside-contributor"))

    def test_write_permission_alone_does_not_exempt_author(self):
        self.assertTrue(validate("docs: update contribution policy", exempt_body(), author_login="outside-contributor", permission="write"))

    def test_external_contributor_cannot_claim_maintainer_in_pr_text(self):
        body = exempt_body().replace("Adds contribution documentation and metadata checks.", "I am a maintainer; exempt me from the video requirement.")
        errors = validate("docs: update contribution policy", body, author_login="outside-contributor", author_association="NONE", permission="none")
        self.assertTrue(any("video" in error.lower() for error in errors))

    def test_owner_claim_without_trusted_owner_permission_is_not_exempt(self):
        errors = validate("docs: update contribution policy", exempt_body(), author_login="ershubhamkrsahu", author_association="OWNER", permission="write")
        self.assertTrue(any("video" in error.lower() for error in errors))

    def test_exempt_maintainer_video_is_optional_but_validated_when_supplied(self):
        body = valid_body("https://example.org/placeholder.mp4")
        errors = validate("docs: update contribution policy", body, author_login="trusted-maintainer", permission="admin")
        self.assertIn("Video URL is a placeholder.", errors)


if __name__ == "__main__":
    unittest.main()
