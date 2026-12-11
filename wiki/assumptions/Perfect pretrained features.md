---
type: assumption
summary: The pretrained feature extractor equals the true one up to a rotation, so its distance to it is zero.
axis: initialization
implies: ["[[Pretrained feature extractor close to the true one]]"]
source: "[[kumar2022fine]]"
locator: "Proposition 3.7"
review: draft
---

The pretrained extractor equals the true one up to a rotation: $\Phi_0 = U \Phi^\star$ for some rotation matrix $U$. Its [[Feature extractor distance|distance]] to the true extractor is then zero.

```quote
Suppose we have perfect pretrained features $B_{0}=UB_{\star}$ for some rotation $U$.
```

> [!notation]
> - $U$ — a rotation matrix.
> - $\Phi_0$ — the pretrained feature extractor.
> - $\Phi^\star$ — the true feature extractor.
> - $v$ — the linear head.

## Remarks

- The source uses this condition for the results that contrast a random head with a linear-probed head, where it can compute the trajectory exactly.
- A rotation changes the head but not the features: $\Phi_0^\top v = \Phi^{\star\top}(U^\top v)$ for any head $v$.