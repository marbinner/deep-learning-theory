---
type: assumption
summary: The activation is a polynomial of sufficiently high degree whose derivative products have positive Hermite coefficients at Hermite degrees 0 and 1.
axis: architecture
source: "[[lee2024neural]]"
locator: "Assumption 2"
review: draft
---

The activation $\varphi$ is a polynomial in its argument,

$$\varphi(z) = \sum_{i=0}^{C_\varphi} \beta_i\,\mathrm{He}_i(z), \qquad z \sim \mathcal{N}(0,1),$$

of degree $C_\varphi$ at least as large as a threshold $D$ set by the target degree. For every derivative order $2 \le r \le C_\varphi$ and $k = 0,1$,

$$\mathbb{E}\bigl[\varphi^{(r)}(z)\,\varphi'(z)^{r-1}\,\mathrm{He}_k(z)\bigr] > 0.$$

```quote
We require the activation function to be a polynomial $\sigma(z)=\sum_{i=0}^{C_{\sigma}}\beta_{i}\mathsf{He}_{i}(z)$ and its degree $C_{\sigma}$ to be sufficiently large so that $C_{\sigma}\geq C_{q}$ holds ($C_{q}$ is defined in Proposition 6).
For all $2\leq\ell\leq C_{\sigma}$ and $k=0,1$, we assume that $H\big(\sigma^{(\ell)}(\sigma^{(1)})^{\ell-1};k\big)>0$.
```

> [!notation]
> - $z$ — a standard normal variable.
> - $C_\varphi$ — the degree of the activation, written `C_\sigma` in the source.
> - $D$ — the minimum activation degree required by the target's degree, written `C_q` in the source and defined in Proposition 6 there.
> - $\beta_i$ — the $i$-th Hermite coefficient of the activation.
> - $\mathrm{He}_i$ — the $i$-th Hermite polynomial.
> - $r$ — the derivative order of the activation, written `\ell` in the source.
> - $q$ — the degree of the target link.

## Remarks

- The source writes the activation as `\sigma` and the derivative order as `\ell`; this note writes $\varphi$ and $r$, and writes its Hermite coefficient $H(\cdot;k)$ as an expectation against $\mathrm{He}_k$.
- In Lemma 3 the source shows that, when the Hermite coefficients are drawn independently from non-empty intervals, the Hermite coefficient of a derivative product is non-zero with probability one (not necessarily positive). In Lemma 4 the coefficients are drawn as independent symmetric signs $\pm r_i$, and the construction satisfies Assumptions 2 and 3 for a fraction $\exp(-\Theta(q))$ of neurons, where $q$ is the target degree.
- The condition is for the polynomial phase of [[lee2024neural]]. For non-polynomial links the paper replaces it by an approximation condition with a ReLU component (its Assumption 4).
