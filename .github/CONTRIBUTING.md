# Contributing to ZK Turbo

Thank you for your interest in contributing to ZK Turbo! We welcome contributions from the community.

## How to Contribute

### Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/zkturbo-core.git`
3. Create a feature branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Submit a pull request

### Development Setup

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone the repository
git clone https://github.com/zkturbo/zkturbo-core.git
cd zkturbo-core

# Build the project
cargo build --all-features

# Run tests
cargo test --all-features

# Run benchmarks
cargo bench
```

### Code Style

- Run `cargo fmt` before committing
- Run `cargo clippy -- -D warnings` and fix any warnings
- Add tests for new features
- Update documentation for API changes

### Commit Messages

We follow conventional commits:

- `feat:` New feature
- `fix:` Bug fix
- `docs:` Documentation changes
- `style:` Code style changes (formatting, etc.)
- `refactor:` Code refactoring
- `perf:` Performance improvements
- `test:` Test additions or changes
- `chore:` Maintenance tasks

Examples:
```
feat: add GPU support for MSM operations
fix: resolve memory leak in proof generation
docs: update API documentation for v2
perf: optimize NTT implementation
```

### Testing

- Write unit tests for new functionality
- Ensure all tests pass: `cargo test --all-features`
- Add integration tests for complex features
- Include benchmarks for performance-critical code

### Documentation

- Document all public APIs
- Update README.md if needed
- Add examples for new features
- Keep documentation up-to-date

### Pull Request Process

1. Update the README.md with details of changes if needed
2. Update the CHANGELOG.md with your changes
3. Ensure all tests pass
4. Request review from maintainers
5. Address review feedback

### Code of Conduct

Please note we have a Code of Conduct. Please follow it in all your interactions with the project.

### Reporting Issues

- Use the issue templates
- Provide clear reproduction steps
- Include system information
- Attach relevant logs or error messages

### Security

For security vulnerabilities, please email security@zkturbo.io instead of creating a public issue.

## Recognition

Contributors will be recognized in:
- CONTRIBUTORS.md file
- Release notes
- Project documentation

## Questions?

Feel free to:
- Open a discussion on GitHub
- Join our Discord community
- Email us at team@zkturbo.io

Thank you for contributing to ZK Turbo!