---
type: assumption
summary: "Each model is initialized independently at random, so that models trained on the same data and architecture differ in their initial parameters."
axis: initialization
source: "[[gurnee2024universal]]"
locator: "Section 1"
review: draft
---

Each model in a comparison is initialized independently at random, so that models trained on the same data with the same architecture differ in their initial parameters. The comparison holds the data and the architecture fixed and varies this initialization: the models are trained from different random seeds, and the question is which of their features and circuits coincide.

```quote
In this work, we study the universality of individual neurons across GPT2 language models (Radford et al.,, 2019) trained from five different random initializations (Karamcheti et al.,, 2021).
```

## Remarks

- The condition does not fix the distribution of the initialization; it fixes only that the initializations are drawn independently. A result that needs a specific distribution states it in its text, as [[Gaussian initialization of a fully connected network]] does.
- [[chughtai2023toy]] trains four independent seeds of each of its models; [[gurnee2024universal]] trains five. Both vary the initialization while holding the data and the architecture fixed.