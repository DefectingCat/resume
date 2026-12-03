# Repository Guidelines

## Project Structure

This is a client-rendered résumé built with Rust, Leptos, and WebAssembly. `src/main.rs` mounts the app, and `src/app.rs` configures routing and theme state. The résumé page and its profile, experience, and control components live in `src/pages/home/`. Reusable components such as `Tag` and `Title` live in `src/components/`.

Trunk uses `index.html` as its entry point and bundles assets from `public/`. Edit page styles in `public/styles.css` and PDF export logic in `public/js/index.js`. The exporter captures the `#content` element, so keep the theme and download controls outside that element.

## Build and Development

Install the Rust `wasm32-unknown-unknown` target, Trunk, and `leptosfmt` before working on the app.

- `make dev` starts the Trunk development server at `http://localhost:3000`.
- `make build` writes a development build to `dist/`.
- `make release` creates an optimized build in `dist/`.
- `make fix` formats Leptos views and Rust code and applies Cargo autofixes. Review the resulting diff.

## Coding Style

Follow `.editorconfig` and `rustfmt.toml`. Use four spaces for Rust, HTML, CSS, and JavaScript, and tabs for Makefile recipes. Name Rust modules in `snake_case`, Leptos components in `PascalCase`, and CSS classes in `kebab-case`. Use `leptosfmt` for `view!` blocks and `cargo fmt` for Rust formatting.

## Testing

The repository has no automated test suite or coverage threshold. Run `cargo check --target wasm32-unknown-unknown` to check Rust changes and `make build` to verify asset bundling. For UI changes, use `make dev` to check narrow and wide layouts, switch themes, and open the downloaded PDF to verify that it contains the résumé and excludes the controls.

## Commits and Pull Requests

Create a separate Git commit for each completed feature.

Use short, imperative commit subjects with the prefixes found in Git history, such as `fix(pdf): preserve export layout` or `chore: format`. Describe the change and how you verified it in the pull request. Link any related issue and include screenshots for visible changes.
