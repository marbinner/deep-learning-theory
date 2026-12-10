---
type: assumption
summary: The input dimension is at least a constant times the squared Lipschitz bound times the squared noise level over the squared tolerance.
axis: regime
source: "[[bubeck2023universal]]"
locator: "Theorem 4, assumption 4, Eq. (2.11)"
review: draft
---

For a Lipschitz bound $\Lambda > 0$, the input dimension satisfies

$$d \ge C_1 \frac{c\,\sigma^2 \Lambda^2}{\varepsilon^2},$$

where $c$ is the [[isoperimetric covariate distribution|isoperimetry constant]] of the distribution of the inputs, $\sigma^2$ the [[positive noise level]] and $\varepsilon$ the [[training error below the noise level|tolerance below the noise level]]. The number $C_1$ is an absolute constant.

```quote
The dimension $d$ is large compared to $\epsilon$:

$$d\geq C_{1}\left(\frac{cL^{2}\sigma^{2}}{\epsilon^{2}}\right).$$ [...] Note that as in the previous lemmas, Theorem 4 requires the dimension $d$ to be at least a constant depending on $\epsilon$ in (2.11).
```

> [!notation]
> - $\Lambda$ — the Lipschitz bound: the value that the statement shows the Lipschitz constant to exceed.
> - $C_1$ — an absolute constant, large enough for the statement to hold.

## Remarks

- The source writes `L` for the Lipschitz bound and `\epsilon` for the tolerance; this note writes $\Lambda$ and $\varepsilon$, because $L$ is the depth in the wiki.
- The condition grows with the square of the Lipschitz bound, so a statement that applies it at a larger Lipschitz bound needs a larger dimension. It is the condition under which the sharper of the source's two bounds holds; the source notes that using its Theorem 2 instead of Theorem 3 removes the condition and costs a factor $\sigma$ in the bound.
- It is a condition on which sizes are large, and not on the sample size: $n$ does not appear in it.
