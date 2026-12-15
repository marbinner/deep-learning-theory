---
type: result
summary: "In a finite discounted MDP with an i.i.d. batch, VI-LCB has expected suboptimality O(sqrt(S C* / ((1-gamma)^5 n))) under single-policy concentrability."
rigor: proved
kind: theorem
provenance: published
source: "[[rashidinejad2021bridging]]"
locator: "Theorem 6"
assumes: ["[[Discounted Markov decision process]]", "[[Independent batch of transitions]]", "[[Single-policy concentrability]]", "[[Value iteration with lower confidence bound]]"]
independent-of: [architecture, initialization, regime]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

Let a finite [[Discounted Markov decision process]] with discount factor $\gamma\in[0,1)$, finite state space $\mathcal{S}$, finite action space $\mathcal{A}$ and bounded reward have a batch $D$ of $n$ transitions satisfying [[Independent batch of transitions]], and suppose a deterministic stationary optimal policy $g^\star$ satisfies [[Single-policy concentrability]] with coefficient $C^\star<\infty$. Then the policy $\hat g$ returned by [[Value iteration with lower confidence bound]] with confidence parameter $\delta=1/n$ satisfies, in expectation over the batch,

$$\mathbb{E}_D\bigl[J(g^\star)-J(\hat g)\bigr]\lesssim\min\!\left(\frac{1}{1-\gamma},\sqrt{\frac{\lvert\mathcal{S}\rvert C^\star}{(1-\gamma)^5 n}}\right).$$

If in addition $1\leq C^\star\leq 1+\frac{L\log n}{200(1-\gamma)n}$, then

$$\mathbb{E}_D\bigl[J(g^\star)-J(\hat g)\bigr]\lesssim\min\!\left(\frac{1}{1-\gamma},\frac{\lvert\mathcal{S}\rvert}{(1-\gamma)^4 n}\right),$$

where $L=2000\log\bigl(2(T+1)\lvert\mathcal{S}\rvert\lvert\mathcal{A}\rvert/\delta\bigr)$ is the confidence constant of the algorithm.

```quote
#### Theorem 6 (LCB sub-optimality, MDP) .

Consider a Markov decision process and assume that

$\displaystyle\max_{s,a}\frac{{d}^{\star}(s,a)}{\mu(s,a)}\leq C^{\star}.$

Then, for all $C^{\star}\geq 1$, policy $\hat{\pi}$ returned by Algorithm 3 with $\delta=1/N$ achieves

$\displaystyle\E_{\mathcal{D}}\left[J(\pi^{\star})-J(\hat{\pi})\right]\lesssim\min\left(\frac{1}{1-\gamma},\sqrt{\frac{SC^{\star}}{(1-\gamma)^{5}N}}\right).$

(20)

In addition, if $1\leq C^{\star}\leq 1+\frac{L\log(N)}{200(1-\gamma)N}$, we have a tighter performance upper bound

$\displaystyle\E_{\mathcal{D}}\left[J(\pi^{\star})-J(\hat{\pi})\right]\lesssim\min\left(\frac{1}{1-\gamma},\frac{S}{(1-\gamma)^{4}N}\right).$

(21)
```

> [!notation]
> - $g^\star$ — an optimal deterministic stationary policy
> - $J(g)$ — the expected discounted return of policy `g` from the initial state distribution.
> - $\mathcal{S}$ — the finite state space.
> - $C^\star$ — the single-policy concentrability coefficient of `g^\star`.
> - $T$ — the number of VI-LCB iterations
> - $\gamma$ — the discount factor.
## Proof

The source proves the theorem in Appendix C.5 by splitting the data across iterations, controlling the empirical Bellman error with a Hoeffding-based lower-confidence penalty, and using the monotone improvement step to save a factor of $1/(1-\gamma)$ in the bound; the second bound follows from the sharper concentration when $C^\star$ is within $O(\log n/n)$ of one.

## Remarks

- The upper bound scales linearly in $C^\star$ under the square root and recovers the imitation-learning rate $\lvert\mathcal{S}\rvert/((1-\gamma)^4 n)$ when $C^\star=1+O(\log n/n)$; the source notes this is the tabular analogue of its bandit bounds.
- The theorem assumes no function approximation; it is for tabular finite-state, finite-action MDPs, so the architecture part of the setup does not enter ([[Discounted Markov decision process]] specifies the tabular object).
- [[Single-policy coverage sets the tabular minimax rate]] gives the matching lower bound up to the horizon exponent; the source notes a gap in the intermediate regime $C^\star\in[1+\Omega(\log n/n),1+O(1)]$ where the lower bound depends on $C^\star-1$ and the upper bound on $C^\star$.