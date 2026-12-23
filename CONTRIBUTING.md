# Contributing to Maxel

Thank you for your interest in contributing to **Maxel**! Both bug fixes, new examples, rendering improvements, and documentation PRs are welcome.

## How to Submit a Pull Request

1. Fork this repository and create a new branch (`git checkout -b feat/my-change`).
2. Keep each PR focused on **one fix or one feature** — small PRs are fast to review and merge.
3. Run tests and checks locally before pushing:
   ```bash
   cargo test
   cargo build --release
   ./target/release/maxel check examples/showroom.maxel --json
   ./target/release/maxel check examples/watch.maxel --json
   ```
4. Commit using clear messages (e.g. `feat: ...`, `fix: ...`, `docs: ...`, `perf: ...`).
5. Open a Pull Request and fill out the template.

## License Grant (Contributions)

By submitting a Pull Request to Maxel, you confirm that:
- You created the work yourself or have the right to submit it; and
- You agree that your contribution is licensed under the same [MIT License](LICENSE) as the project.

## Coding Guidelines

- Keep the core compiler **zero-dependency** unless there is a very strong reason approved in an Issue first.
- Add a unit test for every new language feature or bug fix.
- Update `SPEC.md` whenever syntax changes so AI agents stay in sync.
- Do not commit large binary assets, secrets, `.env` files, or third-party copyrighted `.glb` models.
