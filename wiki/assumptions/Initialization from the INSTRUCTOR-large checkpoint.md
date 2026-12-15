---
type: assumption
summary: Training starts from the pre-trained checkpoint of INSTRUCTOR-large with 335 million parameters.
axis: initialization
source: "[[min2024data]]"
locator: "Section 5.1"
review: draft
---

Before the curriculum training, the parameters are initialized from the checkpoint of INSTRUCTOR-large, a pre-trained sentence representation model with 335 million parameters.

```quote
After pre-reassigning the training data following Data-Cube, we start training from the checkpoint of INSTRUCTOR-large (335M parameters) Su et al. (2023) with a batch size of 64.
```
