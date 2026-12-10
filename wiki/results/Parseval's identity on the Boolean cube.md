---
type: result
summary: The mean square of a function on the Boolean cube is the sum of the squares of its Fourier coefficients, and for a Boolean-valued function these squares sum to one.
rigor: proved
kind: theorem
provenance: published
source: "[[odonnell2014analysis]]"
locator: "Parseval's Theorem"
about: "[[Fourier analysis of Boolean functions]]"
uses: ["[[Fourier expansion on the Boolean cube]]"]
assumes: ["[[Uniform Boolean inputs]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
review: draft
---

For every $f:\{-1,1\}^{d}\to\mathbb{R}$,

$$\mathbb{E}_{x\sim\{-1,1\}^{d}}\bigl[f(x)^{2}\bigr]=\sum_{A\subseteq[d]}\widehat{f}(A)^{2}.$$

In particular, if $f:\{-1,1\}^{d}\to\{-1,1\}$ is Boolean-valued, then

$$\sum_{A\subseteq[d]}\widehat{f}(A)^{2}=1.$$

```quote
For any $f:\{-1,1\}^{n}\to\mathbbm R$, $$\langle f,f\rangle=\mathop{\bf E\/}_{{\boldsymbol{x}}\sim\{-1,1\}^{n}}[f({\boldsymbol{x}})^{2}]=\sum_{S\subseteq[n]}\widehat{f}(S)^{2}.$$ In particular, if $f:\{-1,1\}^{n}\to\{-1,1\}$ is Boolean-valued then $$\sum_{S\subseteq[n]}\widehat{f}(S)^{2}=1.$$
```

## Proof

In the source, from the orthonormality of the [[The parity functions form an orthonormal basis of the Boolean cube|parity functions]]: expanding $f$ in the basis and taking its inner product with itself gives the sum of the squared coefficients.

## Remarks

- The source writes the input dimension as `n` and the set as `S`; this wiki writes them $d$ and $A$.
- The squared coefficient $\widehat{f}(A)^{2}$ is the Fourier weight of $f$ on $A$. For a Boolean-valued function the weights are nonnegative and sum to one, so they define a probability distribution on the subsets of $[d]$, which the source calls the spectral sample (Definition 1.18).
- Parseval's identity is what lets a statement about the squared norm of a function be read as a statement about where its Fourier weight lies.
