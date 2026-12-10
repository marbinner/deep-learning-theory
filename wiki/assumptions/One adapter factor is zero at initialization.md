---
type: assumption
axis: initialization
summary: One of the two adapter factors is initialized at zero and the other is initialized non-zero, so the adapter starts at zero but the zero factor is not a saddle point of both.
source: "[[hayou2024lora]]"
locator: "Section 3.1"
review: draft
---

One of the two factors of the low-rank adapter is initialized at zero, and the other is initialized non-zero with the scaling that keeps the adapted output finite as the width grows. The product is therefore zero at the start of finetuning, but the gradient with respect to the zero factor is not zero after the first step.

```quote
With LoRA, we generally want to initialize the product $ba^{\top}$ to be $0$ so that finetuning starts from the pretrained model. This implies at least one of the weights $a$ and $b$ is initialized to $0$. If both are initialized to $0$, it is trivial that no learning occurs in this case since this is a saddle point. Thus, we should initialize one of the parameters $a$ and $b$ to be non-zero and the other to be zero.
```

## Remarks

- The paper considers two schemes: the second factor zero and the first of variance of order one over the width, or the first factor zero and the second of variance of order one (Section 3.1).
- The condition is what the paper's analysis assumes; it is also what the original low-rank adaptation does, with the second factor initialized at zero and the first from a Gaussian ([[hu2021lora]], Section 4.1).
