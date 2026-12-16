---
type: assumption
summary: The estimation errors of the action values of one state are independent and uniform on the interval from minus one to one.
axis: target
source: "[[vanhasselt2016deep]]"
locator: "Theorem 2, in the appendix"
review: draft
---

The estimation errors of the action values of a single state, $Q_t(s,a) - Q^\star(s,a)$ over the actions $a$ of the state, are independent of one another and each uniform on $[-1, 1]$. This is the condition under which [[vanhasselt2016deep]] computes the expected overestimation of the maximum of the estimates exactly, in its Theorem 2.

```quote
Suppose that the estimation errors $Q_{t}(s,a)-Q_{*}(s,a)$ are independently distributed uniformly randomly in $[-1,1]$.
```

## Remarks

- The condition fixes the scale of the errors at $1$: the overestimation the theorem computes does not shrink with the errors. The source states, in its body, that with errors uniform in an interval of half-width $\varepsilon$ each target is overestimated by at most $\gamma\varepsilon\frac{M-1}{M+1}$ — the discount factor of the return, as [[Q-learning]] declares it — a bound it attributes to Thrun and Schwartz (1993) and into which it writes the factor $\gamma$ without saying where it enters from; the source gives the $[-1,1]$ case as an example without the factor $\gamma$.
- The condition restricts how the errors of the actions arise; it says nothing about the errors' having a source of their own, which is what [[Maximum of on-average-correct action-value estimates overestimated by at least root mean squared error over square root of action count minus one]] asks instead: that note's theorem holds for estimates of any source, with no independence.
- The axis is `target` because the condition fixes how the labels the estimates are trained toward arise — their distribution — which is what the wiki's `target` axis covers ("how the labels arise: the target function, the noise, the task"); the source itself places the condition on the estimation errors of one state and does not name a part of the setup.

> [!notation]
> - $s$ — a state of the environment, as [[Q-learning]] declares it.
> - $a$ — an action, as [[Q-learning]] declares it.
> - $Q_t$ — the action-value estimates at time $t$, of the state the errors are about.
> - $Q^\star$ — the true optimal action-value function.
> - $\varepsilon$ — the half-width of the interval in which the errors are uniform, as [[vanhasselt2016deep]] writes it in its summary of Thrun and Schwartz (1993).
> - $\gamma$ — the discount factor of the return, as [[Q-learning]] declares it; the source writes this factor into the bound of Thrun and Schwartz (1993) without saying where it enters from.
> - $M$ — the number of actions of the state; the source writes it `m`, which the wiki reserves for a width, so this note writes it $M$.