---
type: result
summary: For bounded-norm, layer-normalized L-layer transformers with at least d covered token inputs, the log covering number is at most a constant over epsilon squared, independent of sequence length and sample size.
rigor: proved
kind: corollary
provenance: published
source: "[[trauger2023sequence]]"
locator: "Corollary 4.2.1"
assumes: ["[[Token embeddings have bounded norm]]", "[[Activation is Lipschitz and vanishes at zero]]", "[[Multi-layer transformer weights have bounded norms]]", "[[The number of covered points is at least the embedding dimension]]"]
independent-of: [target, initialization, objective, algorithm]
about: ["[[Generalization bounds for transformers]]"]
uses: ["[[Covering number of a function class on a sample]]"]
quantity: ["[[Covering number of a function class on a sample]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Let an $L$-layer scalar-output Transformer satisfy [[Multi-layer transformer weights have bounded norms|the multi-layer norm bounds]] with common $(1,1)$ bound $\delta$, spectral bounds $\Gamma,\Upsilon,\Phi$ and readout norm bound $\Lambda$, with activation $\varphi$ that is $\kappa$-Lipschitz and vanishes at zero ([[Activation is Lipschitz and vanishes at zero]]), and with token embeddings satisfying $\lVert\xi_t\rVert_2\le\varrho$ ([[Token embeddings have bounded norm]]). Let $\mathcal G^{(L)}_{\mathrm{scalar}}$ be its scalar-output function class. Suppose the linear covering bounds are applied to at least $d$ points, the $nT$ token inputs, as Lemma 3.6 requires ([[The number of covered points is at least the embedding dimension]]). Then for every $\varepsilon>0$ and every $n$ input sequences $\xi^{(1)},\dots,\xi^{(n)}$ of length $T$ with tokens of norm at most $\varrho$, the log covering number satisfies

$$\log\mathcal N_\infty(\mathcal G^{(L)}_{\mathrm{scalar}};\varepsilon;\xi^{(1)},\dots,\xi^{(n)})\lesssim\frac{\delta^2\varrho^2\Lambda^2(\kappa\Gamma\Upsilon\Phi)^{O(L)}}{\varepsilon^2},$$

where $\lesssim$ hides polylogarithmic factors in the dimensions and constants. In particular the right-hand side has no dependence on the sequence length $T$ or on the sample size $n$.

```quote
#### Corollary 4.2.1 .

Suppose we have the norm bounds required in lemma 3.6 for each $W_{c}^{(i)},W_{v}^{(i)},W_{QK}^{(i)},w$ and let the maximum be $B$. Let $B_{x}$ be the input bound. Suppose we also have the bounds needed for theorem 4.2.

[...]

Then, the log covering number of $g_{scalar}^{L+1}$ is

$\displaystyle\frac{(\gamma+\eta)^{3}}{\epsilon^{2}}$

The above covering number is precise, but unwieldy to look at. To get a better sense of it, we can see that, ignoring polylog terms and constants, we get

$$B^{2}B_{x}^{2}B_{w}^{2}(L_{\sigma}B_{c2}B_{v2}B_{QK2})^{O(L)}\frac{1}{\epsilon^{2}}$$
```

> [!notation]
> - $\mathcal G^{(L)}_{\mathrm{scalar}}$ — the scalar-output function class of the $L$-layer transformer with the stated weight bounds.

## Proof

The source proves Theorem 4.2 in Appendix E by reworking the layer-by-layer covering argument of Edelman et al. (2022) for arbitrary linear covering-number bounds: at each layer the query-key, value and output maps are covered over the token inputs, layer normalization keeps token representations bounded, and the covers are composed through the depth. Corollary 4.2.1 substitutes the covering bound of Lemma 3.6, which is independent of the number of points covered, into that theorem; the displayed simplified form is the source's own summary after ignoring polylogarithmic terms and constants.

## Remarks

- The source writes the sample size as $m$ and the hidden dimension as $k$; this note writes the sample size as $n$ and the width as $m$, as the wiki's notation does. The source's precise expression still contains $\log(2dk+1)$, a factor in the embedding and hidden dimensions only and independent of $T$ and $n$; this is among the polylogarithmic factors hidden by $\lesssim$.
- The source presents the theorem as a slight reworking of Theorem A.17 of Edelman et al. (2022), and its Corollary 4.2.1 is the multi-layer analogue of Edelman's Theorem 4.7 with the sample-count dependence removed. The source notes that the multi-layer method also works for one layer but has different norm requirements from its single-layer Corollary 4.1.1, so the two are not directly comparable (Section 4.3).
- The bound is a worst-case covering-number bound for the bounded-norm class. It does not say that a training algorithm finds weights meeting the norm bounds; the source tests the norm assumption experimentally in Section 6.
