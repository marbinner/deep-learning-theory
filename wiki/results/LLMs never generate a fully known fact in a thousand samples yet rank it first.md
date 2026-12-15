---
type: result
summary: In 7.2% of questions on average, a model never generates the gold answer in 1,000 sampled attempts and assigns it probability below 0.01, yet a linear probe on hidden states ranks it above every sampled incorrect answer.
rigor: empirical
provenance: published
source: "[[gekhman2025inside]]"
locator: "Section 4.2, Figure 3"
assumes:
  - "[[Closed-book QA with a scored answer pool]]"
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
models: []
about: ["[[Separating ignorance from retrieval failure]]"]
review: draft
---

On the same setup as [[An internal probe ranks answers above any probability-based scorer]], the gold answer is added to the candidate set by hand in the questions where 1,000 sampled attempts never produced it. When it is added, the internal probe's perfect-knowledge score (every correct answer ranked above every incorrect one) often moves from 0 to 1. The source counts the questions meeting all three conditions — no correct answer sampled in 1,000 attempts, probability of the gold answer below $0.01$, and perfect internal ranking — and finds them on average in $7.2\%$ of the questions, and in $9\%$ of the questions the probe ranks the gold answer above every incorrect candidate although the model never generated it. The source reads this as an extreme case of hidden knowledge and as a limitation of generation guided by next-token probabilities: many popular decoding methods that follow those probabilities will rarely produce an answer the model ranks last.

```quote
On average, these cases occur in $7.2\%$ of the questions, demonstrating that they are not just rare cases with negligible impact. This finding highlights a fundamental limitation in the generation process of LLMs.
```

## Method

As in [[An internal probe ranks answers above any probability-based scorer]], with the candidate set split into the sampled answers and the manually added gold answer, and the comparison of perfect-knowledge scores under the two conditions read from Figure 3 and the text of Section 4.2.

## Remarks

- This is the measurement closest to the question this page asks: it separates "the model does not have the answer" from "the model has the answer but its generation never reaches it", on the same question, with the same model. What it does not measure is whether any change to the question — a rephrasing, a follow-up — moves the generation onto the answer the probe ranks first; the source suggests decoding that takes internal signals into account as a direction, and does not test rephrasing.
- The three conditions are the source's own definition of the extreme cases; the $7.2\%$ is an average over the models and relations of the study.
- The probe is trained per setup as described in [[An internal probe ranks answers above any probability-based scorer]], so the ranking of the gold answer is a measurement made with labels of other questions, not with the gold answer of the question itself.