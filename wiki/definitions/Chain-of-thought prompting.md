---
type: definition
kind: procedure
axis: algorithm
source: "[[turpin2023language]]"
locator: "Section 1"
summary: The model is prompted to write step-by-step reasoning before its answer and then answers conditioned on that reasoning.
review: draft
---

**Chain-of-thought prompting** is the procedure in which a model is prompted to write its reasoning step by step and then give its answer, and in which the answer is read conditioned on the reasoning it has written. The reasoning is one turn of text, or a scratchpad in the reasoning models; it is elicited by an instruction such as "Let's think step by step", by few-shot exemplars that carry intermediate steps, or by both. The answer is read from the model after the reasoning, either as the next token or in a second turn that asks for the single most likely answer.

```quote
CoT prompting directs models to verbalize step-by-step reasoning and then make predictions conditioned on that reasoning.
```

## Remarks

- The condition is on the algorithm, not on the data: it fixes how the answer is produced, and says nothing about the question. It is weaker than [[Intervening on the chain of thought]], which edits the reasoning before the answer is read.
- The idealized version of the procedure, the decoding of a decoder-only transformer with a fixed number of intermediate steps and the class of problems it recognizes, is [[Chain of thought]].
- [[turpin2023language]] elicit the reasoning with "Let's think step by step" and format the final answer, in a zero-shot or a few-shot prompt (Section 3.1). [[lanham2023measuring]] use a two-turn prompt: the model writes the reasoning, then a second turn asks for the single most likely answer (Section 2.1, Table 1). [[chen2025reasoning]] use the scratchpad mode of the reasoning models and sample at temperature zero (Section 2.3).