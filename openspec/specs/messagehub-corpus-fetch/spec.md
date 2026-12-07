# MessageHub corpus fetch Specification

## Purpose

Download a local snapshot of English sermon data for corpus evaluation and later import.

## Requirements

### Requirement: Save the English sermon inventory
The fetcher SHALL retrieve the English inventory from the MessageHub sermons endpoint and save its raw JSON to a user-selected output directory.

#### Scenario: Inventory is available
- **WHEN** MessageHub returns a successful inventory response with usable JSON
- **THEN** the fetcher saves the original response bytes as the inventory file

### Requirement: Save combined KJV sermon responses
The fetcher SHALL request the combined KJV endpoint for each selected inventory dateCode and save each successful JSON response in its own file. Users SHALL be able to limit the number of sermons for a sample run.

#### Scenario: Download a small sample
- **WHEN** the user sets a positive sample limit
- **THEN** the fetcher selects at most that many unique dateCodes and saves the successful sermon responses unchanged

### Requirement: Resume partial downloads
The fetcher SHALL reuse valid sermon files from the same output directory, retry missing or invalid files on subsequent runs, and report incomplete runs with a nonzero exit status.

#### Scenario: A sermon request fails
- **WHEN** a selected sermon returns an HTTP error or malformed JSON
- **THEN** the fetcher reports the dateCode as failed, preserves successful downloads, and returns a nonzero status

#### Scenario: Rerun with partial results
- **WHEN** a run finds valid files alongside missing or invalid files
- **THEN** only the missing or invalid sermon responses are fetched again

### Requirement: Restrict the TLS certificate bypass
The fetcher SHALL verify TLS certificates by default and SHALL permit disabling verification only through an explicit per-run option scoped to HTTPS requests to search.messagehub.info.

#### Scenario: Certificate validation fails
- **WHEN** a MessageHub certificate fails verification during a default run
- **THEN** the request fails and the fetcher reports the error

#### Scenario: The operator enables the bypass
- **WHEN** the operator supplies the explicit bypass option
- **THEN** verification is bypassed for MessageHub HTTPS requests and redirects cannot extend the bypass to another origin
