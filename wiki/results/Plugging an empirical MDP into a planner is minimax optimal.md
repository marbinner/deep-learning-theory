---
type: result
summary: "In a finite discounted MDP with a generative model, any high-accuracy policy of the empirical MDP built from its samples is epsilon-optimal in the true MDP, at a sample size minimax optimal up to a logarithmic factor."
rigor: proved
kind: theorem
provenance: published
source: "[[agarwal2019model]]"
locator: "Theorem 1"
assumes: ["[[Discounted Markov decision process]]", "[[Generative model for a discounted Markov decision process]]", "[[All stationary policies]]"]
independent-of: [initialization, objective, algorithm, regime]
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let $M$ be a finite [[Discounted Markov decision process]] with rewards in $[0,1]$, and suppose the learner has a [[Generative model for a discounted Markov decision process]] for it, drawing $N$ samples at every state-action pair. Let $\widehat{M}$ be the empirical MDP of these samples and let $\widehat{g}$ be any policy whose action values in $\widehat{M}$ are within $\varepsilon_{\text{opt}}$ of the optimal ones in $\widehat{M}$. If $\delta>0$ and $\varepsilon\in(0,(1-\gamma)^{-1/2}]$ and

$$N\geq\frac{c\gamma\log\big(c\,|\mathcal{S}|\,|\mathcal{A}|(1-\gamma)^{-1}\delta^{-1}\big)}{(1-\gamma)^{3}\varepsilon^{2}},$$

then with probability at least $1-\delta$,

$$Q^{\widehat{g}}\geq Q^\star-\varepsilon-\frac{9\varepsilon_{\text{opt}}}{1-\gamma}\quad\text{and}\quad V^{\widehat{g}}\geq V^\star-\varepsilon-\frac{9\varepsilon_{\text{opt}}}{1-\gamma},$$

where $c$ is an absolute constant and $\gamma\geq 1/2$. With $\varepsilon_{\text{opt}}$ of order $(1-\gamma)\varepsilon$, the policy is $\varepsilon$-optimal, and this sample size is unimprovable up to a logarithmic factor.

```quote
#### Theorem 1 .
Suppose $\delta>0$ and $\varepsilon\in(0,(1-\gamma)^{-1/2}]$.
Let $\widehat{\pi}$ be any $\varepsilon_{\text{opt}}$-optimal policy for $\widehat{M}$,
i.e.
$\lVert \widehat{Q}^{\widehat{\pi}}-\widehat{Q}^{\star}\lVert_{\infty}\leq\varepsilon_{\text{opt}}$.
If
$$N\geq\frac{c\gamma\log\big(c\,|\mathcal{S}|\,|\mathcal{A}|(1-\gamma)^{-1}\delta^{-1}\big)}{(1-\gamma)^{3}\varepsilon^{2}},$$
we have
$$Q^{\widehat{\pi}}\geq Q^{\star}-\varepsilon-\frac{9\varepsilon_{\text{opt}}}{(1-\gamma)}\quad\text{and}\quad V^{\widehat{\pi}}\geq V^{\star}-\varepsilon-\frac{9\varepsilon_{\text{opt}}}{(1-\gamma)},$$
with probability at least $1-\delta$, where $c$ is an absolute constant, provided $\gamma\geq 1/2$.
```

> [!notation]
> - $\widehat{M}$ — the empirical MDP built from the samples of the generative model.
> - $\widehat{g}$ — the policy that is (nearly) optimal in $\widehat{M}$.
> - $\widehat{Q}$ — the action-value function in $\widehat{M}$.
> - $N$ — the number of samples drawn at each state-action pair.
> - $\varepsilon$ — the suboptimality tolerance of the policy in the true MDP.
> - $\varepsilon_{\text{opt}}$ — the accuracy with which the planner solves the empirical MDP.
> - $\delta$ — the failure probability.
> - $c$ — an absolute constant.

## Proof

The source proves it in Section 4 by a direct uniform-convergence argument over the value functions of all policies of the empirical MDP: it bounds the deviation of the empirical transition model from the true one, propagates it through the Bellman backup, and controls the value estimates with a self-bounding argument (Lemma 10), rather than by variance reduction.

## Remarks

- The result is information-theoretic in the sample size: the lower bounds of Azar et al. (2012) and Sidford et al. (2018) match it up to a logarithmic factor in the regime $\varepsilon\in(0,1]$.
- It holds for any planner that solves the empirical MDP to accuracy $\varepsilon_{\text{opt}}$, so the algorithm design is decoupled from the sampling; value iteration and policy iteration both instantiate it (Section 3 of the source).
- It says nothing about exploration: the generative model hands the learner every state-action pair it asks for, which a single trajectory does not.
- The policies it compares are the source's stationary policies, which its Setting (Section 2) defines as maps from states to actions — the deterministic stationary policies; the transition matrix $P^{\pi}$ of the proof is built from a deterministic policy (Section 4). [[All stationary policies]] is the larger class of maps from states to distributions over actions, a superset of the source's class that the source does not state the theorem for; in a finite discounted MDP a deterministic optimal policy exists (the survey's Sections 2 and 3.1.2, citing Puterman), so the deterministic and randomized optima agree. The objective (maximizing the discounted return) and the algorithm (any optimization oracle that returns an $\varepsilon_{\text{opt}}$-optimal policy of $\widehat{M}$, value or policy iteration among them) are free, as is the initialization, so those three are listed under `independent-of`.