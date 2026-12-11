## What changed

<!-- Describe the user-visible change and why it is needed. -->

## How it was checked

- [ ] `cargo test --locked`
- [ ] `cargo build --release --locked`
- [ ] `cd ui && bun test && bun run build` (when UI is affected)
- [ ] Manual check or screenshot added for visible UI changes

## Review checklist

- [ ] Docs describe the behavior and known limitations.
- [ ] Profile data and existing user settings are preserved.
- [ ] Security boundaries and permission defaults are unchanged or have focused security review.
- [ ] No personal data, credentials, or unrelated generated artifacts are included.
