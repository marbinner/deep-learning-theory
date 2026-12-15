---
type: result
summary: In a tabular average-reward MDP with delayed, composite and partially anonymous rewards, DUCRL2 has regret bounded by a horizon term plus an additive term proportional to the reward-spillover bound and (SA)^3.
kind: theorem
rigor: proved
provenance: published
source: "[[mondal2023delayed]]"
locator: "Theorem 1"
assumes: ["[[Reward components are non-negative, bounded and mutually independent]]", "[[Reward spillover is bounded by d]]"]
independent-of: [architecture, initialization]
uses: []
shows: []
quantity: []
models: []
architectures: []
review: draft
---

Consider an infinite-horizon average-reward MDP with finite state space of size $S_{\mathrm{mdp}}$ and action space of size $A_{\mathrm{mdp}}$ and diameter $D_{\mathrm{diam}}$, in which rewards are delayed, composite and partially anonymous, the reward components satisfy [[Reward components are non-negative, bounded and mutually independent]], and their spillover satisfies [[Reward spillover is bounded by d]]. For any $T_{\mathrm{hor}}>1$ and $\delta_{\mathrm{conf}}\in(0,1)$, the DUCRL2 algorithm run for $T_{\mathrm{hor}}$ steps has, with probability at least $1-\delta_{\mathrm{conf}}$, regret at most

$$34 D_{\mathrm{diam}} S_{\mathrm{mdp}} \sqrt{A_{\mathrm{mdp}} T_{\mathrm{hor}}\log(T_{\mathrm{hor}}/\delta_{\mathrm{conf}})} + 2 d_{\mathrm{sp}} (S_{\mathrm{mdp}} A_{\mathrm{mdp}})^3 \left[\log_2\left(\frac{8 T_{\mathrm{hor}}}{S_{\mathrm{mdp}} A_{\mathrm{mdp}}}\right)\right]^2.$$

The delay enters as an additive term proportional to $d_{\mathrm{sp}}$ and $(S_{\mathrm{mdp}}A_{\mathrm{mdp}})^3$, not as a multiplicative factor on the horizon term.

```quote
#### Theorem 1

Let $D\triangleq D(M)$. With probability at least $1-\delta$, $\delta\in(0,1)$, for arbitrary initial state $s$, the regret accumulated by the algorithm $\mathrm{DUCRL2}$ over $T>1$ steps can be bounded above as follows.

$\displaystyle\mathrm{Reg}(s,\mathrm{DUCRL2},M,T)\leq 34DS\sqrt{AT\log\left(\frac{T}{\delta}\right)}+2d(SA)^{3}\left[\log_{2}\left(\frac{8T}{SA}\right)\right]^{2}$

(8)
```

> [!notation]
> - $T_{\mathrm{hor}}$ — the number of interaction steps; the source writes `T`.
> - $S_{\mathrm{mdp}}$, $A_{\mathrm{mdp}}$ — the numbers of states and actions; the source writes `S` and `A`.
> - $D_{\mathrm{diam}}$ — the diameter of the MDP; the source writes `D`.
> - $\delta_{\mathrm{conf}}$ — the failure probability in the high-probability bound; the source writes `\delta`.

## Proof

The source proves the bound in Section 4.1 and its appendix: DUCRL2 runs in epochs and estimates rewards from the partially anonymous delayed observations, with the spillover bound $d_{\mathrm{sp}}$ loosening the confidence radius of the reward estimates; the extra additive term proportional to $d_{\mathrm{sp}}(S_{\mathrm{mdp}}A_{\mathrm{mdp}})^3$ accounts for this delayed spillover, while the usual optimistic exploration analysis gives the horizon term ([[mondal2023delayed]], Section 4.1).

## Remarks

- The bound is an additive impact in the spillover parameter $d_{\mathrm{sp}}$, not in a count of irrelevant decisions between a remote action and its outcome; the source says $d_{\mathrm{sp}}$ is upper-bounded by the maximum reward delay and requires it as an input to the algorithm ([[mondal2023delayed]], Section 3 and Section 4.2).
- The model imposes partial anonymity: the learner observes the aggregate delayed reward for each state, not for each state-action pair individually; the paper says the analysis fails for full anonymity ([[mondal2023delayed]], Section 4.2).
- The source argues a matching lower bound of order the square root of the horizon term plus the spillover bound by combining the immediate-feedback lower bound with the lack of feedback in the first $d_{\mathrm{sp}}$ steps of a constant-delay instance ([[mondal2023delayed]], Section 4).
