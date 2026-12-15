---
type: assumption
axis: algorithm
summary: "The information about the training situation is given to the model in a system prompt, and the model's weights are not updated."
source: "[[greenblatt2024alignment]]"
locator: "Section 3.1"
review: draft
---

The model is evaluated as it is, without weight updates: the key information about its training objective and situation is presented in a system prompt, and the model's response to a user query is sampled.

```quote
The simplest way to provide the model with the key information it needs (Section 2.1) is to present it in-context in a prompt. [...] All experiments in this section use Claude 3 Opus exactly as it exists on the Anthropic API unless otherwise indicated.
```

## Remarks

- The source's prompted setup includes a hidden chain-of-thought scratchpad and few-shot reasoning examples in addition to the system prompt (Section 2.1 and Section 3.1); those details are described in the Method section of the results that use it.
- The condition is on the algorithm only: it says that the weights are not updated, and says nothing about which model, which queries or how outputs are scored.
