---
type: result
kind: lemma
summary: The contrastive loss trained with negatives drawn from the data distribution upper-bounds the loss whose negatives are drawn from the negative-class distribution alone, by a term that widens as the unbiased loss falls.
rigor: proved
provenance: published
source: "[[chuang2020debiased]]"
locator: "Lemma 1, Equation 3"
assumes: ["[[Uniform latent class distribution]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[False negatives in contrastive learning]]"]
uses: ["[[InfoNCE loss]]"]
review: draft
---

Let the inputs carry a finite set of latent classes $\mathcal{C}$ with a uniform class distribution, so that a negative drawn from the data distribution is of the anchor's class with probability $\tau_{+}$ as declared in [[Uniform latent class distribution]], and let $f$ be any embedding. Then for every finite number $N$ of negatives the loss trained in practice, the one whose negatives are drawn from the data distribution, is no smaller than the ideal loss whose negatives are drawn from the negative-class distribution alone:

$$L_{\mathrm{Biased}}^{N}(f) \;\geq\; L_{\mathrm{Unbiased}}^{N}(f) \;+\; \mathbb{E}_{x}\Bigl[0 \wedge \log \frac{\mathbb{E}_{x^{+}} \exp\bigl(f(x)^{\top} f(x^{+})\bigr)}{\mathbb{E}_{x^{-}} \exp\bigl(f(x)^{\top} f(x^{-})\bigr)}\Bigr] \;-\; C\sqrt{\frac{1}{N}} ,$$

where the symbol $\wedge$ takes the smaller of two real numbers, the inner expectations are over the positive and the negative-class distributions of the anchor $x$, and $C$ is a constant of the source's bound, $\mathrm{e}^{3/2}$ times the square root of $\pi/2$. The last term is the finite-$N$ term of the bound, which the source says is negligible for the large $N$ used in practice; the second term is the sampling bias, and it does not vanish with $N$: the source reports that "the smaller the unbiased loss, the larger is the second term, widening the gap" (Section 3.1). The two losses therefore differ by a term that grows as the loss it bounds falls.

> [!notation]
> - $L_{\mathrm{Biased}}^{N}$ — the contrastive loss of [[InfoNCE loss]] with $N$ negatives drawn from the distribution of the inputs, which is what training minimizes.
> - $L_{\mathrm{Unbiased}}^{N}$ — the same loss with the negatives drawn from the distribution of the points of a class other than the anchor's. The source calls it the unbiased loss.
> - $N$ — the number of negatives drawn for one anchor: the count the wiki's notes on this paper write $N$ for, and the wiki writes $n$ for the number of training examples.
> - $C$ — the constant of the last term of the source's Equation 3, written as a symbol here so that no symbol of the source is left undeclared.

```quote
When drawn from $p(x)$, the sample $x^{-}_{i}$ will come from the same class as $x$ with probability $\tau^{+}$. [...] For any embedding $f$ and finite $N$, we have $L_{\textnormal{Biased}}^{N}(f)\geq L_{\textnormal{Unbiased}}^{N}(f)+\mathbb{E}_{x\sim p}\left[0\wedge\log\frac{\mathbb{E}_{x^{+}\sim p_{x}^{+}}\exp f(x)^{\top}f(x^{+})}{\mathbb{E}_{x^{-}\sim p_{x}^{-}}\exp f(x)^{\top}f(x^{-})}\right]-e^{3/2}\sqrt{\frac{\pi}{2N}}.$ where $a\wedge b$ denotes the minimum of two real numbers $a$ and $b$.
```

## Remarks

- The last term of the bound is the finite-$N$ correction, which the source says is negligible for the large $N$ used in practice — it names $N = 65536$ of [18] (Section 3.1). The difference between the two losses is where the negatives are drawn from: $L_{\mathrm{Biased}}^{N}$ draws them from the data distribution and $L_{\mathrm{Unbiased}}^{N}$ from the negative-class distribution.
- The gap widens as the ideal loss falls: the source writes that "the smaller the unbiased loss, the larger is the second term, widening the gap" (Section 3.1), and that minimizing an upper bound on the target objective is therefore not the same as minimizing the target. Why the ratio of the two expectations moves that way as the loss falls is not something the source's Lemma 1 or its proof argues; the wiki's reading is that the embedding makes the positive similarity large relative to the negative one, and the note does not claim it of the source.
- The source reads the difference between the two minimizers as more than a bound: it reports that minimizing the biased loss and minimizing the unbiased loss give "very different learned representations" (Section 3.1, and its Figures 2 and 5).
- The condition on the class distribution is [[Uniform latent class distribution]], which the source assumes in Section 3 and says is violated in most of its own benchmarks (Section 5.5). The lemma itself is stated for any embedding and any finite $N$; uniformity is what makes the bias the one number $\tau_{+}$ rather than a class-dependent quantity.
- Nothing here says what a negative should be replaced by. [[With k negatives the coefficient of the intraclass deviation grows like k over the number of classes]] gives the other side of the same question — a bound in which the number of negatives enters the coefficient of a term the representation wants large — and [[A larger concentration parameter does not always improve hard negative sampling]] is the empirical counterpart.