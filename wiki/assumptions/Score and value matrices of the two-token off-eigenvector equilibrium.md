---
type: assumption
axis: initialization
summary: "The causal self-attention flow has value matrix diag(8,3) and score matrix one of the three diagonal matrices A^(0), A^(1), A^(2) of Theorem 3.1."
source: "[[yi2026attention]]"
locator: "Theorem 3.1"
review: draft
---

In the [[Causal self-attention flow|causal self-attention flow]] of Theorem 3.1, the value matrix is

$$V = \operatorname{diag}(8, 3)$$

and the score matrix $A$ is one of the three diagonal matrices $A^{(0)}$, $A^{(1)}$, $A^{(2)}$ listed in the quote below. The theorem then extends to higher dimensions by appending distinct eigenvalues to $V$ and diagonal entries to $A$ ([[yi2026attention]]).

> [!notation]
> - $A^{(0)}, A^{(1)}, A^{(2)}$ — the three score matrices of Theorem 3.1.

```quote
#### Theorem 3.1 (Stable off-eigenvector clusters) .

Let $d=n=2$, $V=\operatorname{diag}(8,3)$, and let $A$ be any of

$$A_{0}=\operatorname{diag}\!\Big(0,\tfrac{25}{9}\log 2\Big),\qquad A_{1}=\operatorname{diag}\!\Big(\tfrac{1}{10},\tfrac{25}{9}\log 2-\tfrac{2}{5}\Big),\qquad A_{2}=\operatorname{diag}\!\Big(\tfrac{\log 2}{9},\tfrac{7\log 2}{3}\Big).$$
```

## Remarks

- The condition restricts the weight parameterization to the explicit matrices of Theorem 3.1; the initial configuration is restricted separately by [[Initial tokens in the basin of an off-eigenvector equilibrium]].
