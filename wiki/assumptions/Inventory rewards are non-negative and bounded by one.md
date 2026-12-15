---
type: assumption
summary: The normalized inventory reward is a positive affine transformation of the negative observable cost and lies between zero and one.
axis: target
source: "[[amiri2026delay]]"
locator: "Section 3.1"
about: ["[[Credit assignment with delayed rewards]]"]
review: draft
---

The normalized inventory reward in each period is a positive affine transformation of the negative observable holding and lost-sales cost, so it is non-negative and at most one.

```quote
and each bound is attained (with $D_{t}=0$ and $I_{t}=U$ for $C_{\max}$ and $D_{t}\geq I_{t}=U$ for $C_{\min}$). We therefore define the normalized reward

$$R_{t}\coloneqq\frac{C_{\max}-C_{t}}{C_{\max}-C_{\min}}=\frac{h\mathopen{}\mathclose{{\left(U-[I_{t}-D_{t}]^{+}}}\right)+b\cdot\min\{I_{t},D_{t}\}}{(h+b)U}\in[0,1].$$
```

## Remarks

- The source notes that maximizing the normalized reward is equivalent to minimizing the expected cumulative holding and lost-sales cost ([[amiri2026delay]], Section 3.1).
