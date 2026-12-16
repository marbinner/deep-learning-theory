---
type: result
summary: At a state with all true optimal action values equal, on-average-unbiased estimates that are not all correct have a maximum above the true value by at least the square root of the mean squared error over one less than the number of actions.
rigor: proved
kind: theorem
provenance: published
source: "[[vanhasselt2016deep]]"
locator: "Theorem 1, section 'Overoptimism due to estimation errors' and the appendix"
assumes: ["[[Q-learning]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
shows: ["[[Overestimation bias in Q-learning]]"]
about: ["[[Overestimation bias in Q-learning]]"]
review: draft
---

Consider a state $s$ of a Markov decision process in which all the true optimal action values are equal, $Q^\star(s,a) = V^\star(s)$ for every action $a$, and let $Q_t(s,a)$ be any estimates of them in a [[Q-learning]] update: on the whole unbiased, $\sum_a (Q_t(s,a) - V^\star(s)) = 0$, but not all correct, with mean squared error $\frac{1}{m}\sum_a (Q_t(s,a) - V^\star(s))^2 = C > 0$ over the $m \ge 2$ actions of $s$. Then the estimate that the update maximizes over is overestimated by at least

$$\max_a Q_t(s,a) \ge V^\star(s) + \sqrt{\frac{C}{m-1}},$$

and this lower bound is tight: it is attained when $m-1$ estimates exceed the true value by $\sqrt{C/(m-1)}$ and one falls short by $\sqrt{(m-1)C}$. The errors of the different actions need not be independent. Under the same conditions the lower bound on the absolute error of the Double Q-learning estimate is zero. The errors here are of any source — environmental noise, function approximation, non-stationarity — and the statement says nothing about how they arrive at the estimates.

> [!notation]
> - $Q^\star$, $V^\star$ — the true optimal action-value and state-value functions.
> - $Q_t$ — the action-value estimates at time $t$, of any source of error.
> - $C$ — the mean squared error of the estimates over the actions of the state.
> - $\varepsilon_a$ — the error $\varepsilon_a = Q_t(s,a) - V^\star(s)$ of action $a$, as the source's proof writes it.

```quote
Consider a state $s$ in which all the true optimal action values are equal at $Q_{*}(s,a)=V_{*}(s)$ for some $V_{*}(s)$. Let $Q_{t}$ be arbitrary value estimates that are on the whole unbiased in the sense that $\sum_{a}(Q_{t}(s,a)-V_{*}(s))=0$, but that are not all correct, such that $\frac{1}{m}\sum_{a}(Q_{t}(s,a)-V_{*}(s))^{2}=C$ for some $C>0$, where $m\geq 2$ is the number of actions in $s$. Under these conditions, $\max_{a}Q_{t}(s,a)\geq V_{*}(s)+\sqrt{\frac{C}{m-1}}$. This lower bound is tight. Under the same conditions, the lower bound on the absolute error of the Double Q-learning estimate is zero.
```

## Proof

The source proves it in its appendix. Writing $\varepsilon_a$ for the error of each action, it supposes that every $\varepsilon_a$ is below $\sqrt{C/(m-1)}$. Since the errors sum to zero and are not all zero, at least one is negative; the positive errors then sum to less than $n\sqrt{C/(m-1)}$, where $n$ is their number, so the negative ones do too, and Hölder's inequality bounds their sum of squares by $n^2 C/(m-1)$. The total sum of squares is then at most $C\,n(n+1)/(m-1) \le mC$, with equality only at the bound, which contradicts $\sum_a \varepsilon_a^2 = mC$ unless every estimate equals the bound. The tightness example sets $\varepsilon_a = \sqrt{C/(m-1)}$ for $m-1$ actions and $\varepsilon_m = -\sqrt{(m-1)C}$ for the last. For Double Q-learning the source exhibits, under the same conditions, estimates whose selected action has zero absolute error.

## Remarks

- The source states the theorem twice, in the body and in the appendix, with one word differing: the body says the estimates are "not all correct", the appendix "not all zero". This note quotes the body.
- The lower bound decreases with the number of actions, which the source calls an artifact of asking for a lower bound: a bound that very specific values have to attain. More typically, the source's Figure 1 shows the overoptimism of a single Q-learning update increasing with the number of actions when the errors are independent standard normals, while Double Q-learning is unbiased.
- The statement is about one state and one update. It says nothing about how the bias then propagates through bootstrapping, which the source discusses in the text around the theorem but does not prove.