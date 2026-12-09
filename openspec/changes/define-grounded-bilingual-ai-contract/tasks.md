# Tasks

## 1. Define the question and bilingual answer contract

- [x] 1.1 Document the `POST /api/v1/questions` request, validation limit, success fields, language tags, and bilingual response example; verify the example conforms to the spec delta.
- [x] 1.2 Define typed answer claims and citation references; verify all response citation fields align with the existing local-sermon-api citation contract.

## 2. Define evidence and usage outcomes

- [x] 2.1 Document answered, no-evidence, and insufficient-evidence behavior, including exact-quote semantics and explicit no-support messages; verify each outcome has an observable response contract.
- [x] 2.2 Document token availability, cost estimate availability, shared cap state, and pre-invocation budget rejection; verify the no-invocation case reports no incurred cost.

## 3. Define failures and validate the delta

- [x] 3.1 Specify invalid-input, missing-configuration, timeout, malformed-output, and model-failure status codes and error codes; verify they use the existing error envelope and do not expose provider internals.
- [x] 3.2 Run `openspec validate define-grounded-bilingual-ai-contract` and resolve any reported artifact or scenario errors.
