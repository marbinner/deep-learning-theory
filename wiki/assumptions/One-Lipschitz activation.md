---
type: assumption
summary: Every nonlinearity of the network is one-Lipschitz.
axis: architecture
implies: ["[[Lipschitz continuous activation]]"]
source: "[[bubeck2023universal]]"
locator: "Section 3"
review: draft
---

Every nonlinearity of the network has [[lipschitz constant]] at most one: it changes by at most the change of its argument.

```quote
as well as $1$-Lipschitz non-linearities $\sigma_{j,\ell}$ and scalar biases $b_{j,\ell}$ for each $(j,\ell)$ satisfying $\ell\in|\mathcal{L}_{j}|$.
```

## Remarks

- The constant one is what the parametrization bound of the source's Lemma 3.1 uses: a larger constant of the activation would enter that bound raised to the depth.
- The paper also fixes the nonlinearities and the architecture, in the sense that each matrix entry is either always zero or else variable; this note records only the bound on the constant of the nonlinearity.
