---
type: assumption
summary: The inputs of the deep ReLU network are bounded by a fixed constant.
axis: data
source: "[[zhu2023benign]]"
locator: "Assumption 1"
review: draft
---

The data is bounded: there is a constant $C_{\mathrm{norm}}$ such that $\lVert x \rVert_2 \le C_{\mathrm{norm}}$ for the data the network is trained on.

```quote
We assume that the data is bounded, i.e. there is a constant $C_{\text{norm}}$ that satisfies $\|\bm{x}\|_{2}\leq C_{\text{norm}}$.
```

> [!notation]
> - $C_{\mathrm{norm}}$ — the bound on the norm of the inputs; the source writes it `C_{\text{norm}}`.

## Remarks

- This is Assumption 1 of [[zhu2023benign]]; its Theorem 1 holds under it together with Assumption 2, the separation of the neural tangent kernel between the classes.
- The source credits the assumption to Du and colleagues (2019a) and Allen-Zhu and Li (2019b).
- The source writes the input in bold and the norm with `\|`; this wiki writes them upright and $\lVert \cdot \rVert$.