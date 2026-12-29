# Android Hub documentation

[English](../README.md) · [Tiếng Việt](../README.vi.md) · [Changelog](../CHANGELOG.md)

## Using Android Hub

| Start here | What you’ll find |
| --- | --- |
| [Setup](guides/SETUP.md) · [Thiết lập](guides/SETUP.vi.md) | SDK, Java, virtual devices, USB mirroring, backups and recovery |
| [Current scope](product/PLAN.md) · [Roadmap](product/ROADMAP.md) | Available features, limits and remaining validation |
| [Security](../SECURITY.md) · [Third-party notices](../THIRD_PARTY_NOTICES.md) | Private reporting and component provenance |

## Developing and releasing

| Area | References |
| --- | --- |
| Start contributing | [GitHub access](development/GITHUB.md) · [Contributing](../CONTRIBUTING.md) · [Development](development/DEVELOPMENT.md) |
| Implementation | [Architecture](development/ARCHITECTURE.md) · [Decisions](decisions/README.md) · [Stories](stories/README.md) · [Android 12–16](stories/epics/E01-multiple-android-versions/README.md) |
| Interface | [UI style](design/UI-STYLE.md) · [Icons](design/ICONS.vi.md) · [Theme](design/THEME.vi.md) |
| Verification | [Desktop QA](development/DEVELOPMENT.md#desktop-qa) · [Metrics](development/METRICS.md) · [Reports](reports/README.md) · [Releasing](development/RELEASING.md) |

For test results, browse [evidence by area](reports/) or go directly to
[USB qualification](reports/android/usb/usb-mirror-20261223.md).

## Visual references

[Overview](assets/screenshots/overview.png) · [Icons](assets/design/icons.svg) · [Rotation](assets/design/rotate.svg) · [Colors and type](assets/design/theme.svg)

Keep shared screenshots in `assets/screenshots/` and design previews in
`assets/design/`. Keep test captures beside their reports. The application’s
bundled resources stay in their respective crates.

## Archive

[Engine research](archive/engine-research/README.md) · [Tasks](archive/TASKS.md) · [UX roadmap](archive/UX-ROADMAP.md) · [v0.5.0 review](archive/REVIEW.vi.md) · [Display experiments](archive/DISPLAY-PERFORMANCE.vi.md)

Archived documents describe their original revisions. Use the current guides
above for builds, data locations and QA.
