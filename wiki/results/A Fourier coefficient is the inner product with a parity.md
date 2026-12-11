---
type: result
summary: The Fourier coefficient of a function on a set is its inner product with the parity function on that set; for a Boolean-valued function the source calls this a kind of correlation.
rigor: proved
kind: proposition
provenance: published
source: "[[odonnell2014analysis]]"
locator: "Proposition 1.8"
about: "[[Fourier analysis of Boolean functions]]"
assumes: ["[[Uniform Boolean inputs]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
review: draft
---

For every $f:\{-1,1\}^{d}\to\mathbb{R}$ and every $A\subseteq[d]$, the [[Fourier expansion on the Boolean cube|Fourier coefficient]] of $f$ on $A$ is the inner product of $f$ with the parity function $\chi_{A}$:

$$\widehat{f}(A)=\langle f,\chi_{A}\rangle=\mathbb{E}_{x\sim\{-1,1\}^{d}}\bigl[f(x)\chi_{A}(x)\bigr].$$

```quote
For $f:\{-1,1\}^{n}\to\mathbbm R$ and $S\subseteq[n]$, the Fourier coefficient of $f$ on $S$ is given by $$\widehat{f}(S)=\langle f,\chi_{S}\rangle=\mathop{\bf E\/}_{{\boldsymbol{x}}\sim\{-1,1\}^{n}}[f({\boldsymbol{x}})\chi_{S}({\boldsymbol{x}})].$$
```

## Proof

In the source, by expanding $f$ in the orthonormal basis of [[The parity functions form an orthonormal basis of the Boolean cube|parity functions]] and using orthonormality: the inner product of $f$ with $\chi_{A}$ picks out the coefficient of $\chi_{A}$ and leaves zero for every other parity.

## Remarks

- The source writes the input dimension as `n` and the set as `S`; this wiki writes them $d$ and $A$.
- For a Boolean-valued $f$, the product $f(x)\chi_{A}(x)$ is $\pm 1$, so the coefficient is the mean of a bounded random variable. The source uses this to estimate any fixed coefficient from random examples, with an error that shrinks as the inverse square root of their number (Proposition 3.30).
- A coefficient of zero says that $f$ is orthogonal to that parity over the uniform cube. A coefficient of large magnitude says that the parity is a large component of $f$.
