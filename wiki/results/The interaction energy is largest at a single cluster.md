---
type: result
summary: "Over all probability measures on the sphere, the interaction energy has the uniform measure as its unique global minimizer and the point masses as its global maximizers."
rigor: proved
kind: proposition
provenance: published
source: "[[geshkovski2025mathematical]]"
locator: "Proposition 3.4"
uses: ["[[Interaction energy of a token configuration]]"]
quantity: ["[[Interaction energy of a token configuration]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $\beta > 0$ and $d \ge 2$. Among all probability measures on the unit sphere, the [[interaction energy of a token configuration]] has a unique global minimizer, the uniform measure, and every global maximizer is a point mass at some point of the sphere.

```quote
Let $\beta>0$ and $d\geq 2$. The unique global minimizer of $\mathsf{E}_{\beta}$ over $\mathcal{P}(\mathbb{S}^{d-1})$ is the uniform [...] Any global maximizer of $\mathsf{E}_{\beta}$ over $\mathcal{P}(\mathbb{S}^{d-1})$ is a Dirac mass $\delta_{x^{*}}$ centered at some point $x^{*}\in\mathbb{S}^{d-1}$.
```

## Proof

In the source, Proposition 3.4: the interaction energy is expanded in Gegenbauer polynomials, and the sign of every coefficient beyond the constant one gives the result; the source uses a criterion from an earlier paper and gives the expansion in full.

## Remarks

- The statement is about all probability measures, not about configurations of finitely many tokens. The source notes that among measures with $N$ atoms many global minima appear, which are the optimal configurations of points on the sphere discussed in its Section 9.1. The two views therefore differ, and this statement is not one about $N$ tokens.
- It names no model system or architecture: it is a statement about the energy functional alone, and it holds for no network. The energy is the one that [[The interaction energy increases along the self-attention flow]] shows the flow to ascend.
