---
type: result
summary: "With realizability and a constant concentrability coefficient, some offline RL problem with a value class of size two needs a number of samples polynomial in the state-space size."
rigor: proved
kind: theorem
provenance: published
source: "[[foster2022barriers]]"
locator: "Theorem 1.1"
assumes: ["[[Discounted Markov decision process]]", "[[Independent batch of transitions]]", "[[All-policy realizability]]", "[[Full concentratability]]"]
independent-of: [initialization, objective, algorithm, regime]
implies: ["[[Value profiles plus realizability do not give polynomial sample complexity]]"]
about: ["[[Coverage beyond observed actions]]"]
review: draft
---

For every integer $K_{\max}\geq9$ and every discount factor $\gamma\in(1/2,1)$, there exists a family $\mathcal{M}$ of finite [[Discounted Markov decision process|discounted Markov decision processes]] with $\lvert\mathcal{S}\rvert\leq K_{\max}$ and $\lvert\mathcal{A}\rvert=2$, a value-function class $\mathcal{F}$ with $\lvert\mathcal{F}\rvert=2$ that equals the set of optimal action-value functions $\{Q^\star_M:M\in\mathcal{M}\}$, and a data distribution $\mu$ such that [[All-policy realizability]] holds for every MDP in $\mathcal{M}$, $\mu$ satisfies [[Full concentratability]] with $C\leq16$, and any algorithm that receives a batch of $n<c\,K_{\max}^{1/3}$ transitions obeying [[Independent batch of transitions]] must satisfy

$$J(g^\star)-\mathbb{E}[J(\hat g)]\geq\frac{c'}{1-\gamma}$$

for some instance in $\mathcal{M}$, where $c$ and $c'$ are absolute positive constants.

```quote
#### Theorem 1.1 (Main theorem) .

For all $S\geq{}9$ and $\gamma\in(1/2,1)$, there exists a family of
MDPs $\mathcal{M}$ with $\lvert\mathcal{S}\rvert\leq{}S$ and $\lvert\mathcal{A}\rvert=2$, a value function class
$\mathcal{F}$ with $\lvert\mathcal{F}\rvert=2$, and a data distribution $\mu$ such that:

- 1.

We have $Q^{\pi}\in\mathcal{F}$ for all $\pi:\mathcal{S}\to\Delta(\mathcal{A})$ (all-policy realizability) and $C_{\mathrm{conc}}\leq{}{16}$ (concentrability)
for all models in $\mathcal{M}$.

- 2.

Any algorithm using less than $c\cdot{}S^{1/3}$ samples must have
$J(\pi^{\star})-\En\left[J(\widehat{\pi})\right]\geq{}c^{\prime}{/(1-\gamma)}$ for some
instance in $\mathcal{M}$, where $c$ and $c^{\prime}$ are absolute numerical
constants.
```

> [!notation]
> - $K_{\max}$ — the upper bound on the size of the state space, written `S` in the source.
> - $c$ — a positive absolute constant.
> - $J(g)$ — the expected discounted return of policy $g$ from the initial state distribution.
> - $\hat g$ — the policy returned by the algorithm.
> - $\alpha$, $\beta$ — transition probabilities from planted and unplanted intermediate states.
> - $\varepsilon$ — the suboptimality tolerance.
> - $\delta$ — the failure probability.

## Proof

The source proves the theorem in Section 2.2. The MDP family has an initial state, two actions, a set of intermediate states split into planted and unplanted subsets, and four self-looping terminal states. Transitions from planted states go to a terminal state of reward one and a zero-reward terminal state with probabilities $\alpha$ and $1-\alpha$, transitions from unplanted states go to a terminal state of reward $\alpha/\beta$ and the same zero-reward terminal state with probabilities $\beta$ and $1-\beta$, and rewards make all intermediate states share the same value. Two subfamilies with different $(\alpha,\beta)$ and different planted-set sizes have different optimal actions at the initial state and the same marginal distribution of next states from a uniform intermediate state. The data distribution is uniform over planted and unplanted states plus the initial and other terminal states, leaving the terminal state reachable only from unplanted states uncovered, which gives full concentratability with coefficient 16. The proof bounds the total variation distance between the dataset laws of the two subfamilies and applies Le Cam's method.

## Remarks

- The source states that this resolves the conjecture of Chen and Jiang (2019) in the positive. Since $\lvert\mathcal{F}\rvert=2$ and $C\leq16$, the lower bound $cK_{\max}^{1/3}$ cannot be bounded by a polynomial in $1/(1-\gamma)$, $C$, $\log\lvert\mathcal{F}\rvert$, $1/\varepsilon$ and $1/\delta$ as the state-space size grows.
- The theorem holds for every algorithm that receives the state-action transitions, without restricting it to value-profile access; it is therefore a lower bound in a wider class of algorithms than [[Value profiles plus realizability do not give polynomial sample complexity]] assumes. In the construction the action-value function of every policy equals the optimal one, so [[All-policy realizability]] holds, a stronger condition than [[Value-function realizability]].
- The source's Theorem 1.2 removes the strong over-coverage of Theorem 1.1 by restricting the data distribution to a mixture of admissible distributions, at the cost of a lower bound $c\min\{K_{\max}^{1/3}/(\log K_{\max})^2,2^{C/32},2^{1/(1-\gamma)}\}$ for every $C\geq64$.
- The source notes extensions to policy evaluation, to learning an $\varepsilon(1-\gamma)^{-1}$-suboptimal policy with a lower bound of order $K_{\max}^{1/3}/\varepsilon$, to linear function approximation in dimension two, and to finite-horizon MDPs with horizon three.
- The construction fails [[Pushforward concentrability]] because the terminal state reachable only from unplanted states is not covered by $\mu$, and it fails [[Bellman completeness]] because the Bellman backups of its value functions require one function for each planted subset.
