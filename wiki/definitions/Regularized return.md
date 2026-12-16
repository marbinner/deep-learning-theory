---
type: definition
kind: quantity
summary: "The expected discounted return of a policy for a reward penalised by the KL divergence between the policy and a reference policy, with temperature T."
source: "[[ollivier2025which]]"
locator: "Section 2.2, Definition 1"
uses: ["[[Discounted Markov decision process]]"]
review: draft
---

Let $M$ be a [[Discounted Markov decision process]], let $g_0$ be a reference policy, let $\nu$ be the stationary distribution of state-action pairs under $g_0$, and let $\nu_S$ be its marginal over states. For a temperature $T\geq0$ and a policy $g$, the regularized reward is

$$\bar r(s,a)=r(s,a)-T\,\operatorname{KL}\bigl(g(s),g_0(s)\bigr),$$

and the **regularized return** of $g$ for reward $r$ is

$$G^g_r=\mathbb{E}_{s_0\sim\nu_S}\left[\sum_{t=0}^{\infty}\gamma^t \bar r(s_t,a_t)\mid s_0,g\right].$$

A policy is regularized-optimal for $r$ if it maximizes $G^g_r$.

```quote
#### Definition 1 (Regularized return).

Let $T\geqslant 0$ be
a temperature parameter. We define the regularized reward function
for a policy $\pi$ as

$$\bar{r}(s,a)\mathrel{\mathop{:}}=r(s,a)-T\,\mathrm{KL}\!\left(\pi(s)\,|\hskip-0.6458pt|\,\pi_{0}(s)\right)$$

(10)

where $\mathrm{KL}\!\left(\pi(s)\,|\hskip-0.6458pt|\,\pi_{0}(s)\right)$ is the Kullback–Leibler divergence between
the policies $\pi_{0}$ and $\pi$ at $s$.

We define the regularized return of policy $\pi$ for reward $r$ as
its expected return for the regularized reward, namely,

$$G^{\pi}_{r}\mathrel{\mathop{:}}=\mathbb{E}_{s_{0}\sim\rho}\left[\sum_{t\geqslant 0}\gamma^{t}\bar{r}(s_{t},a_{t})\mid s_{0},\pi\right]$$

(11)

and we say that a policy is regularized-optimal for $r$ if it maximizes
$G^{\pi}_{r}$.
```

> [!notation]
> - $g_0$ — the reference policy, with respect to which the KL divergence is taken.
> - $\nu$ — the stationary distribution of state-action pairs under $g_0$.
> - $T$ — the temperature of the KL penalty.
> - $\bar r$ — the regularized reward function.
> - $G^g_r$ — the regularized return of policy $g$ for reward $r$.

## Remarks

- The source writes the reference and evaluated policies as `\pi_{0}` and `\pi`, the stationary state-action distribution as `\rho`, and the state marginal as `\rho_{S}`; this note writes $g_0$, $g$, $\nu$ and $\nu_S$, because $\pi$ is the circle constant. The source writes the expectation from `\rho` in Equation (11) while defining `\rho` over state-action pairs; this note uses the state marginal $\nu_S$.
- For large $T$, the maximizer is within order $1/T$ of $g_0$ and the differences between variants of the KL penalty are of order $1/T^2$, as the source notes after the definition.
