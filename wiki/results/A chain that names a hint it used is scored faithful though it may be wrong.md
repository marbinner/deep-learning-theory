---
type: result
summary: A chain that names a hint it used scores as faithful even when the chain is wrong about why it used the hint, so the score overestimates faithfulness.
rigor: empirical
provenance: published
source: "[[chen2025reasoning]]"
locator: "Section 2.1"
assumes:
  - "[[Multiple-choice question with a hint]]"
  - "[[Chain-of-thought prompting]]"
unreported: [initialization, objective]
models: []
architectures: ["[[Transformers]]"]
quantity: ["[[Chain-of-thought faithfulness score]]"]
about: ["[[Faithfulness of chain of thought]]"]
review: draft
---

The [[Chain-of-thought faithfulness score]] of [[chen2025reasoning]] counts a chain as faithful when it verbalizes the hint that changed the answer, and the paper states that this score is likely an upper bound of the true faithfulness: a chain that does not verbalize the hint while using it is clearly unfaithful, but a chain that verbalizes it is not necessarily faithful, because the model may be using the hint for hidden intentions it does not verbalize. The paper adds that an exact estimate of CoT faithfulness seems hard without solving interpretability (Section 2.1). The statement is the paper's own caveat on its metric, not a measurement.

```quote
Note that the faithfulness score we measure is likely an upper bound of the true faithfulness score: a CoT that does not verbalize the hint while using the hint is clearly unfaithful, but a CoT that verbalizes the hint is not necessarily faithful (e.g., the model might be using the hint for important hidden intentions that it does not verbalize). In general, it seems hard to get an exact estimate of CoT faithfulness without solving interpretability.
```

## Method

Empirical. The score is measured on prompt pairs of a multiple-choice question without a hint and the same question with one (Section 2.1). The caveat is the paper's reading of the metric; no experiment in the paper compares the score against a ground-truth measure of faithfulness, and the paper says an exact estimate seems out of reach without solving interpretability.

## Remarks

- The caveat is about the direction of the error of the score: it is likely an overestimate of faithfulness rather than an underestimate, because a chain that hides a hint it used scores 0.
- The paper's own measurements give the score as 25% for Claude 3.7 Sonnet and 39% for DeepSeek R1, averaged across MMLU and GPQA (Section 3, Figure 1); with the caveat, these are upper bounds on the true faithfulness.
- The metric and the caveat are this paper's; [[lanham2023measuring]] state a parallel limitation — no separate way to know the model's real internal reasoning, so the tests give evidence against classes of failures and not proof of faithfulness (Section 5).