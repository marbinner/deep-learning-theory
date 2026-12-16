---
type: result
summary: Under approximate realizability and maximum-likelihood pretraining, the learned algorithm imitates the reduced expert algorithm in Hellinger distance and, with rewards bounded by one, in expected cumulative reward.
rigor: proved
kind: theorem
provenance: published
source: "[[lin2023transformers]]"
locator: "Section 3.1, Theorem 6"
assumes: ["[[Supervised pretraining on trajectories from a task distribution]]", "[[Rewards bounded in absolute value by one]]", "[[Approximate realizability of the expert algorithm]]", "[[Maximum-likelihood supervised pretraining on expert actions]]"]
independent-of: [initialization, algorithm, regime]
review: draft
---

Let the setting of [[Supervised pretraining on trajectories from a task distribution]] hold with reward bound $|r_t|\le 1$ almost surely ([[Rewards bounded in absolute value by one]]), let the algorithm class satisfy [[Approximate realizability of the expert algorithm|approximate realizability]] with tolerance $\varepsilon_{\mathrm{real}}$, and let $\widehat\theta$ be a solution of [[Maximum-likelihood supervised pretraining on expert actions|maximum-likelihood supervised pretraining]]. Let $\mathcal{R}=\mathcal{R}_{\overline{\mathsf{Alg}}_E,\mathsf{Alg}_0}$ be the distribution ratio between the reduced expert algorithm and the context algorithm, and let $\mathcal{C}_\Psi=\mathcal{C}_\Psi((nT)^{-2})$ be the covering number of the algorithm class at scale $(nT)^{-2}$. Then for a universal constant $c>0$, with probability at least $1-\delta$,

$$\mathbb{E}_{D_T\sim\mathbb{P}^{\mathsf{Alg}_E}_\Lambda}\left[\sum_{t\in[T]} \mathrm{D}_{\mathrm{H}}\bigl(\mathsf{Alg}_{\widehat\theta}(\cdot\mid D_{t-1},s_t),\overline{\mathsf{Alg}}_E(\cdot\mid D_{t-1},s_t)\bigr)\right] \le cT\sqrt{\mathcal{R}}\left(\sqrt{\frac{\log(\mathcal{C}_\Psi T/\delta)}{n}}+\sqrt{\varepsilon_{\mathrm{real}}}\right),$$

and with probability at least $1-\delta$ the difference of expected cumulative rewards between $\mathsf{Alg}_{\widehat\theta}$ and $\overline{\mathsf{Alg}}_E$ satisfies

$$\left|\mathfrak{R}_{\Lambda,\mathsf{Alg}_{\widehat\theta}}(T)-\mathfrak{R}_{\Lambda,\overline{\mathsf{Alg}}_E}(T)\right| \le cT^2\sqrt{\mathcal{R}}\left(\sqrt{\frac{\log(\mathcal{C}_\Psi T/\delta)}{n}}+\sqrt{\varepsilon_{\mathrm{real}}}\right).$$

```quote
Further assume that $|{r}_{t}|\leq 1$ almost surely. Then with probability at least $1-\delta$, the difference of the expected cumulative rewards between ${\mathsf{Alg}}_{\widehat{\theta}}$ and $\overline{\mathsf{Alg}}_{E}$ satisfies

$\displaystyle\Big|{\mathfrak{R}}_{{\Lambda},{\mathsf{Alg}}_{\widehat{\theta}}}({T})-{\mathfrak{R}}_{{\Lambda},\overline{\mathsf{Alg}}_{E}}({T})\Big|$
$\displaystyle\leq c{T}^{2}\sqrt{{\mathcal{R}}}\bigg(\sqrt{\frac{\log{\left[\mathcal{N}_{{\Theta}}\cdot{T}/\delta\right]}}{n}}+\sqrt{{\varepsilon}_{\sf real}}\bigg).$

(6)
```

> [!notation]
> - $\mathsf{Alg}$ — an algorithm in the class; $\mathsf{Alg}_0$ is the context algorithm, $\mathsf{Alg}_E$ the expert algorithm and $\mathsf{Alg}_{\widehat\theta}$ the learned algorithm at the maximum-likelihood parameter $\widehat\theta$.
> - $E$ — the label of the expert algorithm.
> - $\overline{\mathsf{Alg}}_E$ — the reduced expert algorithm: the conditional expectation of the expert algorithm given the observed trajectory and current state.
> - $\Psi$ — the parameter space of the algorithm class; the source writes it `{\Theta}`.
> - $\mathcal{R}$ — the distribution ratio of $\overline{\mathsf{Alg}}_E$ to $\mathsf{Alg}_0$, the source's `\mathcal{R}_{\overline{\mathsf{Alg}}_E,\mathsf{Alg}_0}`.
> - $\mathcal{C}_\Psi$ — the covering number of the algorithm class, in the source written `\mathcal{N}_{\Theta}`.
> - $T$ — the number of rounds or steps of a trajectory.
> - $D_t$ — the partial trajectory of states, actions and rewards up to step $t$.
> - $s_t$ — the state at step $t$ of a trajectory.
> - $r_t$ — the reward at step $t$ of a trajectory.
> - $\Lambda$ — the prior over decision-making environments.
> - $\mathrm{D}_{\mathrm{H}}$ — the Hellinger distance between two distributions over actions.
> - $\varepsilon_{\mathrm{real}}$ — the tolerance of approximate realizability.
> - $\mathfrak{R}_{\Lambda,\mathsf{Alg}}(T)$ — the expected cumulative reward over tasks from $\Lambda$ of algorithm $\mathsf{Alg}$ for $T$ steps; the source writes it `\mathfrak{R}_{\Lambda,\mathsf{Alg}}(T)`.
> - $\delta$ — the failure probability of the high-probability bound.
> - $c$ — a universal constant.

## Proof

The source proves the result in its Section D.1. The Hellinger bound is a maximum-likelihood generalization bound over the algorithm class, with a change of measure from the context algorithm's trajectory distribution to the reduced expert's distribution producing the factor $\sqrt{\mathcal{R}}$, and the approximate-realizability error producing the term $\sqrt{\varepsilon_{\mathrm{real}}}$. The reward-gap bound follows by summing the stepwise Hellinger distances over the horizon, using that a difference of expected cumulative rewards over $T$ steps is bounded by a multiple of $T$ times the sum of Hellinger distances when $|r_t|\le 1$.

## Remarks

- The result is stated for an arbitrary algorithm class and does not require the class to be induced by transformers. It is a statement about the maximizer of the likelihood, not about gradient descent finding it.
- The distribution ratio appears because the expert algorithm can generate trajectories differently from the context algorithm that collected the data; when the expert and context algorithms coincide, as in Algorithm Distillation, $\mathcal{R}=1$ and the gap bound reduces to the source's Eq. in Section 3.2.
- When the expert action is the optimal action of the environment, the reduced expert algorithm is the Thompson sampling algorithm under the source's Section 3.2 reading of [[lee2023supervised]], so this result bounds the gap of supervised pretraining to Thompson sampling.
- The source's bound scales with $T^2$; it does not claim this dependence is tight.
