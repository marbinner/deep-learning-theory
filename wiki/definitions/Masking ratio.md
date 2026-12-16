---
type: definition
kind: quantity
summary: "The fraction of the minimal units of an input, such as pixels, patches or tokens, that are masked and predicted."
source: "[[kong2023understanding]]"
locator: "Section 2.2"
review: draft
---

The **masking ratio** $r$ is the fraction of the minimal units of an input that are masked and predicted: the number of masked units divided by the total number of units. For an input divided into patches of patch size $s$, the units are the patches; for an independent random mask that hides each coordinate with probability $\rho$, the expected masking ratio is $\rho$.

```quote
Mask sampling: random masks $\mathbf{m}$ are sampled from a distribution $p_{\mathbf{m}}$ which is parameterized by the masking ratio $r$ (i.e., the ratio between the number of masked pixels and the number of all pixels) and patch size $s$ (i.e., the size of the minimal masking unit).
```

> [!notation]
> - $r$ — the masking ratio: the fraction of units masked.
> - $s$ — the patch size: the size of a minimal masking unit.
> - $\rho$ — the expected masking ratio of an independent Bernoulli mask, the probability that a coordinate is masked.

## Remarks

- The source defines the ratio on pixels when the minimal unit is a pixel; with patch masking the number of units is the number of patches, so the same ratio can refer to a different number of model inputs. [[medinamoreira2026hidden]] writes the expected masking ratio as $\rho$.
- In [[he2022masked]] and [[kong2023understanding]] the ratio is the fraction of patches removed from the encoder input. [[zhang2021inductive]] defines uniform masking as masking each input token with a fixed, uniform probability chosen as a hyperparameter.
