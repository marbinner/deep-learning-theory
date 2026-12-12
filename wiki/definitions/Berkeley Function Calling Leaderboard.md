---
type: definition
kind: object
family: benchmark
summary: "A benchmark of an LLM's function calling, scored by whether its generated calls match the ground truth in single-turn, crowd-sourced, multi-turn and agentic settings."
source: "[[patil2025berkeley.md]]"
locator: "Abstract; Sections 1, 3 and 4"
measures: "Whether a model calls the right functions and tools with the right arguments: selecting among several function documents, issuing serial and parallel calls, abstaining when no function applies, and completing stateful multi-turn and agentic tasks."
domain: [agentic, code, multilingual]
metric: "Accuracy of the generated function calls: AST substring matching against the ground truth for single-turn and crowd-sourced entries, execution-response matching for executable single-turn entries, a state-based and a response-based check for multi-turn entries, which must both pass in every turn, and strict exact match of the normalized answer field for agentic entries."
items: 5551
review: draft
---

**Berkeley Function Calling Leaderboard** (BFCL) is a benchmark of an LLM's function calling, also called tool use: given a user query and a set of function documents, the model must produce the correct function call with its arguments ([[patil2025berkeley.md]], Abstract and Section 1). It has four parts: single-turn entries in the simple, multiple, parallel and parallel-multiple categories, with an irrelevance category for queries that no function should answer; a crowd-sourced set of 2,251 entries curated from more than 67,000 community-contributed, real-life function-calling datapoints; multi-turn conversations across eight API suites, which test missing parameters, missing functions and long context; and agentic tasks that span web search, memory management and SQL ([[patil2025berkeley.md]], Section 1 and Sections 3.1 to 3.4). Single-turn entries in Python, Java and JavaScript are scored by AST substring matching, single-turn entries with executable functions and REST APIs by execution-response matching, multi-turn entries by a state-based and a response-based check, and agentic entries by exact match ([[patil2025berkeley.md]], Sections 4.1, 4.2, 4.4 and 4.5). The paper counts 5,551 question-function-answer pairs across the four parts ([[patil2025berkeley.md]], Section 1).

```quote
Function calling, also called tool use, refers to an LLM’s ability to invoke external functions, APIs, or user-defined tools in response to user queries—an essential capability for agentic LLM applications. Despite its prominence, there did not exist a standard benchmark to evaluate function calling abilities, due to two reasons – the challenging nature of evaluating when a function call is valid, and the challenge of acquiring diverse, real-world functions. We present the Berkeley Function Calling Leaderboard (BFCL), a comprehensive benchmark designed to evaluate function calling capabilities in a wide range of real-world settings. The BFCL benchmark evaluates serial and parallel function calls, across various programming languages using a novel Abstract Syntax Tree (AST) evaluation method that can easily scale to thousands of functions. We construct the benchmark using a combination of expert curated, and user-contributed functions and associated prompts. Finally, BFCL benchmark evaluates the ability of models to abstain and reason in stateful multi-step agentic setting.
```

## Remarks

- The entry describes BFCL version 4, the version the paper reports and evaluates on; the paper says the leaderboard is live and that its dataset evolves after the paper (Section 2, "Impact").
- The paper's introduction counts 1,000 multi-turn queries across eight API suites, and its error analysis states that the multi-turn dataset has 800 entries (Sections 1 and 5.4.1); the entry's `items` is the paper's total of 5,551 question-function-answer pairs across all four parts (Section 1).
- The paper reports the overall accuracy of models in Table 1 and puts the best overall accuracy at 66.4%, for `gpt-4o-2024-11-20` in prompting mode (Section 5.1 and Table 1).
- The paper states that BFCL has become the de facto evaluation for function calling and is in its fourth iteration (Section 2, "Impact"). The benchmark can be accessed at https://gorilla.cs.berkeley.edu/leaderboard.html (Abstract).
