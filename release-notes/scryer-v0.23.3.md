# Scryer 0.23.3 release notes

These changes are relative to v0.23.2.

## Highlights

- **Rules that failed with "native evaluation nesting exceeds limit 64" evaluate again.** In 0.23.2 a rule built from a chain of helper rules, such as the TRaSH Guides group reputation rule, could fail to evaluate. A downloaded file was then held for review with "post-download rule failed to evaluate". Rules evaluate as they did in 0.23.1.

## Upgrade notes

- An import that 0.23.2 held for review because of this error stays held until it is imported or dismissed by hand.
