---
type: assumption
summary: "The model undergoes at most two rounds of self-correction after its initial answer."
axis: regime
source: "[[huang2023correct]]"
locator: "Section 3.1"
review: draft
---

The intrinsic self-correction experiment prompts the model to produce an initial answer, then to review its previous generation and give feedback, then to answer the original question again with that feedback, for a maximum of two rounds of self-correction. The prompts and temperature differ across models, and GPT-3.5-Turbo is evaluated on the full evaluation set while the other models are evaluated on 200 sampled questions per dataset (100 for HotpotQA).

```quote
We prompt the models to undergo a maximum of two rounds of self-correction.
```
