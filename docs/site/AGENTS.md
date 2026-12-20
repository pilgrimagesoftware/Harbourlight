# Documentation site rules

Edit user documentation only under `docs/site`.

- Put shared templates in `_layouts`, reusable fragments in `_includes`, and navigation data in `_data/versions.yml`.
- Put current pages in `latest/` and future release snapshots in `vX.Y/`. Add every supported version to `_data/versions.yml`.
- Start every rendered Markdown page with front matter containing `title` and `version`.
- Use ATX headings, sentence-case labels, fenced code blocks with a language, and `relative_url` in Liquid templates.
- Follow `docs/brand.md`: British spelling, calm tone, Harbourlight palette (`#142B40`, `#F4CB83`, `#D5E1E9`, `#F7F5EF`), and `assets/harbourlight-mark.svg`.
- Do not claim features that have not been implemented.
- Validate changes locally with `bundle install` and `bundle exec jekyll build` from `docs/site`.
- `.github/workflows/docs-pages.yml` publishes `docs/site` from `master` via GitHub Actions.
