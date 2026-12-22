---
type: definition
kind: property
summary: An invariant set of a random process such that a start close enough to the set stays close to it for all time, with probability as near one as one likes.
source: "[[chen2023stochastic]]"
locator: "Definition 4.1"
uses: ["[[Invariant set of stochastic gradient descent]]"]
review: draft
---

Let $\theta_t$, $t\ge0$, be a random process in $\mathbb{R}^p$, and let $\mathcal{S}$ be a set that the process never leaves once it is inside. Write $\operatorname{dist}(\theta,\mathcal{S})$ for the Euclidean distance from $\theta$ to $\mathcal{S}$. The set is **stochastically attractive** if for every $\varepsilon>0$ and every $\rho>0$ there is a $\delta>0$ such that, from every start $\theta_0$ with $\operatorname{dist}(\theta_0,\mathcal{S})<\delta$,

$$\mathbb{P}\Bigl[\,\sup_{t\ge0}\operatorname{dist}(\theta_t,\mathcal{S})\ge\varepsilon\Bigr]\le\rho .$$

```quote
An invariant set $A\subset\mathbb{R}^{d}$ of a stochastic process $\{\theta_{t}\in\mathbb{R}^{d}:t\geq 0\}$ is stochastically attractive77 7 This property is called stochastic stability in [47]. if for any $\rho>0$ and $\epsilon>0$, there exists $\delta>0$ such that for any $\theta\in\mathbb{R}^{d}$ with the Euclidian distance $d(\theta,A)<\delta$,
```

> [!notation]
> - $\mathcal{S}$ — a set of parameters that the process does not leave.
> - $\operatorname{dist}(\theta,\mathcal{S})$ — the Euclidean distance from $\theta$ to the nearest point of $\mathcal{S}$.
> - $\varepsilon$ — the distance from the set that the process should not exceed.
> - $\rho$ — the largest probability with which it may exceed it.
> - $\delta$ — how close to the set the start has to be.

## Remarks

- **The word is stronger than the definition.** The process has to stay close to the set. The definition does not ask that the distance tends to zero. The source notes that control theory calls this property stochastic stability.
- **It is local.** It speaks of starts within a distance $\delta$ that may be very small. It does not say that training from a usual initialization comes near the set.
- It covers all times $t\ge0$, not a finite stretch of training.
