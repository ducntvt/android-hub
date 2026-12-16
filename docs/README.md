# Documentation map

Start with [English README](../README.md) or [README tiếng Việt](../README.vi.md).
Current user/developer instructions take precedence over historical reports.

| Guide | Audience and purpose |
| --- | --- |
| [Setup](SETUP.md) / [Thiết lập](SETUP.vi.md) | Install/select SDK and Java, create devices, understand data and troubleshoot |
| [Development](DEVELOPMENT.md) | Toolchain, commands, source map, QA isolation and cleanup |
| [Contributing](../CONTRIBUTING.md) | Branch/PR conventions, verification and commit rules |
| [GitHub](GITHUB.md) | Private repository access and initial owner setup |
| [Releasing](RELEASING.md) | CI, app packaging and version/tag/release workflow |
| [Changelog](../CHANGELOG.md) | User-facing changes; not a list of internal tasks |
| [Architecture](ARCHITECTURE.md) | Current component and data boundaries; Vietnamese |
| [UI style](UI-STYLE.md) | Shared UI patterns |
| [Bộ icon giao diện](ICONS.vi.md) · [Preview](ICONS.svg) | Light and dark icon samples, usage locations, text symbols and app logo |
| [Màu sắc, cỡ chữ và độ đậm](THEME.vi.md) · [Preview](THEME.svg) | Light and dark colors, font sizes and weights, control states and QA findings |
| [Metrics](METRICS.md) | Collect process measurements; not a game-FPS benchmark |
| [Current scope](PLAN.md) | Supported features, limits and differences from the latest release |
| [Roadmap](ROADMAP.md) | Current, next and later priorities for everyday users |
| [Android 12–16 epic](stories/epics/E01-multiple-android-versions/README.md) | Select a fixed Android version when creating a device; implementation and qualification evidence |
| [Third-party notices](../THIRD_PARTY_NOTICES.md) | Included source and external component provenance |
| [Security](../SECURITY.md) | Report sensitive issues privately |

[ADRs](decisions/README.md) explain architectural decisions; [stories](stories/README.md)
record bounded work and its verification. [Tasks](TASKS.md), the [previous UX roadmap](UX-ROADMAP.md) and `reports/` retain
chronological evidence, including commands/paths from earlier revisions. Those
paths may have been retired and are not current setup instructions. Reports may
contain local machine paths; review/redact before sharing outside this private repo.
