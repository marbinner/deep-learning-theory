---
type: result
kind: lemma
summary: The average supervised loss of a representation is at most that of its mean classifier and at most the debiased contrastive loss, provided the number of negatives is at least the number of classes less one.
rigor: proved
provenance: published
source: "[[chuang2020debiased]]"
locator: "Lemma 4, Section 6"
assumes: ["[[Uniform latent class distribution]]"]
independent-of: [architecture, initialization, algorithm, regime]
about: ["[[False negatives in contrastive learning]]"]
uses: ["[[InfoNCE loss]]"]
review: draft
---

Let the inputs carry $|\mathcal{C}|$ latent classes and let $f$ be any embedding, so that its mean classifier takes, for each class, the mean of the representations of that class. Then the average supervised loss over tasks of that embedding is at most the loss of its mean classifier, and that in turn is at most the debiased contrastive loss with $N$ negatives corrected by the positive samples:

$$L_{\mathrm{Sup}}^{\mu}(f) \;\leq\; \widetilde{L}_{\mathrm{Debiased}}^{N}(f) , \qquad\text{whenever } N \geq |\mathcal{C}| - 1 .$$

The condition on $N$ is what the correction needs: the estimate of the expectation over the negative-class distribution subtracts the mean over positive samples, and it is only an expectation of the right sign once there are at least as many negatives as classes less one. The bound is on the population loss $\widetilde{L}_{\mathrm{Debiased}}^{N}$, the one the source's Theorem 3 bounds the empirical loss by, and it carries no term for false negatives: they have been removed from the objective.

> [!notation]
> - $N$ — the number of negatives of one anchor in the debiased loss, the same count as in [[Sampling bias bounds the unbiased contrastive loss from above]].
> - $\mu$ — the mean classifier of the representation: the classifier whose weight matrix has, in each row, the mean of the representations of one class. It stands as the superscript of the supervised loss below.
> - $L_{\mathrm{Sup}}^{\mu}$ — the average supervised loss over tasks of the mean classifier $\mu$: the loss of the linear classifier on the representation, whose best weight matrix is replaced by those class means.
> - $\widetilde{L}_{\mathrm{Debiased}}^{N}$ — the asymptotic debiased loss of [[InfoNCE loss]] with $N$ negatives: the denominator of the [[Contrastive loss]] is the similarity to the positive plus $N$ times an estimate of the expectation of the similarity to a negative drawn from the negative-class distribution, corrected by the positives.
> - $\tau_{+}$, $\tau_{-}$ — the probabilities of the two cases of the class distribution, as in [[Uniform latent class distribution]].
> - $\delta$ — the confidence level of the source's Theorem 5: the generalization bound of that theorem holds with probability at least $1-\delta$.
> - $M$ — the number of positive samples of one anchor in the debiased loss, as in [[Sampling bias bounds the unbiased contrastive loss from above]]; the same count enters the bound of Theorem 5.

```quote
Lemma 4 uses the asymptotic version of the debiased loss. [...] In line with the approach of [1] we analyze the supervised loss of a mean classifier [36], where for each class $c$, the rows of $W$ are set to the mean of the representations $\mu_{c}=\mathbb{E}_{x\sim p(\cdot|c)}[f(x)]$. [...] For any embedding $f$, whenever $N\geq K-1$ we have [...] Note that $L_{\textnormal{Sup}}^{\mu}(\mathcal{T},f)$ is always an upper bound on $L_{\textnormal{Sup}}(\mathcal{T},f)$.
```

## Proof

The source states it as Lemma 4 of Section 6 and proves it in Appendix A.2: the expectation over negatives in the debiased loss is estimated by a term that subtracts the mean over positive samples and is truncated below at its own minimum, and the resulting loss is shown to be at most the supervised loss of the mean classifier whenever $N \geq K-1$. The same section combines it with Theorem 3 and a concentration argument into the generalization bound of Theorem 5.

## Remarks

- What this says about false negatives is by contrast, not by itself: [[Sampling bias bounds the unbiased contrastive loss from above]] bounds the loss trained in practice by the unbiased loss plus a bias term that grows as the ideal loss falls, and this lemma is the statement that the debiased objective has no such term left, so that minimizing it is minimizing something the supervised loss is bounded by.
- The condition $N \geq K-1$ ties the number of negatives to the number of classes, which the theory of [[With k negatives the coefficient of the intraclass deviation grows like k over the number of classes]] reads in the other direction: there, more negatives raise the coefficient of a term the representation wants small. Nothing here says how large $N$ should be beyond that bound.
- The source states the lemma for the asymptotic loss and its Theorem 5 for the empirical one, and both suppose the class distribution is close to uniform, which the source says its own benchmarks violate (Section 5.5): [[Uniform latent class distribution]].
- The bound is on the population loss and holds for every embedding, with no function class in its hypothesis; the class $\mathcal{F}$ enters the source's Theorem 5, which turns the lemma into a generalization bound for the empirical risk minimizer over $\mathcal{F}$ with probability at least $1-\delta$. This lemma says nothing about which embedding training reaches; the source's experiments (Section 5) are what speaks to that.
- The source also observes that a larger number of negatives and positives leads to better results empirically (its Section 5, and the sentence after Theorem 3), and that in the bound of its Theorem 5 the last two terms grow slowly with the number of negatives; the two terms that fall with that number are the $\frac{1}{\tau_{-}}\sqrt{\frac{1}{N}}$ and $\frac{\tau_{+}}{\tau_{-}}\sqrt{\frac{1}{M}}$ of Theorem 3. The bound does not say how much of the empirical gain is the removal of false negatives.
