---
type: assumption
summary: The eigenvalues of the kernel decay at least as fast as a power law, so that the function class is a smoothness class.
axis: architecture
source: "[[raskutti2014earlystop]]"
locator: "Section 3.2, Eq. (23)"
review: draft
---

The eigenvalues $\mu_1 \ge \mu_2 \ge \cdots \ge 0$ of the kernel $K$ of the [[Reproducing kernel Hilbert space (definition)|reproducing kernel Hilbert space]] decay polynomially: there are an exponent $\nu > 1/2$ and a constant $\Gamma$ with

$$\mu_k \le \Gamma \left(\frac{1}{k}\right)^{2\nu} \qquad \text{for every } k = 1, 2, \dots .$$

The exponent $\nu$ is the smoothness that the class allows, and it is fixed by the condition.

```quote
We begin with the class of RKHSs whose eigenvalues satisfy a
polynomial decay condition, meaning that
[...]
```

> [!notation]
> - $\mu_k$ — the $k$-th eigenvalue of the kernel, in decreasing order; the source writes it `\lambda_{k}`.
> - $\nu$ — the exponent of the eigendecay: the smoothness of the class.
> - $\Gamma$ — the constant of the eigendecay.

## Remarks

- The source's eigenvalues `\lambda_{k}` are those of the kernel in its Mercer expansion; this note writes them $\mu_k$, because $\lambda$ is the strength of a penalty in the wiki's notation.
- The condition is on the function class, which the wiki files under `architecture`: it says what the kernel can represent and how fast its coefficients must decay. It is the counterpart, for a kernel class, of a smoothness class of functions; the source names Sobolev spaces with $\nu$ derivatives as the example, and the first-order Sobolev kernel has $\nu = 1$ (Section 3.2).
- A larger $\nu$ is a smaller class, and a statement that holds under this condition has a rate that improves with $\nu$. A statement that also needs the decay from below, $\mu_k \ge c k^{-2\nu}$, says so separately.
