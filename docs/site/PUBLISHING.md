# Publishing Harbourlight documentation

Configure GitHub repository **Settings → Pages → Build and deployment** to
deploy from **GitHub Actions**.

Pushes to `master` that modify `docs/site/**` or
`.github/workflows/docs-pages.yml` build the Jekyll site and deploy it to
GitHub Pages. You can also trigger a manual run via **Actions → Publish
documentation → Run workflow**.

Before opening a pull request that changes the site, verify locally from
`docs/site`:

```sh
bundle install
bundle exec jekyll build
```

Confirm the generated root redirects to `/latest/` and every page listed in
`_data/versions.yml` renders cleanly.
