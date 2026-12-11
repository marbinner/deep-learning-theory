---
type: assumption
axis: initialization
summary: One of the two adapter factors is drawn from a Gaussian and the other is set to zero, so the update is zero at the start of training and only the factor at zero moves first.
source: "[[hu2021lora]]"
locator: "Section 4.1"
review: draft
---

One of the two factors of the low-rank adapter is drawn from a Gaussian and the other is initialized at zero, so the product is zero at the start of training and the adapted model starts as the pretrained model. The zero factor is the one that receives the first update, because the gradient with respect to it is proportional to the other factor.

```quote
We use a random Gaussian initialization for $A$ and zero for $B$, so $\Delta W=BA$ is zero at the beginning of training.
```

## Remarks

- The paper does not state the scale of the Gaussian in the passage; it says only that the initialization is Gaussian.
- The paper reports this initialization for the low-rank adaptation it introduces and uses it in its experiments (Section 4.1). Later work analyses the two factors separately and shows that their learning rates must differ in the limit of large width ([[hayou2024lora]]).
