---
type: assumption
summary: Around the interpolation point there is a smooth local gauge-fixing section with a first-layer factorization and a bound of the first-layer gradient by the quotient gradient.
axis: architecture
source: "[[miyagawa2026symmetry]]"
locator: "Section 4"
review: draft
---

Around the interpolation point $[\theta_\star]$, there is a smooth local gauge-fixing section $s$ on a neighborhood $U \subset \mathcal{M}$ into the regular stratum, writing $s([\theta]) = (W_1, \vartheta)$, such that the model admits the first-layer factorization

$$f_{s([\theta])}(x) = \tilde f(W_1 x, \vartheta),$$

where $\vartheta$ collects all gauge-fixed parameters except $W_1$. There is a constant $C_{\mathrm{sec}} > 0$ such that for every training input $x_i$,

$$\lVert \nabla_{W_1} f_{s([\theta_\star])}(x_i) \rVert_F \le C_{\mathrm{sec}} \lVert \nabla^Q \bar f_{[\theta_\star]}(x_i) \rVert_{g^Q}.$$

> [!notation]
> - $W_1$ — the first-layer weight block of the gauge-fixed representative.
> - $\vartheta$ — the gauge-fixed parameters other than $W_1$.
> - $s$ — the smooth local gauge-fixing section into the regular stratum.
> - $\tilde f$ — the gauge-fixed model as a function of $W_1 x$ and $\vartheta$.
> - $C_{\mathrm{sec}}$ — the positive constant bounding the first-layer gradient by the quotient gradient.
> - $U$ — a neighborhood of $[\theta_\star]$ in the quotient manifold.
> - $\mathcal{M}$ — the quotient manifold of parameter classes under the group action.
> - $Q$ — a superscript marking quotient quantities.
> - $g^Q$ — the fixed Riemannian metric on the quotient manifold.
> - $\lVert \cdot \rVert_F$ — the Frobenius norm.

```quote
Around an interpolation point $[\theta_{\star}]$, assume there is a smooth local gauge-fixing section
$s:U\subset\mathcal{M}\to\Theta_{\mathrm{reg}},\qquad s([\theta])=(W_{1},\vartheta),$
such that the model admits the first-layer factorization
$f_{s([\theta])}(x)=\tilde{f}(W_{1}x,\vartheta),$
where $\vartheta$ collects all gauge-fixed parameters except $W_{1}$.
[...]
Assume also that the quotient gradient controls the first-layer gradient: for some $C_{\mathrm{sec}}>0$,

$\displaystyle\|\nabla_{W_{1}}f_{s([\theta_{\star}])}(x_{i})\|_{F}\leq C_{\mathrm{sec}}\|\nabla^{Q}\bar{f}_{[\theta_{\star}]}(x_{i})\|_{g^{Q}},\qquad i=1,\dots,n.$
```

## Remarks

- The section selects a regular representative, making $W_1$ well defined on the quotient, while the factorization converts $W_1$-derivatives into input derivatives (Section 4).
