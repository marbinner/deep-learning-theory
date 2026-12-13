---
type: conjecture
summary: Most solutions that SGD reaches can be permuted so that the loss barrier between any two of them is near zero, above a width threshold.
status: open
provenance: published
source: "[[entezari2022role]]"
locator: "Conjecture 1"
assumes: ["[[Width above a threshold]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, objective]
shows: ["[[Linear mode connectivity modulo permutation]]"]
quantity: ["[[Loss barrier along a linear path]]"]
review: draft
---

Let $f(\theta)$ be a feedforward network with parameters $\theta$, let $\mathcal{P}$ be the set of its [[Permutation symmetry of a neural network|permutation symmetries]], and let $\mathrm{Bar}$ be the [[Loss barrier along a linear path|loss barrier]]. The conjecture is that there is a [[Width above a threshold|width threshold]] $m_{\min}$ such that for every network of width at least $m_{\min}$ there are a set $\mathcal{S}$ of parameter vectors and a map $Q$ from $\mathcal{S}$ to $\mathcal{P}$ with the following two properties: for any $\theta_1, \theta_2 \in \mathcal{S}$,

$$\mathrm{Bar}\bigl(Q(\theta_1)(\theta_1), \theta_2\bigr) \approx 0,$$

and an [[Stochastic gradient descent (definition)|SGD]] solution $\theta$ belongs to $\mathcal{S}$ with high probability. In words: above a width that the network and the accuracy fix, almost every solution that SGD reaches can be relabelled so that it is joined to every other by a straight line of near-constant loss.

```quote
Conjecture 1 . Let $f(\theta)$ be the function representing a feedforward network with parameters $\theta\in\mathbb{R}^{k}$, $\mathcal{P}$ be the set of all valid permutations for the network, $P:\mathbb{R}^{k}\times\mathcal{P}\rightarrow\mathbb{R}^{k}$ be the function that applies a given permutation to parameters and returns the permuted version, and $B(\cdot,\cdot)$ be the function that returns barrier value between two solutions as defined in Equation 1. Then, there exists a width $h>0$ such that for any network $f(\theta)$ of width at least $h$ the following holds: There exist a set of solutions $\mathcal{S}\subseteq\mathbb{R}^{k}$ and a function $Q:\mathcal{S}\rightarrow\mathcal{P}$ such for any $\theta_{1},\theta_{2}\in\mathcal{S}$, $B(P(\theta_{1},Q(\theta_{1})),\theta_{2})\approx 0$ and with high probability over an SGD solution $\theta$, we have $\theta\in\mathcal{S}$.
```

> [!notation]
> - $\mathcal{P}$ — the set of permutation symmetries of the network.
> - $\mathcal{S}$ — the set of solutions that the conjecture is about.
> - $Q$ — the map that assigns to each solution in $\mathcal{S}$ the permutation that brings it into the common basin.

## Remarks

- The source states the conjecture for "most SGD solutions" and writes the barrier as approximately zero; it does not give a rate at which the probability or the barrier approaches its limit, and it does not say how the width threshold depends on the input dimension or the accuracy.
- The conjecture is not proved. [[Wide one-hidden-layer ReLU networks are linearly mode connected at initialization modulo permutation]] proves the analogous statement at random initialization for a one-hidden-layer ReLU network, and [[entezari2022role]] says that extending it to trained networks is open. For two-layer networks trained by one-pass SGD in the mean-field regime, with a bounded Lipschitz activation, that extension is proved: [[Two wide two-layer networks trained by SGD in the mean-field regime are linearly mode connected modulo permutation]].
- The restriction to SGD solutions is essential: [[A pair of perfectly fitting networks can fail to be linearly mode connected modulo permutation]] constructs two networks that fit a task perfectly and have no permutation that connects them. The conjecture does not say that every pair of networks is connected, only that the solutions SGD reaches are.
- The source motivates the conjecture by the observation that permutation invariance is the symmetry that SGD does not balance: the rescaling symmetry of a homogeneous activation is broken towards balanced weights by the implicit bias of SGD, while all permutations are equally likely (Section 3.1).
