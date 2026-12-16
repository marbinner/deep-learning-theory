---
type: assumption
summary: The normalized measurement operator preserves the Frobenius norm of every matrix of rank at most twice the target rank plus one, with a very small constant.
axis: data
source: "[[jin2023understanding]]"
locator: "Definition 3.2 and Assumption 3.1"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

The measurement operator $\mathcal{A}$ of [[Matrix factorization regression|matrix sensing]], normalized as $[\mathcal{A}(Z)]_i = \frac{1}{\sqrt{k}} \langle A_i, Z \rangle$, satisfies the $(2r_\star + 1, \delta)$-restricted isometry property: for every matrix $Z \in \mathbb{R}^{D \times D}$ of rank at most $2r_\star + 1$,

$$(1 - \delta) \lVert Z \rVert_{\mathrm{F}}^2 \le \lVert \mathcal{A}(Z) \rVert^2 \le (1 + \delta) \lVert Z \rVert_{\mathrm{F}}^2 ,$$

where $r_\star$ is the rank of the target and

$$\delta \le 10^{-12} \kappa^{-4.5} r_\star^{-1} ,$$

with $\kappa$ the condition measure of the target's singular values defined in [[Positive semidefinite target with distinct singular values]].

```quote
#### Definition 3.2 (Restricted Isometry Property) .

We say that a measurement operator $\mathcal{A}$ satisfies the $(\delta,r)$-RIP condition if
$(1-\delta)\|{\bm{Z}}\|_{\mathrm{F}}^{2}\leq\|\mathcal{A}({\bm{Z}})\|_{2}^{2}\leq(1+\delta)\|{\bm{Z}}\|_{\mathrm{F}}^{2}$ for all matrices ${\bm{Z}}\in\mathbb{R}^{d\times d}$ with
$\operatorname{rank}({\bm{Z}})\leq r$.
[...]
#### Assumption 3.1 .

The measurement operator $\mathcal{A}$ satisfies the $(2r_{*}+1,\delta)$-RIP property, where $r_{*}=\operatorname{rank}({\bm{Z}}^{*})$
and $\delta\leq 10^{-12}\kappa^{-4.5}r_{*}^{-1}$.
```

> [!notation]
> - $r_\star$ — the rank of the positive semidefinite target $Z^\star$.
> - $\delta$ — the restricted isometry constant.
> - $s$ — the rank index.
> - $\mathrm{F}$ — the label of the Frobenius norm.
> - $\kappa$ — the condition measure of the target's singular values: $a_1^2 / \min_{1 \le s \le r_\star} (a_s^2 - a_{s+1}^2)$, where $a_1 \ge \dots \ge a_{r_\star}$ are the singular values of the target factor and $a_{r_\star+1} = 0$.

## Remarks

- The source writes the target as `Z^*`, its rank as `r_*` and the measurement vector norm as `\|\mathcal{A}(Z)\|_2`; this note uses $Z^\star$, $r_\star$ and $\lVert \cdot \rVert$.
- This is a much smaller restricted isometry constant than the $\delta < 1/5$ of [[Restricted isometry property of the measurement operator]], and the order is set by the target rank rather than by the factorization dimension.
- The source notes that Gaussian measurement matrices satisfy this condition with high probability when $k \gtrsim D r_\star \delta^{-2}$ ([[jin2023understanding]], Section 6).
