---
type: assumption
summary: The target is a continuous function on the cube with finite Barron norm, so a two-layer network represents it at a cost bounded by that norm.
axis: target
source: "[[e2021barron]]"
locator: "Section 2.1"
review: draft
---

The target $f^\star$ is a continuous function on the cube $[0,1]^d$ that lies in the [[Barron norm (definition)|Barron space]]: it admits the representation $f^\star(x) = \int a \, \varphi(w^\top x + c) \, \rho(\mathrm{d}a, \mathrm{d}w, \mathrm{d}c)$ for some probability distribution $\rho$ over the triples $(a, w, c)$, and its Barron norm $\lVert f^\star \rVert_{\mathrm{B}}$ is finite. The statement that uses the assumption fixes the dimension; the norm only has to be finite, and the bound of that statement is stated in terms of it.

```quote
Barron spaces $\mathcal{B}_{p}$ are defined as the set of continuous functions that can be represented by (1) with finite Barron norm.
```

## Remarks

- The assumption says how a target is built from single ReLU units, not how smooth it is: a single ReLU unit has a corner and a finite Barron norm. This is why the rate it gives does not depend on the input dimension.
- The Barron norm of a target may grow with the dimension; what does not depend on the dimension is the exponent of the rate and the constant in front of the norm.
- The source's space is the set of continuous functions with finite Barron norm, and the domain is fixed to the cube (Section 1).
