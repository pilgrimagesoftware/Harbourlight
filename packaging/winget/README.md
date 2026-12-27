# WinGet packaging

Templates for the `PilgrimageSoftware.Harbourlight` package in
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs). They mirror
`packaging/homebrew/harbourlight.rb.in`: `@VERSION@` and `@SHA256@` are
substituted from the release (the SHA-256 of
`Harbourlight_<version>_x86_64-pc-windows-msvc.zip` comes from `SHA256SUMS`).

The package is a portable zip. `harbourlight-app.exe` is exposed as the
`harbourlight` command; `harbourlight-shell.exe` stays beside it in the
extracted folder.

## Render and validate

```sh
sed -e 's/@VERSION@/0.1.0/g' -e 's/@SHA256@/<64-hex sha256>/' \
  packaging/winget/PilgrimageSoftware.Harbourlight.yaml > out/PilgrimageSoftware.Harbourlight.yaml
# repeat for .installer.yaml and .locale.en-US.yaml, then on Windows:
winget validate --manifest out
```

## One-time setup

1. Create a classic GitHub PAT with `public_repo` and `workflow` scopes (the
   latter lets the action sync upstream workflow files into the fork without
   `UpdateRef` errors) on an account that has a fork of `microsoft/winget-pkgs`,
   and save it as the `WINGET_TOKEN` secret in the `release` environment. The
   fork must live under `pilgrimagesoftware`, or set `fork-user` on the action.
2. Render the templates for a released version and open the first PR to
   `microsoft/winget-pkgs` by hand (`manifests/p/PilgrimageSoftware/Harbourlight/<version>/`).
3. Once that PR is merged, the `winget` job in `.github/workflows/release.yml`
   opens a PR for every later release. Until `WINGET_TOKEN` is set the job
   skips with a notice.

`InstallerSha256` must be uppercase 64-hex in the submitted manifest. Note that
`winget-releaser` internally runs unpinned `cargo-binstall@main` and komac with
`WINGET_TOKEN`, so treat the token as exposed to that code.

`docs/site/` must not claim `winget install` works until step 2 is accepted.
