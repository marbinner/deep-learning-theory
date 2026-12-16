---
type: result
summary: For a bounded-norm self-attention head with hidden width equal to the embedding dimension and token norms at most rho, the log covering number on n sequences of length T is at most a constant over epsilon squared times log(nT).
rigor: proved
kind: corollary
provenance: published
source: "[[edelman2022inductive]]"
locator: "Corollary 4.5"
assumes: ["[[Token embeddings have bounded norm]]", "[[Activation is Lipschitz and vanishes at zero]]", "[[Self-attention head weights have bounded norms]]"]
independent-of: [target, initialization, objective, algorithm, regime]
about: ["[[Generalization bounds for transformers]]"]
uses: ["[[Transformer self-attention head]]", "[[Covering number of a function class on a sample]]"]
quantity: ["[[Covering number of a function class on a sample]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Let $\mathcal F_{\mathrm{head}}$ be the class of [[Transformer self-attention head|transformer self-attention heads]] with a fixed query position $\tau\in[T]$ and hidden dimension $m=d$, equal to the embedding dimension $d$, with value matrix $P$ and combined query-key matrix $M$ satisfying the norm bounds of [[Self-attention head weights have bounded norms]] ($\lVert P\rVert_{2,1}\le\beta$, $\lVert P\rVert_2\le\gamma$, $\lVert M^\top\rVert_{2,1}\le\zeta$), and with activation $\varphi$ that is $\kappa$-Lipschitz and vanishes at zero ([[Activation is Lipschitz and vanishes at zero]]). Suppose the token embeddings of every input sequence satisfy $\lVert\xi_t\rVert_2\le\varrho$ for all $t\in[T]$ ([[Token embeddings have bounded norm]]). Then for every $\varepsilon>0$ and every $n$ input sequences $\xi^{(1)},\dots,\xi^{(n)}$ of length $T$, the covering number of the class satisfies

$$\log\mathcal N_\infty(\mathcal F_{\mathrm{head}};\varepsilon;\xi^{(1)},\dots,\xi^{(n)};\lVert\cdot\rVert_2)\lesssim\frac{(\kappa\varrho)^2}{\varepsilon^2}\left(\beta^{2/3}+(\zeta\gamma)^{2/3}\right)^3\log(nT),$$

where $\lesssim$ hides logarithmic dependencies on quantities besides $n$ and $T$, and the displayed norm is the Euclidean norm on the output vector.

```quote
#### Corollary 4.5 .

For any $\varepsilon>0$ and $X^{(1)},\ldots,X^{(m)}\in\mathbb{R}^{T\times d}$ such that $\left\|{X^{(i)}}^{\top}\right\|_{2,\infty}\leq B_{X}$ for all $i\in[m]$, the covering number of $\mathcal{F}_{\mathsf{tf{\text{-}}head}}$ satisfies

$\displaystyle\log\mathcal{N}_{\infty}(\mathcal{F}_{\mathsf{tf{\text{-}}head}};\varepsilon;X^{(1)},\dots,X^{(m)},\|\cdot\|_{2})\lesssim(L_{\sigma}B_{X})^{2}\cdot\frac{\left((B_{V}^{2,1})^{\frac{2}{3}}+(B_{QK}^{2,1}B_{V})^{\frac{2}{3}}\right)^{3}}{{\varepsilon}^{2}}\cdot\log(mT)$

Here $\lesssim$ hides logarithmic dependencies on quantities besides $m$ and $T$.
```

> [!notation]
> - $\mathcal F_{\mathrm{head}}$ — the class of transformer self-attention heads with the stated norm bounds.

## Proof

In the source, Corollary 4.5 is proved in Appendix A.4 by instantiating the general attention-head bound of Theorem 4.2 with the linear covering-number bounds for the score functions and the value map (Lemma 4.6), using the softmax Jacobian bound of $2$ and the Lipschitz constant of the activation; the cover is aggregated over all $n$ sequences and all $T$ token positions, and the split $\alpha$ of the approximation error is optimized.

## Remarks

- The source writes the sample size as $m$ and the context length as $T$; this note writes the sample size as $n$. The source states the bound for the class in which it sets the hidden dimension $k$ equal to the embedding dimension $d$ and removes the output linear layer (Section 4.2 and Appendix A.4); the norm bounds and the logarithmic dependence on the sample and context lengths are the same here.
- Corollary 4.5 bounds the vector-valued head class. Composing with a readout vector of norm at most a constant rescales the approximation radius, so the scalar-output class has the same logarithmic dependence on $n$ and $T$ (Section 4.1 of the source).
- The bound is a worst-case covering-number bound over all input sequences of length $T$ whose tokens obey the norm condition; it does not depend on a learning algorithm or on the labels.
