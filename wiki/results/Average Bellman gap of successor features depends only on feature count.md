---
type: result
summary: "For Gaussian and goal-reaching reward models, the average squared Bellman gap of projected successor features depends only on the number of independent features, not on their choice."
rigor: proved
kind: proposition
provenance: published
source: "[[ollivier2025which]]"
locator: "Section 4, Proposition 6, Equation (22)"
assumes: ["[[Discounted Markov decision process]]", "[[All stationary policies]]", "[[Agnostic downstream reward models]]"]
independent-of: [data, initialization, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Regularized successor features]]"]
review: draft
---

Let $M$ be a finite [[Discounted Markov decision process]] with reference policy $g_0$, stationary state-action distribution $\nu$ and $m$ linearly independent features $\xi$. For a reward $r$, let $\hat Q$ be the action-value function estimated by [[Regularized successor features]] with weight $\zeta$ obtained by projection onto the features. For either the random Gaussian reward model or the random goal-reaching model, on average over $r$,

$$\mathbb{E}_r\left\lVert\hat Q-r-\gamma P_{g_0}\hat Q\right\rVert_{L^2(\nu)}^2=\lvert\mathcal{S}\rvert\lvert\mathcal{A}\rvert-m.$$

```quote
#### Proposition 6 (Average Bellman gaps do not depend on the features).

Given a reward $r$, let $\hat{Q}(s,a)\mathrel{\mathop{:}}=z^{\!\top}\!\psi(s,a)$ be the
$Q$-function (17) estimated by regularized successor features, with $z$ given
by (16). Assume the features are linearly independent.

Then, for either the random Gaussian reward or the random goal-reaching reward of Section 3, on
average for $r$ in the model,
the norm of the Bellman gaps of $\hat{Q}$ only depends on the
number of features $d$. More precisely,

$$\mathbb{E}_{r}\left\lVert\hat{Q}-r-\gamma P_{\pi_{0}}\hat{Q}\right\rVert^{2}_{L^{2}(\rho)}=\#S\times\#A-d$$

(22)

where the expectation is over a random reward $r$ from the model.
```

> [!notation]
> - $g_0$ — the reference policy.
> - $\nu$ — the stationary state-action distribution of $g_0$.
> - $\xi$ — the feature map.
> - $\hat Q$ — the action-value function estimated by regularized successor features.
> - $P_{g_0}$ — the state-action transition operator under $g_0$.

## Proof

The source notes that the Bellman gap of the projected action-value function is the orthogonal projection residual of the reward onto the span of the features in $L^2(\nu)$; for the isotropic Gaussian reward and the scaled goal-reaching reward the expected squared residual has the same trace form, equal to the total dimension minus the number of retained independent features.

## Remarks

- The source writes the transition operator as `P_{\pi_0}`, the policy as `\pi_0`, the stationary distribution as `\rho` and the feature count as `d`; this note writes $g_0$, $\nu$ and $m$.
- The result says the expected Bellman gap is a poor criterion for choosing features: it only counts dimensions, whereas the expected regularized return in [[Expected regularized return of successor features depends on a trace term]] depends on which subspace is retained.
