---
type: result
summary: "For a bounded reward and a discount factor below one, the optimal value function of an MDP whose reward and transitions are approximately invariant under a group is invariant to within the two defects over the discount."
rigor: proved
kind: theorem
provenance: published
source: "[[park2025approximately]]"
locator: "Theorem 1"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Approximate equivariance and sample size]]"]
models: []
architectures: []
review: draft
---

Let a group $G$ act on the states and on the actions of a Markov decision process whose reward moves by at most $\varepsilon_{\mathrm{R}}$ and whose transition kernel moves by at most $\varepsilon_{\mathrm{P}}$ under every transformation of the group, the two measured in the integral probability metric of the class $\mathscr{F}$. If the reward is bounded and the discount factor $\gamma$ is below one, then for every transformation of the group that acts as an onto mapping of the states and of the actions, and every state and action,

$$|V^\star(s) - V^\star(\tau \cdot s)| \le \alpha \qquad\text{and}\qquad |Q^\star(s, a) - Q^\star(\tau \cdot s, \tau \cdot a)| \le \alpha,$$

with

$$\alpha = \frac{\varepsilon_{\mathrm{R}} + \gamma\, \rho_{\mathscr{F}}(V^\star)\, \varepsilon_{\mathrm{P}}}{1 - \gamma},$$

where $\rho_{\mathscr{F}}(V^\star)$ is the Minkowski functional of the class $\mathscr{F}$ at the optimal value function: the Lipschitz norm of $V^\star$ for the Kantorovich metric, and for total variation the source gives two different expressions — half the range of the function in its Definition 4, and the absolute difference of the reward bounds $|R_{\max} - R_{\min}|$ in the remark after Theorem 1 — which disagree by a factor of two and by what they measure.

```quote
Let $G$ be a group acting on $\mathcal{S}$ and $\mathcal{A}$. [...] An MDP is $(G,\epsilon_{R},\epsilon_{P})$-invariant if [...] $|R(gs,ga)-R(s,a)|\leq\epsilon_{R},\forall g\in G$ [...] $d_{\mathscr{F}}\Big(P(gs^{\prime}\mid gs,ga),P(s^{\prime}\mid s,a)\Big)\leq\epsilon_{P},\forall g\in G,$ where $d_{\mathscr{F}}(\mu,\nu):=\sup_{f\in\mathscr{F}}\Big|\int_{\mathcal{S}}fd\mu-\int_{\mathcal{S}}fd\nu\Big|$ is an integral probability metric (IPM) between two distributions $\mu,\nu\in\Delta(\mathcal{X})$. [...] The following theorem provides a characterization of the gap between the value functions in the original and symmetry transformed domain, for the $(G,\epsilon_{R},\epsilon_{P})-$invariant MDP described in Definition 4. [...] Let the rewards $R$ be bounded $R_{\min}\leq R\leq R_{\max}$, $0\leq\gamma<1$ and let $g\in G$ be an onto mapping. For any state $s$ and action $a$, we have $|Q^{*}(s,a)-Q^{*}(gs,ga)|\leq\alpha,\qquad |V^{*}(s)-V^{*}(gs)|\leq\alpha,$ where $\alpha=\frac{\epsilon_{R}+\gamma\rho_{\mathscr{F}}(V^{*})\epsilon_{P}}{1-\gamma}$.
```

> [!notation]
> - $G$ — the group of transformations of the states and of the actions of the MDP.
> - $s$ — a state of the MDP: a point of the space the environment is in, and $\tau \cdot s$ its image under a transformation.
> - $a$ — an action of the MDP: one of the choices the agent makes in a state, and $\tau \cdot a$ its image under a transformation.
> - $\tau$ — one element of the group: a transformation of a state and of an action; the theorem's bound holds for those that act as an onto mapping.
> - $\varepsilon_{\mathrm{R}}$ — the defect of the reward: the largest change of the reward that a transformation of the group produces.
> - $\varepsilon_{\mathrm{P}}$ — the defect of the transitions: the largest change of the transition kernel that a transformation of the group produces, in the integral probability metric of the class $\mathscr{F}$.
> - $\mathscr{F}$ — the class of test functions of that metric: functions bounded by one for total variation, functions Lipschitz by one for the Kantorovich metric.
> - $\rho_{\mathscr{F}}$ — the Minkowski functional of the class: the smallest factor by which a function must be scaled to lie in the class.
> - $V^\star$ — the optimal value function: the largest expected discounted return from a state.
> - $Q^\star$ — the optimal action–value function: the same from a state and an action.
> - $\gamma$ — the discount factor of the infinite-horizon return, below one.
> - $\alpha$ — the invariance defect of the optimal value function: the bound the theorem gives on the difference of $V^\star$ at a state and at its image under an element of the group.

## Proof

[[park2025approximately]], Theorem 1, proved in Appendix A of the paper. The proof first bounds the defect at a finite horizon: each step of the Bellman recursion adds the reward defect and the discount times the transition defect times the Minkowski functional of the value function reached at that step. Iterating the Bellman operator from the zero function on the transformed states converges to the optimal value function, and the Minkowski functional is continuous, so the accumulated defect tends to $\alpha$; the case of the action–value function follows by the same argument, the transformation being onto.

## Remarks

- The bound is on the optimal value function of the MDP and not on what a learner estimates from a finite number of episodes: the source states no sample-complexity or generalization bound, and its experiments compare trained agents at a fixed number of environment steps.
- The defect grows like $(1 - \gamma)^{-1}$, so the statement is vacuous in the undiscounted limit; the source says so and treats the finite-horizon case in its Appendix B, where the same kind of bound holds for the time-dependent value function.
- The bound says nothing about how much data an approximate symmetry saves. It propagates a defect of the symmetry into a defect of the object one cares about, with a factor that is the discount and not the sample size, which is why [[Approximate equivariance and sample size]] reads it as an analogy and not as a partial answer.
- The Minkowski functional is what makes the bound concrete: the transition defect enters weighted by how much the value function varies, the Kantorovich norm for the Kantorovich metric. For total variation the source gives two different expressions for it — half the range of the function in its Definition 4 and the absolute difference of the reward bounds in the remark after Theorem 1 — and the note reports both rather than choosing.
- The hypothesis that each transformation acts as an onto mapping is used in the proof of the action–value bound, where the transformed states must cover the states the original argument ranges over; the source states it as part of Theorem 1 and the note keeps it.
- The two defects are properties of the environment and not of a model: an agent may enforce any symmetry it likes, and nothing in the statement compares two agents. The comparison of an approximately equivariant architecture with an exactly equivariant one is an experiment of the source, not a theorem.