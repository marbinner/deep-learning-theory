---
type: assumption
summary: "The masked autoencoder has a linear activation, no ridge penalty, and minimises the loss averaged exactly over masks."
axis: objective
source: "[[medina2026hidden]]"
locator: "Assumption E.1 and Section 3"
review: draft
---

For the masked objective of the [[Heteroskedastic spiked covariance model|heteroskedastic spiked model]], the activation is linear, the ridge coefficient is zero, and the loss is averaged exactly over masks (the dynamic masking objective).

```quote
For the masked objective (3), we likewise consider a linear activation, set $\lambda_{R}=0$, and average over masks.
```

> [!notation]
## Remarks

- The exact mask average is the limit of infinitely many masks per sample; a finite collection of masks per sample is the static or finite-$K$ protocol (Section 2 of [[medina2026hidden]]).
- The source collects this along with the model and coordinate-noise conditions in Assumption E.1; this note isolates the condition on the objective.
