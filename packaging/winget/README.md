# winget package

Yonder is `RMoura98.Yonder` in the [Windows Package Manager community repository](https://github.com/microsoft/winget-pkgs/tree/master/manifests/r/RMoura98/Yonder).
The manifests live there, not here.

## Automation

`.github/workflows/winget.yml` runs when a release is published (or manually via
*Run workflow*). It copies the newest manifest from `microsoft/winget-pkgs`,
fills in the new version, installer URL, checksum and date, and opens a pull
request there from the `RMoura98/winget-pkgs` fork. Microsoft's checks and a
moderator then decide when it goes live. Keep the fork: the workflow pushes its
branches to it.

It needs the repository secret `WINGET_TOKEN`. Without it, the workflow only
prints the manifests and a warning, and never fails the release.

To enable:

1. Create a [classic token](https://github.com/settings/tokens/new?scopes=public_repo&description=Yonder%20winget)
   with only the `public_repo` scope. Fine-grained tokens can't open pull
   requests in Microsoft's repository.
2. Save it under *Settings > Secrets and variables > Actions > New repository
   secret*, named `WINGET_TOKEN`.

When the token expires, create a new one and replace the secret.
