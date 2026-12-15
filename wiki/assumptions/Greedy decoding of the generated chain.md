---
type: assumption
summary: The chain of thought is generated greedily at temperature zero in the source's primary setting; the source also reports stochastic decoding at temperature 0.7 as a robustness check.
axis: algorithm
source: "[[firke2026cascade]]"
locator: "Section 4"
review: draft
---

In the source's primary setting the chain of thought is generated greedily: at every step the model emits its most likely next token, at temperature zero, with no sampling from its distribution. The generation is deterministic, so the same problem and the same prefix give the same chain every time; the injected chain is generated from the corrupted prefix, so the two chains share every token up to the injected step and differ from it on.

```quote
#### Decoding.
Primary: greedy ($T{=}0$). Robustness: stochastic ($T{=}0.7$) on MATH Level 4–5.
```

## Remarks

- The condition is the primary decoding of [[firke2026cascade]]; the same source also reports the effect under stochastic decoding at temperature 0.7, which amplifies it ([[The self-excitation ratio of step errors in a chain of thought]], Remarks).
- A statement that holds under greedy decoding says nothing about sampling: [[Reasoning models recover from interventions on their chain of thought]] samples eight continuations per intervened chain and does not hold under this condition.