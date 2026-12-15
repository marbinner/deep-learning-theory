---
type: definition
kind: procedure
summary: "Sampling a sequence of revised answers from a language model, each conditioned on its previous attempts, instead of independently resampling the problem."
axis: algorithm
source: "[[snell2024scaling]]"
locator: "Section 6, Figure 5"
review: draft
---

**Sequential revisions of a language model** is the procedure that samples answers to one problem in sequence, each conditioned on the model's previous attempts, rather than drawing them independently. The procedure requires a model that can condition on its earlier answers and revise them; in the paper this is a PaLM 2-S* model fine-tuned on trajectories of incorrect answers followed by a correct answer ([[snell2024scaling]], Section 6.1).

```quote
Parallel sampling (e.g., Best-of-N) verses sequential revisions. Left: Parallel sampling generates N answers independently in parallel, whereas sequential revisions generates each one in sequence conditioned on previous attempts.
```

## Remarks

- The revision model is trained with up to four previous answers in context, and chains longer than four are sampled by keeping the most recent four revised responses ([[snell2024scaling]], Section 6.1).
- The paper reports that a naive revision can turn around 38% of correct answers into incorrect ones, so it selects among the sequence of revisions with majority voting or a verifier ([[snell2024scaling]], Section 6.1).
- At inference the model can therefore sample revisions of its own answers, which is a sequential procedure, distinct from [[Repeated sampling from a language model]], in which attempts are independent.
