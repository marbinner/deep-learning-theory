---
type: result
summary: "For a symmetric Gaussian matrix null, no test based on a single constant-size signed subgraph count distinguishes a planted distribution with small low-degree advantage from the null after Ornstein-Uhlenbeck noise."
rigor: proved
kind: theorem
provenance: published
source: "[[hsieh2026rigorous]]"
locator: "Theorem 1.3"
assumes: []
uses: ["[[Low-degree likelihood ratio]]"]
independent-of: [target, architecture, initialization, objective, regime]
shows: []
quantity: []
models: []
architectures: []
supports: ["[[Low-degree hardness prediction]]"]
about: ["[[Low-degree polynomial method]]"]
review: draft
---

Let $\nu$ be the law of the signed count $\chi_\vartheta$ of a fixed connected graph $\vartheta$ under the null $\nu_0$: the distribution of symmetric $M\times M$ matrices with independent standard Gaussian entries above the diagonal, where $\chi_\vartheta$ sums over copies of $\vartheta$ the product of the matrix entries on the edges of the copy. Let $\mu$ be a planted distribution over the same space with $\chi^2_D(\mu\,\Vert\,\nu_0)\le\delta$ for a degree $D\ge \log M\cdot\log\log M$. Then, for the Ornstein–Uhlenbeck noise at a constant rate $\varepsilon>0$, the laws $\nu$ and $\pi$ of $\chi_\vartheta$ under $\nu_0$ and under the noisy planted distribution satisfy $d_{\mathrm{TV}}(\nu,\pi)\le O(\delta^{\alpha\varepsilon^2}+M^{-\alpha\varepsilon^2})$ for a sufficiently small constant $\alpha>0$, hiding constants depending on $\varepsilon$ and $\vartheta$. In particular, when $\delta=o(1)$ no statistic based on a single constant-size signed subgraph count distinguishes the two distributions.

> [!notation]
> - $M$ — the size of the symmetric matrix; the source writes it `n`.
> - $\chi_\vartheta$ — the signed count of copies of the fixed connected graph $\vartheta$; the source writes it `\chi_{\vartheta}`.
> - $\vartheta$ — the fixed connected graph whose copies are counted; the source writes it `\vartheta`.
> - $\delta$ — the bound on the squared degree-$D$ advantage, the degree-$D$ truncation of the [[Chi-squared divergence]] of $\mu$ from $\nu_0$.
> - $D$ — the degree of the low-degree likelihood ratio.
> - $\varepsilon$ — the noise rate of the Ornstein–Uhlenbeck operator.
> - $G$ — an independent standard Gaussian symmetric matrix, in the Ornstein–Uhlenbeck noise.
> - $\alpha$ — a sufficiently small positive constant of the bound.
> - $\mu$, $\nu$ — as in [[Low-degree likelihood ratio]]: the planted and the null distribution; the laws $\nu$, $\pi$ below are those of the signed count under them.

```quote
Let $\nu$ refer to the law of $\chi_{\vartheta}(\boldsymbol{M})$ for $\boldsymbol{M}\sim\mathsf{N}$, and let $\pi$ refer to its law for $\boldsymbol{M}\sim\OU_{\varepsilon}\mathsf{P}$ where $\varepsilon>0$ is an absolute constant.
Suppose $\chi^{2}_{D}(\mathsf{P}\,\|\,\mathsf{N})\leqslant\delta$ where $D\geqslant\log n\cdot\log\log n$.
There is a sufficiently small constant $\alpha>0$ for which:

$\displaystyle d_{\mathrm{TV}}\left\lparen\nu,\pi\right\rparen\leqslant O\left\lparen\delta^{\alpha\varepsilon^{2}}+n^{-\alpha\varepsilon^{2}}\right\rparen\,,$

where the $O\left\lparen\cdot\right\rparen$ hides constant factors depending on $\varepsilon$ and $\vartheta$.
```

## Proof

The source proves the formal version (Theorem 6.1) in Section 6. Chatterjee's second-order Poincaré inequality (Lemma 6.2) replaces the noisy matrix by a Gaussian perturbation of the subgraph count; the remaining total-variation bound comes from comparing the Fourier transforms of the two densities, with the moments of the gradient and Hessian of the count polynomial controlled under the low-degree assumption (the strategy sketch before Lemma 6.1 and the proof of Theorem 6.1).

## Remarks

- The theorem rules out only tests based on a single constant-size subgraph count. The source states that to preclude spectral methods or the largest-entry distinguishers a version for $O(\log M)$-sized subgraphs would be needed, and calls this a first step (Remark 1.3).
- The noise is Ornstein–Uhlenbeck, $\sqrt{1-\varepsilon}\,M+\sqrt{\varepsilon}\,G$ for an independent standard Gaussian matrix $G$, not the resampling operator of [[Resampling noise operator]], which acts entrywise on the Boolean case (Definition 2.1 of [[hsieh2026rigorous]]); the resampled observation of the conjectures is what [[A resampled observation of a planted graph or tensor]] names, and this theorem adds the Ornstein–Uhlenbeck noise of the Gaussian matrix setting.
- The source writes the two distributions as `N` and `P` and the Ornstein–Uhlenbeck operator as `OU_{\varepsilon}`; this note writes $\nu$ and $\mu$ for the distributions, because $n$ is the number of training examples in this wiki.
- The theorem also gives, in the special case $\mu=\nu_0$, a local central limit theorem for subgraph count polynomials in Gaussian matrices (Remark 1.2 of [[hsieh2026rigorous]]).