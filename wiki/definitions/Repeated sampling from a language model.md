---
type: definition
kind: procedure
summary: "Drawing many samples for one prompt independently, with the same prompt and the same sampling hyperparameters, and keeping all of them."
axis: algorithm
source: "[[brown2024large]]"
locator: "Section 5"
review: draft
---

**Repeated sampling from a language model** is the procedure that, for one prompt, draws a number of samples independently, each from the same model with the same prompt and the same sampling hyperparameters, and keeps every sample. The samples are not conditioned on one another, so the procedure produces a collection of candidate solutions rather than a single answer, and what is done with the collection is a further step.

```quote
In our experiments, we explore only a simple version of repeated sampling where all attempts to a problem are generated independently of one another using the exact same prompt and hyperparameters.
```

## Remarks

- The paper draws its samples at a positive temperature, which is the source of the variety among them, and it says that combining this with other, higher-level ways of making samples differ is left to future work ([[brown2024large]], Sections 1 and 5).
- The procedure alone fixes no way of choosing among the samples. Selection of the highest-scoring sample, majority voting and a proof checker are all rules for using the same collection, and they give different success rates from it ([[brown2024large]], Section 4).
- The compute that the procedure spends is the number of samples times the cost of one sample, so it grows linearly in the number of samples at a fixed model and response length.
