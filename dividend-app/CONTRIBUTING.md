# Contributing to Dividend.properties Desktop

Thank you for your interest in contributing!

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/dividend-app.git`
3. Create a branch: `git checkout -b feature/my-feature`
4. Follow [Building from Source](docs/building.md) to set up your environment

## Development Guidelines

### Code Style

- **Rust:** Follow standard `rustfmt` formatting (`cargo fmt`)
- **TypeScript:** Use strict types; run `npm run lint` before committing
- **Commits:** Use clear, descriptive commit messages

### Architecture

- Backend logic belongs in `src-tauri/src/` modules
- UI components in `src/components/`, pages in `src/pages/`
- All Tauri commands must be registered in `lib.rs`
- New IPC commands need TypeScript bindings in `src/api/tauri.ts`

### Security

- Never commit secrets, API keys, or credentials
- All workload execution must go through signature verification
- User permissions must be checked before resource sharing

## Pull Request Process

1. Ensure `npm run lint` passes
2. Ensure `cargo test` passes in `src-tauri/`
3. Test on at least one platform (Windows, macOS, or Linux)
4. Fill out the PR template completely
5. Request review from a maintainer

## Reporting Issues

- **Bugs:** Use the bug report template
- **Features:** Use the feature request template
- **Security:** Email security@dividend.properties (do not open public issues)

## Code of Conduct

Be respectful, inclusive, and constructive. We're building infrastructure that people trust with their hardware.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
