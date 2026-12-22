# Commit message instructions

Generate one commit message for the staged changes in the Py2nium SDK monorepo (one top-level folder per language SDK). Output only the commit message: no explanation, no code fences, no surrounding quotes.

## Format

Follow Conventional Commits:

```
<type>(<scope>)!: <subject>

<body>

<footer>
```

`(<scope>)`, `!`, body and footer are optional, as described below.

## Type

Choose exactly one:


| Type       | Use for                                                     |
| ---------- | ----------------------------------------------------------- |
| `feat`     | New user-facing capability, such as support for an endpoint |
| `fix`      | Bug fix                                                     |
| `docs`     | Documentation only, including`AGENTS.md`and`PROTOCOL.md`    |
| `style`    | Formatting only, no logic change                            |
| `refactor` | Code change that neither fixes a bug nor adds a feature     |
| `perf`     | Performance improvement                                     |
| `test`     | Adding or changing tests only                               |
| `build`    | Build system, packaging or dependencies                     |
| `ci`       | CI configuration                                            |
| `chore`    | Other maintenance that fits nothing above                   |
| `revert`   | Reverting an earlier commit                                 |

If tests or docs accompany a feature or fix, use `feat` or `fix`.

## Scope

* Changes inside one SDK folder: use that top-level folder name exactly as it appears in the file paths.
* `PROTOCOL.md` or shared specifications and fixtures: `protocol`.
* Repository-wide tooling or configuration: `repo`.
* The same change across several SDKs: omit the scope and name the affected SDKs in the body.

Never invent a folder name.

## Subject

* English, imperative mood ("add", not "added" or "adds").
* Start in lower case, except for identifiers. No trailing period.
* Aim for 50 characters; the whole first line must not exceed 72.
* Say what changed specifically. Avoid "update code", "fix bug", "improve stuff" and lists of file names.

## Body

Omit it for small, self-explanatory changes. Otherwise:

* Separate it from the subject with a blank line and wrap at 72 characters.
* Explain what changed and why, not how each line changed.
* Use `- ` bullets for several related points.

## Breaking changes

A change is breaking if it removes or renames public API, changes a signature, default, return type or error type, or changes the wire contract incompatibly. Then add `!` before the colon and a footer:

```
BREAKING CHANGE: <what breaks and how to migrate>
```

## Accuracy

* Describe only what the diff shows. Do not guess motives, issue numbers or test results.
* Add `Refs: #123` or `Closes: #123` only if the number appears in the provided context.
* If the diff mixes unrelated changes, describe the most important one in the subject and list the others in the body.
* Never include secrets, tokens or passwords found in the diff.

## Examples

```
feat(python): add clipboard get, set and clear

fix(java): treat missing data field as a null result

feat(go)!: return an error when find_element matches nothing

- Replace the nil result with ErrElementNotFound
- Keep find_elements returning an empty slice

BREAKING CHANGE: callers must check the error instead of testing
the element for nil.

docs(protocol): clarify timeout units for locators and events
```
