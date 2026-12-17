---
type: result
summary: "For permutation-invariant planted vectors over the Boolean hypercube, a bounded degree-D chi-square advantage rules out every distinguisher, of any running time, between the resampled planted distribution and the null."
rigor: proved
kind: theorem
provenance: published
source: "[[hsieh2026rigorous]]"
locator: "Theorem 1.1"
assumes: ["[[A permutation-invariant planted distribution against a uniform null on graphs or tensors]]", "[[A resampled observation of a planted graph or tensor]]"]
uses: ["[[Low-degree likelihood ratio]]", "[[Resampling noise operator]]"]
independent-of: [target, architecture, initialization, objective, regime]
shows: []
quantity: []
models: []
architectures: []
supports: ["[[Low-degree hardness prediction]]"]
about: ["[[Low-degree polynomial method]]"]
review: draft
---

Let $\gamma,\varepsilon\in(0,1)$ be constants and $\delta\ge 0$. Let $M$ be the length of the vectors, let $\nu$ be the product null with parameter $\gamma$ on $\{\pm1\}^M$ and let $\mu$ be an $S_M$-symmetric distribution over $\{\pm 1\}^M$ whose degree-$D$ advantage satisfies $\chi^2_D(\mu\,\Vert\,\nu)\le\delta$ for a degree $D\ge (C_\gamma/\varepsilon)\log M$, where $C_\gamma$ depends only on $\gamma$. Then the total variation distance between the null and the [[Resampling noise operator|resampled]] planted distribution satisfies $d_{\mathrm{TV}}(\nu,T_\varepsilon\mu)\le O_\gamma(\delta/\varepsilon^2 + 1/(\sqrt{M}\,\varepsilon^2))$. In particular, when $\delta=o(1)$ and $M\to\infty$ no algorithm of any running time distinguishes the two distributions: the null and the resampled planted distribution are statistically indistinguishable, which is stronger than any statement about low-degree tests and says nothing about running times.

> [!notation]
> - $M$ — the number of coordinates of the vector; the source writes it `n`.
> - $\gamma$ — the parameter of the Bernoulli null; the source writes it `\gamma`.
> - $\varepsilon$ — the resampling rate of the noise operator.
> - $\delta$ — the bound on the squared degree-$D$ advantage, the degree-$D$ truncation of the [[Chi-squared divergence]] of $\mu$ from $\nu$.
> - $D$ — the degree of the low-degree likelihood ratio.
> - $\tau$ — the truncation radius of the Hamming weight in the proof, $2\sqrt{\log M}$; the source writes it `\tau`.
> - $C_\gamma$ — a constant depending only on $\gamma$.
> - $\overline{\mu}$ — the planted distribution conditioned on the Hamming weight lying within the truncation radius; the source writes it `\overline{\mathsf{P}}`.
> - $\mu$, $\nu$ — as in [[Low-degree likelihood ratio]]: the planted and the null distribution.

```quote
Let $\gamma,\varepsilon\in(0,1)$ be absolute constants, and $\delta\geqslant 0$.
Let $D\in\N$ such that $D\geqslant\frac{C_{\gamma}}{\varepsilon}\log n$, where $C_{\gamma}$ is a constant depending only on $\gamma$.
Let $\mathsf{N}=\mathrm{Ber}(\gamma)^{n}$ and let $\mathsf{P}$ be an $S_{n}$-symmetric distribution over $\{\pm 1\}^{n}$ such that $\chi^{2}_{D}(\mathsf{P}\,\|\,\mathsf{N})\leqslant\delta$.
Then,

$\displaystyle d_{\mathrm{TV}}(\mathsf{N},\T_{\varepsilon}\mathsf{P})\leqslant O_{\gamma}\left(\frac{\delta}{\varepsilon^{2}}+\frac{1}{\sqrt{n}\cdot\varepsilon^{2}}\right)\,.$
```

## Proof

The source proves the theorem in Section 4.2 of [[hsieh2026rigorous]]. Symmetry reduces the question to the Hamming weight: the null is the binomial distribution and the relevant orthonormal basis is that of shifted Krawtchouk polynomials (Section 2.2). The noise operator damps the $i$-th Krawtchouk coefficient by $(1-\varepsilon)^i$, so the $\chi^2$-distance splits into a low-degree part bounded by $\delta$ and a high-degree part bounded by $\mathrm{e}^{-\varepsilon D}\chi^2(\overline{\mu}\,\Vert\,\nu)$, for the planted distribution $\overline{\mu}$ truncated at radius $\tau=2\sqrt{\log M}$; the full $\chi^2(\mu\,\Vert\,\nu)$ is not bounded a priori, but Lemma 4.3 bounds the $\chi^2$-distance of the truncated distribution from the null by $O(M^3)$, and $D=O((\log M)/\varepsilon)$ makes both parts vanish (Lemma 4.6, Theorem restated in Section 4).

## Remarks

- The theorem bounds the distance of the resampled planted distribution from the null, not of the planted distribution itself; the source notes this is necessary, since without noise there are simple counterexamples (after the statement of Theorem 1.1).
- The result covers the vector case of the conjectures of this page, the tensor order 1; it is the order at which [[Quasi-polynomial distinguisher refutes the low-degree conjecture]] cites a concurrent work as resolving the conjecture, and that paper writes that a vanishing degree-$O(\log n)$ advantage rules out all distinguishers in this case (Section 1.1 of [[buhai2025quasipolynomial]]).
- The source writes the two distributions as `N` and `P`, the resampling operator as `T_{\varepsilon}` and the degree-$D$ advantage as `\chi^{2}_{D}`; this note writes $\nu$ and $\mu$, because $n$ is the number of training examples in this wiki, and keeps the source's $T$.
- The result does not need the degree to grow faster than a power of the logarithm; it holds for every $D\ge (C_\gamma/\varepsilon)\log M$. What it does not cover is the tensor and matrix cases, where the source proves only statements against specific test classes (see [[Constant-size subgraph tests cannot distinguish a low-degree indistinguishable planted matrix]]).