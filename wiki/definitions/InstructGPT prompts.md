---
type: definition
kind: object
summary: "Prompts drawn from a broad range of natural-language instructions describing different language-model tasks, as in the InstructGPT environment."
axis: data
source: "[[gao2023scaling]]"
locator: "Section 2"
review: draft
---

The **InstructGPT prompts** are prompts drawn from a broad range of natural-language instructions that describe different language-model tasks. The policy generates a response to each prompt, and a reward model scores the response. The setting is the one used for InstructGPT.

```quote
The prompts are drawn from a broad range of natural language instructions describing different language model tasks.
```

## Remarks

- The source uses this prompt distribution in all of its experiments, for the reinforcement-learning runs and for best-of-n sampling alike ([[gao2023scaling]], Section 2).
