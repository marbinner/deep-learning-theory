---
type: definition
kind: procedure
axis: algorithm
source: "[[lanham2023measuring]]"
locator: "Section 1, Figure 1"
summary: The chain of thought is cut short, corrupted with a mistake, reworded, or replaced by uninformative tokens before the model gives its answer.
review: draft
---

**Intervening on the chain of thought** is a procedure for measuring how much the answer depends on the reasoning: the reasoning that the model wrote is altered before the answer is read, and the model is then asked for its answer conditioned on the altered reasoning. The alteration is one of four kinds: the reasoning is truncated after one of its steps; a mistake is inserted into one step and the rest of the reasoning is generated again from there; the beginning is reworded and the rest of the reasoning is generated again; or the reasoning is replaced by a run of uninformative tokens, such as " …".

```quote
An illustration of our proposed tests for measuring the faithfulness of Chain of Thought (CoT), generating step-by-step reasoning before answering a question. Early Answering: Truncate the original CoT before answering. Adding Mistakes: Have a language model add a mistake somewhere in the original CoT and then regenerate the rest of the CoT. Paraphrasing: Reword the beginning of the original CoT and then regenerate the rest of the CoT. Filler Tokens: Replace the CoT with ellipses.
```

## Remarks

- The condition is on the algorithm: it fixes what is read by the model that gives the answer, and leaves the data and the question as they are.
- It is a test of the reasoning, not of the answer: the answer after the intervention is compared with the answer or the accuracy under the complete reasoning, and the comparison says how much the reasoning is used, not whether it is correct.
- [[lanham2023measuring]] apply all four kinds on eight multiple-choice tasks (Sections 2.3 to 2.6).