---
type: result
summary: For k polynomial single-site arms with highest coordinate degree nu_i on arm i, restricting the degree-r polynomial class has rank at most 1 + r times the sum of the nu_i, leaving a blind space at least the class dimension minus that bound.
rigor: proved
kind: proposition
provenance: published
source: "[[kadu2026what]]"
locator: "Section 3, Proposition 3; Appendix B"
assumes: ["[[Polynomial single-site patching arms]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
uses: ["[[Patching chart]]", "[[Blind space]]"]
about: ["[[Activation patching]]"]
review: draft
---

Under [[Polynomial single-site patching arms]], let $Q$ be the single-site patching family of $k$ arms on a [[Patching chart|patching chart]], and let the mechanism class be the polynomials of total degree at most $r$ in the $k$ site coordinates, a space of dimension $\binom{r+k}{k}$. The restriction of this class to the $k$ arms has rank at most $1 + r\sum_i \nu_i$, so the [[Blind space|blind space]] has dimension at least

$$\binom{r+k}{k} - \Bigl(1 + r\sum_i \nu_i\Bigr).$$

On affine arms, where $\nu_i = 1$ for every arm, the bound is attained: the restriction rank is $1 + kr$. At degree $r = 3$ the blind space then takes 30.0% of the class's dimensions with $k = 2$ sites and 71.4% with $k = 5$. On affine arms a joint product grid with at least four distinct values on each axis resolves the whole cubic class.

```quote
Let the coordinates on arm $i$ be polynomials $z_{ij}(t)$ of the swept coordinate $t$, with $z_{ii}(t)=t$, and let all arms pass through the clean configuration. Set $\eta_{i}=\max\bigl(\{1\}\cup\{\deg z_{ij}:z_{ij}\text{ nonconstant}\}\bigr)$. Then $\operatorname{rank}(\mathrm{Res}_{Q}|_{\mathcal{P}_{\leq d}})\leq 1+d\sum_{i}\eta_{i}$, so $\dim N(Q,\mathcal{P}_{\leq d})\geq\binom{d+k}{k}-\bigl(1+d\sum_{i}\eta_{i}\bigr)$. The degrees must include all downstream recomputation (Appendix B). For affine edges $\eta_{i}=1$ and the bound $1+kd$ is attained, while the class has $\binom{d+k}{k}$ dimensions. At degree $3$ the blind space takes up $30.0\%$ of the class’s dimensions with two sites and $71.4\%$ with five. On affine edges, single-site evidence therefore covers a shrinking fraction of the hypothesis class as the number of sites grows, whereas a joint product grid with at least four distinct values on each axis resolves the whole degree-$3$ class.
```

> [!notation]
> - $Q$ — the single-site patching family of $k$ arms.
> - $\binom{r+k}{k}$ — the dimension of the polynomial class of total degree at most $r$ in $k$ coordinates.

## Proof

The source proves the bound in Appendix B. On arm $i$, restricting a hypothesis of total degree at most $r$ gives a univariate polynomial of degree at most $r\nu_i$, hence at most $r\nu_i + 1$ independent constraints. The $k$ arms agree at the clean configuration, imposing $k - 1$ shared constraints and reducing the total to $1 + r\sum_i \nu_i$. Subtracting this restriction rank from the class dimension $\binom{r+k}{k}$ gives the lower bound on the blind space dimension. For affine arms, after translating the clean state to the origin, the arm directions form a triangular matrix with unit diagonal, so an invertible linear map sends them to the coordinate axes; there the restrictions of $1$ and of each monomial up to degree $r$ in a single coordinate are linearly independent, so the rank is exactly $1 + kr$. A Cartesian product with at least $r + 1$ distinct values per axis determines every polynomial of degree at most $r$ in each variable, so for $r = 3$ four values per axis suffice.

## Remarks

The source writes the swept coordinate as `t`, the degree at most `\eta_i`, and the hypothesis degree as `d`; this note writes $\tau$, $\nu_i$ and $r$. The $30.0\%$ and $71.4\%$ figures are the blind-space shares at degree 3 with two and five sites; Appendix B gives the intermediate shares $50.0\%$ at three sites and $62.9\%$ at four. The source notes that numerical checks on finite grids can support but never prove these exact statements, since every finite grid admits a vanishing high-degree polynomial (Remark 4).
