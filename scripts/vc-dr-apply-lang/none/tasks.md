| bump | sets the version in `version.toml` ([Suffix scheme](agent-data/versioning.md#suffix-scheme)) | first, at each commit of a cycle | edit `version.toml` |
| validate | checks the config and the markdown's links | before each review, and before every commit | `vc config check`, then `vc markdown check` |
| validate fast | checks the config | while a review iterates | `vc config check` |
