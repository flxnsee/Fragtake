# Security

## Report a vulnerability

Use [GitHub's private reporting form](https://github.com/flxnsee/Fragtake/security/advisories/new). Keep security reports out of public issues and pull requests.

Include the affected commit or release, what you expected, what happened and the shortest steps that reproduce it. Include the Windows and CS2 versions if the problem involves playback. A small synthetic example is preferable to a match recording.

Remove credentials, player identifiers, local paths and voice data from any evidence you share. If you exposed a token, revoke it immediately. Removing it from a file does not revoke it.

## Supported versions

Fragtake has no published release yet. Report problems against the latest commit on `main`. Include the original commit if the problem only affects an older revision.

## Reviewing changes

Before approving a workflow from a fork, inspect the workflow files and any scripts they run. Keep untrusted demos and game binaries off hosted runners. Run playback tests locally with files you have permission to use.
