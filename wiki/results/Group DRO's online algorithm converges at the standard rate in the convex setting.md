---
type: result
summary: "Group DRO's online algorithm, which interleaves SGD on the parameters with exponentiated gradient ascent on the group weights, has an O(1/sqrt(T)) convergence rate for the average iterate in the convex setting."
rigor: proved
kind: theorem
provenance: published
source: "[[sagawa2020distributionally]]"
locator: "Proposition 2"
assumes: ["[[Convex loss in the parameters]]", "[[Groups given by label and spurious attribute]]"]
independent-of: [architecture, initialization, regime]
models: []
architectures: []
shows: []
quantity: []
review: draft
---

Suppose the loss $\ell(\cdot; (x,y))$ is non-negative, convex, Lipschitz in its first argument with constant $L_{\nabla}$ and bounded by $M_{\ell}$ for every $(x, y)$, the parameter set $\Theta \subseteq \mathbb{R}^d$ is convex with $\lVert \theta \rVert_2 \leq D_{\Theta}$, and the groups are as in [[Groups given by label and spurious attribute]]. Then the average iterate $\bar{\theta}^{(1:T)}$ of the online algorithm — [[Stochastic gradient descent (definition)|SGD]] on $\theta$ interleaved with exponentiated gradient ascent on the group weights $q$, each step sampling a group uniformly and updating $q_g$ by $\exp(\varsigma \, \ell)$ — achieves expected error

$$\mathbb{E}[\varepsilon_T] \leq 2m \sqrt{\frac{10\,(D_{\Theta}^2 L_{\nabla}^2 + M_{\ell}^2 \log m)}{T}},$$

where $\varepsilon_T$ is the duality gap of the average iterate against the best pair $(\theta, q)$ (Equation 8 of the source): the standard $O(1/\sqrt{T})$ rate, with the constant growing with the number of groups $m$ (Proposition 2).

```quote
Suppose that the loss $\ell(\cdot;(x,y))$ is non-negative, convex, $B_{\nabla}$-Lipschitz continuous, and bounded by $B_{\ell}$ for all $(x,y)$ in $\mathcal{X}\times\mathcal{Y}$, and $\|\theta\|_{2}\leq B_{\Theta}$ for all $\theta\in\Theta$ with convex $\Theta\subseteq\mathbb{R}^{d}$. Then, the average iterate of Algorithm 1 achieves an expected error at the rate [...] where the expectation is taken over the randomness of the algorithm.
```

> [!notation]
> - $g$ — one group of [[Groups given by label and spurious attribute]]; the wiki's $g$ for the stochastic gradient belongs to [[Stochastic gradient descent (definition)]] and this note does not use it.
> - $\varepsilon_T$ — the error of the average iterate: the duality gap $\max_q L(\bar{\theta}^{(1:T)}, q) - \min_\theta \max_q L(\theta, q)$, with $L(\theta, q)$ the expected worst-case loss.
> - $T$ — the number of algorithm iterations.
> - $q$ — the group weights, a point of the simplex over the groups; $q_g$ the weight of group $g$.
> - $L_{\nabla}$ — the Lipschitz constant of the loss; the source writes it with its letter `B` subscripted `∇`, upright `B` being the wiki's batch size.
> - $M_{\ell}$ — the bound on the loss; the source writes it `B` subscripted `ℓ`.
> - $D_{\Theta}$ — the radius of the parameter set; the source writes it `B` subscripted `Θ`.
> - $\varsigma$ — the step size of the group-weight ascent, `\eta_q` in the source, and of the SGD on the parameters, `\eta_θ`; upright `\eta` being the wiki's learning rate.

## Proof

The source proves it in its Appendix A.2 by applying the convergence result of Nemirovski et al. (2009) for stochastic mirror descent with a strongly convex proximal setup, to the minimax form of the group DRO objective (its Equation 7).

## Remarks

- The guarantee is for the convex setting only; the source states that its experiments are non-convex overparameterized networks, for which no guarantee applies (Section 5), and that the algorithm is what its empirical results use.
- The rate is in expectation over the randomness of the algorithm — the uniform group sampling and the minibatches — and the constant degrades with $m$ through $\sqrt{\log m}$ and the factor $2m$.
- The key improvement over the earlier group DRO algorithm (Oren et al., 2019) is that $q$ is updated by gradients rather than by picking the worst group at each iteration, which the source reports as important for stability and for the guarantee (Section 5).