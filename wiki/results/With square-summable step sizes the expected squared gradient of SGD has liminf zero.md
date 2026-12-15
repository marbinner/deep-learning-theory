---
type: result
summary: With unbiased bounded-variance gradients on a smooth objective bounded below, stochastic gradient descent with divergent-sum and square-summable step sizes has expected squared gradient liminf zero and vanishing weighted average.
rigor: proved
kind: theorem
provenance: published
source: "[[bottou2018optimization]]"
locator: "Theorems 4.9 and 4.10"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Lipschitz gradient of the training objective]]", "[[Objective bounded below on an open set containing the iterates]]", "[[The stochastic gradient is unbiased with bounded variance along the iterates]]", "[[Step sizes with divergent sum and square-summable squares]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Convergence of SGD on nonconvex objectives]]"]
review: draft
---

Let the training objective $\mathcal{L}$ have a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]), and let the iterates lie in an open set on which $\mathcal{L}$ is bounded below by $L_{\inf}$ ([[Objective bounded below on an open set containing the iterates]]). Let the stochastic gradient of [[Stochastic gradient descent (definition)|stochastic gradient descent]] be an unbiased estimate of the gradient with variance at most $\nu^2$ at every iterate (for all $t$), the special case of the source's Assumption 4.3 in which its constants `M` and `M_V` are the variance bound and zero and its `\mu` and `\mu_G` are one ([[The stochastic gradient is unbiased with bounded variance along the iterates]]), and let its step sizes satisfy [[Step sizes with divergent sum and square-summable squares]]. Run the iteration from $\theta_0$, and let $A_T := \sum_{t=0}^{T-1} \eta_t$ be the accumulated step size. Then

$$\liminf_{t \to \infty} \mathbb{E}\bigl[ \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2 \bigr] = 0 ,$$

and

$$\lim_{T \to \infty} \mathbb{E}\left[ \sum_{t=0}^{T-1} \eta_t \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2 \right] < \infty , \qquad \mathbb{E}\left[ \frac{1}{A_T} \sum_{t=0}^{T-1} \eta_t \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2 \right] \xrightarrow{T \to \infty} 0 .$$

```quote
Under Assumptions 4.1 and 4.3, suppose that the SG method (Algorithm 4.1) is run with a stepsize sequence satisfying (4.19). Then

$$\liminf_{k\rightarrow\infty}\,\mathbb{E}[\|\nabla F(w_{k})\|^{2}_{2}]=0\,.$$

(4.29)

[...]

Under Assumptions 4.1 and 4.3, suppose that the SG method (Algorithm 4.1) is run with a stepsize sequence satisfying (4.19). Then, with $A_{K}:=\sum_{k=1}^{K}\alpha_{k}$,

$\displaystyle\lim_{K\to\infty}\mathbb{E}\left[\sum_{k=1}^{K}\alpha_{k}\|\nabla F(w_{k})\|^{2}_{2}\right]$
$\displaystyle<\infty$

(4.30a)

$\displaystyle\text{and therefore}\ \ \mathbb{E}\left[\frac{1}{A_{K}}\sum_{k=1}^{K}\alpha_{k}\|\nabla F(w_{k})\|^{2}_{2}\right]$
$\displaystyle\xrightarrow{K\rightarrow\infty}0.$

(4.30b)
```

> [!notation]
> - $A_T$ — the accumulated step size over the first $T$ steps, $\sum_{t=0}^{T-1} \eta_t$.
> - $T$ — the number of steps of the run.

## Proof

In the source, Theorems 4.9 and 4.10, both proved from the descent inequality of its Lemma 4.4 by summing $\eta_t$ times the squared gradient over the steps and using that the objective is bounded below and the squares of the step sizes sum to a finite constant. The first conclusion follows from the weighted average and the divergence of the sum of the step sizes. The theorem is stated there under the source's Assumption 4.3; the unbiased bounded-variance case is the special case with the descent constant one and the variance bound as the constant in its variance condition.

## Remarks

- The source writes the objective `F`, the iterates `w_k`, the step sizes `α_k`, the smoothness constant `L`, the lower bound `F_{\inf}` and the accumulated step sizes `A_K`; this note writes $\mathcal{L}$, $\theta_t$, $\eta_t$, $U$, $L_{\inf}$ and $A_T$. Its index runs from $0$ where the source's runs from $1$.
- Theorem 4.9 of the source is the weaker conclusion that the expected squared gradient cannot stay bounded away from zero; Theorem 4.10 is the weighted-average statement that implies it. The source says it states the first because a liminf result is all that follows for some other methods and is easy to remember.
- The boundedness condition is that of the source's Assumption 4.3(a), only over an open set containing the iterates; the stronger global condition [[Objective bounded below by its smallest value]] would also suffice.
- The result is about the expected squared gradient along a weighted average or a subsequence; the source also states, under a twice differentiability condition and a Lipschitz derivative of the squared gradient, that the full expectation tends to zero (its Corollary 4.12). This note does not include that stronger hypothesis.
