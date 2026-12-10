---
type: assumption
summary: The head starts from a standard random draw, or from zero, rather than from a fitted or true head.
axis: initialization
source: "[[kumar2022fine]]"
locator: "Section 3.1"
review: draft
---

The head $v_0$ starts from a standard random initialization, for example $v_0 \sim \mathcal{N}(0,\sigma^2 I_\kappa)$, or from zero.

```quote
In practice, the head parameter $v_{0}$ is initialized randomly—our results hold for any standard random initialization (Glorot & Bengio, 2010), for example $v_{0}\sim\mathcal{N}(0,\sigma^{2}I)$ for any $\sigma^{2}$, or zero initialization where $v_{0}=0$.
```

> [!notation]
> - $\kappa$ — the number of pretrained features.
> - $v_0$ — the head at initialization.

## Remarks

- The source notes that the alignment error of the head, which its lower bound contains, is usually large under this initialization, and that initializing the head by linear probing is what reduces it.
- The condition does not say that the head is badly aligned; the bound of [[Out-of-distribution error of fine-tuning is bounded below by feature distortion]] holds for every such initialization and contains the alignment error.