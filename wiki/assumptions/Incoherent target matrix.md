---
type: assumption
summary: Every row of the factor of the target matrix is short compared with the whole factor, and the factor is well conditioned.
axis: target
source: "[[ge2016matrix]]"
locator: "Assumption 1"
uses: ["[[Matrix completion (definition)]]"]
review: draft
---

For the target $Z^\star = U^\star U^{\star\top}$ of [[Matrix completion (definition)|matrix completion]], every row $U^\star_i$ of the factor satisfies

$$\lVert U^\star_i \rVert \le \frac{\mu}{\sqrt{D}} \lVert U^\star \rVert_{\mathrm{F}} ,$$

and the factor has condition number

$$\frac{\sigma_{\max}(U^\star)}{\sigma_{\min}(U^\star)} = \kappa .$$

The parameters $\mu$ and $\kappa$ are taken to be constants, and the number of observations that the theorem needs depends on them as a polynomial.

```quote
For any row $Z_{i}$ of $Z$, we have $$\|Z_{i}\|\leqslant\mu/\sqrt{d}\cdot\|Z\|_{F}.$$ Moreover, $Z$ has a bounded condition number $\sigma_{\max}(Z)/\sigma_{\min}(Z)=\kappa$. Throughout this paper we think of $\mu$ and $\kappa$ as small constants, and the sample complexity depends polynomially on these two parameters.
```

> [!notation]
> - $\mu$ — the incoherence parameter: the largest row norm of the factor relative to $\lVert U^\star \rVert_{\mathrm{F}}/\sqrt{D}$.
> - $\kappa$ — the condition number of the factor, $\sigma_{\max}(U^\star)/\sigma_{\min}(U^\star)$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The source calls the factor `Z` and writes the side of the matrix as `d`; this note calls it $U^\star$ and writes the side as $D$, as [[Matrix completion (definition)]] does.
- The condition says that the target is not aligned with a few coordinate directions, which is what makes it recoverable from a random subset of its entries. A matrix whose mass sits in one entry, such as the identity in its leading block, is not incoherent and cannot be completed from random observations.
- The condition is on the target, not on the observations: it does not say which entries are seen.
- The condition does not depend on which factor of the target is chosen: every factor of the same target has the same row norms and the same Frobenius norm ([[ge2016matrix]], Section 1.1).
