---
type: result
summary: In the limit of large width with a fixed sample, a deep linear Bayesian network with unit prior variance has an average kernel that is the input Gram matrix plus l over m times the difference of target and input Gram matrices.
rigor: heuristic
provenance: published
source: "[[zavatoneveth2022representation]]"
locator: "Section 4.1, Eq. (9)"
assumes: ["[[Deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Width to infinity with the sample size fixed]]", "[[Full-rank input Gram matrix]]"]
independent-of: ["target", "algorithm"]
quantity: ["[[Posterior feature kernel of a Bayesian network]]"]
about: ["[[Bayesian feature learning at finite width]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Take a [[Deep linear network (definition)|deep linear network]] with $L$ layers, of which $L-1$ are hidden, all of a common width $m$, and one output, $c = 1$, with [[Gaussian prior on the weights|independent Gaussian weights]] whose variance is one in every layer. Let the likelihood be the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] and let the inverse temperature $\beta \to \infty$. Let the width go to infinity with the sample size fixed, as in [[width to infinity with the sample size fixed]], and let the [[Full-rank input Gram matrix|input Gram matrix be invertible]].

Then for every hidden layer $l = 1, \dots, L-1$, the posterior average of the [[Posterior feature kernel of a Bayesian network|feature kernel]] is

$$\bigl\langle K^{(l)} \bigr\rangle = G_{xx} + \frac{l}{m}\Bigl( Y Y^\top - G_{xx} \Bigr) + O\Bigl(\frac{1}{m^2}, \frac{1}{\beta}\Bigr), \qquad G_{xx} = \frac{1}{d} X X^\top .$$

At low temperature the average kernel therefore moves from the input Gram matrix towards the target Gram matrix, by an amount $l/m$ that is linear in the depth and inversely proportional to the width. The source states the result before taking $\beta \to \infty$; the low-temperature limit is what leaves the two Gram matrices with unit coefficients.

> [!notation]
> - $G_{xx}$ — the $n \times n$ Gram matrix of the training inputs, $X X^\top / d$.
> - $Y$ — the $n \times c$ matrix of training labels, with $y_i^\top$ as its rows.

```quote
This result simplifies further at low temperatures, where, by the result of §3.2, we have

$$\displaystyle\frac{\langle K^{(\ell)}\rangle}{m_{\ell}^{2}}=G_{xx}+\bigg(\sum_{\ell^{\prime}=1}^{\ell}\frac{n_{d}}{n_{\ell^{\prime}}}\bigg)\left(m_{d}^{-2}G_{yy}-G_{xx}\right)+\mathcal{O}(n^{-2},\beta^{-1})$$

(9)

in the regime in which $G_{xx}$ is invertible. We thus obtain the simple qualitative picture that the low-temperature average kernels linearly interpolate between the input and output Gram matrices.
```

## Derivation

In the source, Section 4.1, from the perturbative correction of Conjecture 1 evaluated for a deep linear network with Isserlis' theorem (Appendix C), and Appendix D gives a direct derivation; the low-temperature limit is Section 3.2.

## Remarks

- The source writes the width as `n`, the depth as `d` (its number of layers, which counts the output layer as this note's $L$ does), the output dimension as `n_d` and the product of the prior variances up to layer `\ell` as `m_\ell^2`. This note sets every prior variance to one and writes the width as $m$, the number of layers as $L$ and the output dimension as $c$.
- The source's $G_{yy}$ is $Y Y^\top / c$; with one output the two agree.
- The statement keeps the source's $\beta$, which is its inverse temperature. The source's formula also holds away from $\beta \to \infty$, where $G_{yy}$ is conjugated by the inverse of $G_{xx}$ plus $(\beta m_d^2)^{-1}$ times the identity.
- The source reports that numerical experiments on two-hidden-layer linear networks trained by Langevin sampling on MNIST agree with the predicted $1/m$ decay and the factor of two between the first and second layer's deviations (Figure 1).