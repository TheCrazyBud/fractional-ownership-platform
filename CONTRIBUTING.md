# Contributing to Co-Ownership Marketplace

Thank you for your interest in contributing to the Co-Ownership Marketplace platform!

## Development Setup

Please refer to the [README.md](README.md) for detailed setup instructions.

## Code Style

### Rust
- Follow the official [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/)
- Run `cargo fmt` before committing
- Ensure `cargo clippy` passes without warnings
- Write comprehensive tests for new features

### Solana/Anchor
- Follow Anchor best practices
- Use descriptive account names
- Add comprehensive error messages
- Write tests for all instructions

## Commit Messages

Follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <subject>

<body>

<footer>
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

Examples:
```
feat(backend): add user registration endpoint

Implements user registration with email and wallet verification.
Includes input validation and error handling.

Closes #123
```

```
fix(solana): correct token minting calculation

Fixed an off-by-one error in the token minting logic that caused
incorrect initial token distribution.
```

## Pull Request Process

1. **Create a feature branch**
   ```bash
   git checkout -b feat/your-feature-name
   ```

2. **Make your changes**
   - Write clean, documented code
   - Add tests for new functionality
   - Update documentation as needed

3. **Test your changes**
   ```bash
   make test
   make lint
   ```

4. **Commit your changes**
   ```bash
   git add .
   git commit -m "feat(scope): description"
   ```

5. **Push to your fork**
   ```bash
   git push origin feat/your-feature-name
   ```

6. **Create a Pull Request**
   - Provide a clear description of the changes
   - Reference any related issues
   - Ensure CI checks pass

## Testing Guidelines

### Unit Tests
- Test individual functions and methods
- Mock external dependencies
- Cover edge cases and error conditions

### Integration Tests
- Test component interactions
- Use test databases and services
- Verify end-to-end workflows

### Property-Based Tests
- Use `proptest` for Rust code
- Test invariants and properties
- Generate diverse test cases

Example:
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_fraction_sum(fractions in prop::collection::vec(1u32..100, 1..100)) {
        let normalized = normalize_fractions(&fractions);
        let sum: u32 = normalized.iter().sum();
        prop_assert_eq!(sum, 100);
    }
}
```

## Code Review

All submissions require review. We use GitHub pull requests for this purpose.

Reviewers will check for:
- Code quality and style
- Test coverage
- Documentation
- Security considerations
- Performance implications

## Security

If you discover a security vulnerability, please email security@example.com instead of opening a public issue.

## Questions?

Feel free to open an issue for:
- Bug reports
- Feature requests
- Documentation improvements
- General questions

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
