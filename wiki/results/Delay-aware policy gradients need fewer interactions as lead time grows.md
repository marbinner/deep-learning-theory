---
type: result
summary: On 16 lost-sales inventory instances, delay-aware policy gradients reach the final cost of REINFORCE with 2.83 times fewer interactions, and the improvement and gradient-variance reduction grow with lead time.
rigor: empirical
provenance: published
source: "[[amiri2026delay]]"
locator: "Section 1.1 and Section 5.4"
assumes: []
uses: ["[[Lead time makes intervening rewards conditionally independent of the order]]", "[[Shifting the return past the lead time reduces gradient variance quadratically in the effective delay]]"]
unreported: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Across 16 pooled lost-sales inventory instances, BEPG(0) with a state-dependent baseline is cheaper than REINFORCE with the analogous baseline on every instance and every criterion, and reaches the final cost of REINFORCE using 2.83 times fewer interactions. The area-under-the-learning-curve improvement grows with lead time from 1.9% at $L_{\mathrm{lead}}=1$ to 13.8% at $L_{\mathrm{lead}}=25$, with the speedup rising from 1.79 to 4.86, and the gradient variance falls by a factor of 56 at $L_{\mathrm{lead}}=5$ and by more than three orders of magnitude for $L_{\mathrm{lead}}\ge10$.

```quote
$\mathrm{BEPG}\mathopen{}\mathclose{{\left(0}}\right)$ with a state-dependent baseline is cheaper than REINFORCE with the analogous baseline on every instance and reaches its final cost with 2.83 times fewer interactions. The improvement grows with the lead time, from 1.9% at $L=1$ to 13.8% at $L=25$ in the area under the learning curve. The gradient variance falls by a factor of 56 at $L=5$ and by more than three orders of magnitude for $L\geq 10$.
```

> [!notation]
> - $L_{\mathrm{lead}}$ — the deterministic lead time; the source writes `L`.
> - $u$ — a review period; the source writes `t`.
> - $U$ — the capacity on the inventory position; the source writes `U`.
> - $P_u$ — the inventory position at period $u$, the on-hand inventory plus outstanding orders.

## Method

The source compares policy-gradient estimators on single-item periodic-review lost-sales instances with holding cost fixed at one, lead times $L_{\mathrm{lead}}\in\{1,2,5,10,25\}$, lost-sales penalties in $\{1,4,9,19\}$ and four demand families with mean 25: truncated normal, uniform, Gamma and exponential. It runs 17 instances in three one-parameter sweeps through a base instance with $L_{\mathrm{lead}}=5$, penalty 9 and truncated-normal demand of coefficient of variation $0.40$; the instance $L_{\mathrm{lead}}=5$, penalty 1 is excluded from the pooled cost comparison, leaving 16. Every configuration shares the policy class: a feed-forward network with one hidden layer of 20 ReLU units (64 at $L_{\mathrm{lead}}=25$) feeding a squashed Gaussian policy on the interval $(0,U-P_u)$ between zero and capacity $U$ minus the inventory position $P_u$ (on-hand inventory plus outstanding orders), trained with Adam for 5,000 updates. Hidden-layer weights use Xavier uniform initialization, and all configurations on an instance share the demand stream, the action-noise stream and the network initialization; the initial state is the zero vector and the initial mean order quantity is mean demand. Cost is evaluated every 100 updates over 30 demand paths of length $10^4$. The paper reports paired cost reduction, area under the learning curve, interactions needed to reach the reference final cost, and empirical gradient variance measured at six checkpoints per instance with a fixed discount factor $0.95$ ([[amiri2026delay]], Sections 5.1 to 5.3).

## Remarks

- The comparison is between policy-gradient estimators that share the environment and training procedure; it shows that exploiting the known lead-time structure improves sample efficiency in this family of inventory instances.
- The lead time changes both the number of pre-arrival periods and the dimension of the state, since the state includes the pipeline of outstanding orders; the experiment does not isolate the effect of the number of intervening decisions from these other changes ([[amiri2026delay]], Section 5.2 and Section 5.4).
- The source reports that BEPG(0) matches generalized advantage estimation with its best constant trace on these instances, while requiring no trace parameter to tune ([[amiri2026delay]], Section 5.4).
