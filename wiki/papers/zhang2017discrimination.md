---
type: paper
title: "On the Discrimination-Generalization Tradeoff in GANs"
authors: [Pengchuan Zhang, Qiang Liu, Dengyong Zhou, Tao Xu, Xiaodong He]
year: 2018
venue: "International Conference on Learning Representations (ICLR) 2018"
arxiv: "1711.02771"
summary: Shows that a neural distance is discriminative when the linear span of its discriminator class is dense in bounded continuous functions, and that its generalization error is controlled by the discriminator class alone.
review: draft
---

## What it shows

- A discriminator class $\mathcal{F}$ is discriminative for the integral probability metric $d_{\mathcal{F}}$ when the linear span of $\mathcal{F}$ is dense in the bounded continuous functions under the uniform norm, and this condition is necessary on compact spaces (Theorem 2.2). Single-neuron networks with a homogeneous activation `\max\{u,0\}^\alpha` for a positive integer $\alpha$ and a bounded parameter set whose nonnegative scalar multiples fill $\mathbb{R}^{d+1}$ already have a dense span of this kind (Corollary 2.4).
- Under an even discriminator class bounded by $\Delta$, a generator distribution within $\varepsilon$ of the empirical optimum of the GAN objective has its excess population neural distance bounded by twice the Rademacher complexity of the discriminator class, a sampling term of order $\sqrt{\log(1/\delta)/n}$, and $\varepsilon$, with no generator-class complexity entering the bound (Theorem 3.1 and Eq. (12)).
- For a parametric discriminator class of $p$ parameters in $[-1,1]^p$ whose functions are Lipschitz in the parameters, the bound is the excess above the best generator plus $O((pJ+\Delta\sqrt{\log(1/\delta)})/\sqrt{n})+\varepsilon$ (Corollary 3.3). For one ReLU neuron on the unit ball, Corollary 3.2 bounds the excess above the best generator plus $C/\sqrt{n}+\varepsilon$, where $C=4\sqrt{2}+4\sqrt{\log(1/\delta)}$; assuming zero modeling error and optimization error, the neural distance decays at rate $n^{-1/2}$ and the bounded Lipschitz distance at $\tilde{O}(n^{-1/(d+3)})$.

## Limits

- The bound controls the population evaluation metric of a computed generator $\nu_n$ given an empirical sample from the data distribution and an approximate empirical optimizer; it assumes no fresh sample from the generator and says nothing about how training finds $\nu_n$.
- The inequality bounds a gap above the best generator in the generator class, not the distance to the data distribution unless the generator class contains the data distribution or approximates it.
- The rate in Corollary 3.2 for bounded Lipschitz distance slows with the input dimension, and the paper notes that the discriminator class must trade discriminative power against generalization (Section 3.1).

> [!notation]
> - $\Delta$ — the uniform bound on the absolute value of a discriminator.
> - $\varepsilon$ — the empirical optimization error of the generator.
> - $\delta$ — the failure probability of the bound.
> - $\nu$ — the generator distribution.
> - $J$ — the Lipschitz constant of the discriminator class in its parameters.
> - $\alpha$ — a positive integer exponent of the homogeneous activation.
> - $C$ — the constant $4\sqrt{2}+4\sqrt{\log(1/\delta)}$ in Corollary 3.2.

## What this note holds

The text is arXiv's rendering of 1711.02771. Its record carries no journal reference; the venue ICLR 2018 is recorded in its arXiv comment and in the OpenReview record of the paper.
