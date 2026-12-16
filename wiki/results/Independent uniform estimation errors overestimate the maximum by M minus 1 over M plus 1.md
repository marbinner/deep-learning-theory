---
type: result
summary: At a state whose true optimal action values are all equal, independent estimation errors uniform on minus one to one make the expected overestimation of the maximum of the estimates equal to M minus 1 over M plus 1.
rigor: proved
kind: theorem
provenance: published
source: "[[vanhasselt2016deep]]"
locator: "Theorem 2, in the appendix"
assumes: ["[[Q-learning]]", "[[Action-value estimation errors independent and uniform]]"]
independent-of: [data, architecture, initialization, objective, regime]
shows: ["[[Overestimation bias in Q-learning]]"]
about: ["[[Overestimation bias in Q-learning]]"]
review: draft
---

Consider a state $s$ in which all the true optimal action values are equal, $Q^\star(s,a) = V^\star(s)$, and let the estimation errors $Q_t(s,a) - Q^\star(s,a)$ be independent and uniform on $[-1, 1]$, over the $M$ actions of $s$. Then the expected overestimation of the maximum is

$$\mathbb{E}\left[\max_a Q_t(s,a) - V^\star(s)\right] = \frac{M-1}{M+1},$$

which grows with the number of actions towards $1$: for two actions the expected overestimation is one third, for ten it is nine elevenths. The bound of [[Maximum of on-average-correct action-value estimates overestimated by at least root mean squared error over square root of action count minus one]] holds for errors of any source; this theorem computes the overestimation exactly for one source, independent uniform errors, whose scale is fixed at $1$, so the result says nothing about smaller errors.

> [!notation]
> - $s$ — a state of the environment, as [[Q-learning]] declares it; this note means the state whose action values the errors are about.
> - $a$ — an action, as [[Q-learning]] declares it; this note means an action of the state $s$.
> - $Q^\star$ — the true optimal action-value function.
> - $Q_t$ — the action-value estimates at time $t$, with independent uniform errors.
> - $M$ — the number of actions of the state; the source writes it `m`, which the wiki reserves for a width, so this note writes it $M$.
> - $\varepsilon$ — the half-width of the interval in which the errors are uniform, in the source's summary of Thrun and Schwartz (1993); this note's errors are uniform on $[-1, 1]$, so its half-width is $1$.
> - $\gamma$ — the discount factor of the return, as [[Q-learning]] declares it; this note's theorem has no $\gamma$, and the symbol appears only in the Remarks, where the source's summary of Thrun and Schwartz (1993) writes the factor $\gamma$ into its bound.

```quote
Consider a state $s$ in which all the true optimal action values are equal at $Q_{*}(s,a)=V_{*}(s)$. Suppose that the estimation errors $Q_{t}(s,a)-Q_{*}(s,a)$ are independently distributed uniformly randomly in $[-1,1]$. Then, $\mathbb{E}\left[\max_{a}Q_{t}(s,a)-V_{*}(s)\right]=\frac{m-1}{m+1}$
```

## Proof

The source proves it in its appendix. The errors are independent, so the cumulative distribution function of the maximum is the product of the cumulative distribution functions of the errors, $\left(\frac{1+x}{2}\right)^M$ on $(-1,1)$; differentiating gives the density $f_{\max}(x) = \frac{M}{2}\left(\frac{1+x}{2}\right)^{M-1}$, and integrating $x f_{\max}(x)$ from $-1$ to $1$ yields $\frac{M-1}{M+1}$.

## Remarks

- The source states the same quantity in its body as an example of Theorem 1's bound, and attributes the general result to Thrun and Schwartz (1993), who showed that with errors uniform in an interval of half-width $\varepsilon$ each target is overestimated by at most $\gamma\varepsilon\frac{M-1}{M+1}$. The wiki has no note of that paper, so this note states only what [[vanhasselt2016deep]] proves.
- The errors here are independent by assumption; Theorem 1's bound does not need independence. The two theorems answer different questions: one a bound for errors of any source, the other an exact expectation for one distribution of errors.
- As in Theorem 1, the statement is about one state and one round of estimates; it does not describe what bootstrapping does to the bias over learning.