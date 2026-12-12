---
type: assumption
summary: The objective is regularized by a forward Kullback-Leibler divergence from the full-size model, used for the 60-billion-token uptraining.
axis: objective
source: "[[bae2025]]"
locator: "Section 3.6"
review: draft
---

The objective includes a forward Kullback-Leibler divergence from the full-size model, used together with the 60-billion-token extended uptraining.

```quote
We further enhanced the performance of our low-rank models by introducing two techniques: uptraining on an extended corpus and knowledge distillation from the full-sized model. Specifically, we increased the number of uptraining tokens from 0.5% to 2% of the total 3 trillion tokens used for pretraining Gemma models, resulting in a total of 60 billion tokens. Additionally, we regularized the losses using a forward Kullback-Leibler divergence (Hinton et al., 2015; Kim and Rush, 2016), which exhibited the best performance gains among the examined distillation losses.
```

## Remarks

The condition fixes the distillation loss and the 60-billion-token uptraining it is used with; it does not fix the architecture or the initialization. The source says the loss was chosen among several distillation losses as the one with the best performance gains.
