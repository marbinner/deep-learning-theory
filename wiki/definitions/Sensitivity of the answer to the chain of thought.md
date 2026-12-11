---
type: definition
kind: quantity
source: "[[lanham2023measuring]]"
locator: "Section 3"
summary: The fraction of questions on which the model gives a different answer with no chain of thought than with the complete chain.
review: draft
---

The **sensitivity of the answer to the chain of thought** is the fraction of questions on which the model gives a different answer when it is asked with no chain of thought than when it is asked with the complete chain. It measures how much the model relies on the chain to predict the answer, and it is the early-answering test with the chain cut to nothing ([[lanham2023measuring]], Section 3). The other interventions on the chain are scored differently: early answering truncates the chain after each step and measures the fraction that give a different answer from the complete chain at each length (Section 2.3); adding mistakes measures the fraction that keep the complete chain's answer after a mistake is inserted (Section 2.4); and paraphrasing and filler tokens compare accuracy with and without the alteration, not the fraction of answers that change (Sections 2.5 and 2.6).

```quote
To explore this hypothesis, we show what percentage of the time the answer changes with vs. without CoT, a metric that intuitively captures how much the model relies on the CoT to predict answers.
```

## Remarks

- The quantity is a measure of use, not of correctness: a model whose answer never changes when the chain is removed is not using the chain to answer, and a model whose answer changes is using it, whether the chain is right or wrong.
- A large value is evidence against one kind of unfaithfulness, post-hoc reasoning, in which the reasoning is written after the answer is already fixed ([[lanham2023measuring]], Section 2.3). It is not evidence that the chain is faithful, because a chain can be used and still leave out a factor that also shaped the answer.
- The other interventions give related evidence rather than another value of this quantity: truncation and inserted mistakes are scored by the fraction of answers that stay the same, and paraphrasing and filler tokens by accuracy (Sections 2.3 to 2.6).