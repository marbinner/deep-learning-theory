---
type: definition
kind: object
summary: "A code repository with failing unit tests, in which an agent is asked to implement functionality so that the whole suite passes."
axis: [data, objective]
source: "[[baker2025monitoring]]"
locator: "Section 2"
review: draft
---

An **agentic coding environment** is a small code repository with a suite of unit tests, some of which fail, together with the instruction to the agent to implement the missing functionality so that the whole suite passes. The agent acts by writing commands and patches, and its reward is computed from the state of the repository at the end of the episode.

```quote
In these environments the agent is tasked with implementing new functionality such that all unit tests pass.
```

## Remarks

- The source distinguishes environments in which the agent may edit the tests and the testing framework, which makes simple exploits available, from environments in which it may not ([[baker2025monitoring]], Section 2 and Section 3.1). The definition above leaves that open, and a result that needs the weaker environment says so.
