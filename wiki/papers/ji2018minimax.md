---
type: paper
title: "Minimax Estimation of Neural Net Distance"
authors: [Kaiyi Ji, Yingbin Liang]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1811.01054"
summary: Proves matching minimax lower and upper bounds for estimating the neural net distance from fresh samples, of order max(n_mu^(-1/2), n_nu^(-1/2)) times the network weight norms.
review: draft
---

## What it shows

- For sub-Gaussian distributions with unbounded support and bounded mean, every estimator of the neural net distance built from $n_\mu$ samples of one distribution and $n_\nu$ samples of the other has, for some pair of distributions in the class, error at least $C\max\{n_\mu^{-1/2},n_\nu^{-1/2}\}$ with probability at least $1/4$, where $C>0$ depends on the network parameters and the sub-Gaussian class (Theorem 1). For ReLU networks the constant is $0.08\,\Gamma\prod_{i=1}^{L}M_F(i)$ (Corollary 1).
- The empirical estimator $d_{\mathcal{F}_{nn}}(\hat\mu_{n_\mu},\hat\nu_{n_\nu})$ has error at most an explicit constant times $(n_\mu^{-1/2}+n_\nu^{-1/2})$ with high probability, where the constant involves the product of layer weight bounds and the activation Lipschitz constants (Theorem 3). For ReLU networks the Lipschitz constants are one (Corollary 3).
- The lower and upper bounds match in the sample-size rate $\max\{n_\mu^{-1/2},n_\nu^{-1/2}\}$ and in the product of layer norm bounds $\prod_i M_F(i)$ for the Frobenius and $1,\infty$ parameter sets; comparing them leaves a gap of $\sqrt{L}$ (or $\sqrt{L+d}$ depending on the norm and support class) in the depth and input dimension (Section 3.3).
- The paper also proves corresponding lower and upper bounds for sub-Gaussian distributions with bounded support, with rates of the same order (Theorems 2 and 4 and Corollaries 2 and 4).

## Limits

- The estimator uses fresh samples drawn independently from both distributions; it does not treat the joint training of a generator and discriminator or a discriminator chosen during training.
- The neural network class is feed-forward with scalar output and restricted activation and weight assumptions (Assumptions 1 and 2 and the compact parameter sets $\mathcal{W}_F$ and $\mathcal{W}_{1,\infty}$); the bounds depend on the norm bounds $M_F(i)$ or $M_{1,\infty}(i)$ and do not optimize them.
- The source explicitly leaves closing the $\sqrt{L}$ gap as an open problem (Section 3.3).

> [!notation]
> - $C$ — the constant in the minimax lower bound, depending on the network class and the sub-Gaussian class.
> - $\Gamma$ — the bound on the norm of the mean of each distribution.
> - $M$ — the symbol of the layer-norm bound $M_F(i)$.
> - $F$ — the label of the Frobenius parameter set $\mathcal{W}_F$ and the bound $M_F$.
> - $\mu$, $\nu$ — the two distributions compared; $\hat\mu$, $\hat\nu$ are their empirical versions.
> - $\mathcal{W}$ — the compact parameter sets $\mathcal{W}_F$ and $\mathcal{W}_{1,\infty}$.

## What this note holds

The text is arXiv's rendering of 1811.01054. The record carries no journal reference; the arXiv comment says it is to appear in NeurIPS 2018, and the OpenReview record gives NeurIPS 2018, pages 3849–3858.
