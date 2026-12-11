---
type: result
summary: A sub-Gaussian random variable exceeds a threshold in absolute value with probability at most twice a Gaussian factor in the squared threshold over twice its variance proxy.
rigor: proved
kind: proposition
provenance: published
source: "[[zhang2021concentration]]"
locator: "Proposition 3.11(a)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Concentration inequalities]]"]
review: draft
---

Let $Z$ be a real-valued random variable that is [[Sub-Gaussian random variable|sub-Gaussian]] with parameter $\kappa > 0$. Then for every $\varepsilon > 0$,

$$\mathbb{P}\left( \left| Z \right| > \varepsilon \right) \le 2 \exp\left( -\frac{\varepsilon^2}{2\kappa^2} \right).$$

```quote
#### Proposition 3.11 (Sub-Gaussian properties) .

Let $X\sim\operatorname{subG}(\sigma^{2})$, then for any $t>0,$

- (a)

the tail satisfies $P(|X|>t)\leq 2e^{-{t^{2}}/{2\sigma^{2}}}$;
```

> [!notation]
> - $Z$ — a real-valued random variable.
> - $\kappa$ — the sub-Gaussian parameter of $Z$: the square root of its variance proxy.
> - $\varepsilon$ — the deviation threshold: the value whose exceedance is bounded.

## Proof

By the definition of [[Sub-Gaussian random variable|sub-Gaussianity]], $\mathbb{E}[\mathrm{e}^{sZ}] \le \exp(\kappa^2 s^2/2)$ for every $s$. [[Chernoff's inequality]] then gives, for $s > 0$,

$$\mathbb{P}(Z \ge \varepsilon) \le \exp\left( -s\varepsilon + \frac{\kappa^2 s^2}{2} \right),$$

and the right-hand side is smallest at $s = \varepsilon/\kappa^2$, where it equals $\exp(-\varepsilon^2/(2\kappa^2))$. Applying the same argument to $-Z$, which is sub-Gaussian with the same parameter, bounds $\mathbb{P}(Z \le -\varepsilon)$ by the same quantity, and the union bound adds the two. The source derives the one-sided bound after Definition 3.2, and states the two-sided bound as Proposition 3.11(a), whose proof it attributes to Lemma 1.4 and 1.5 of Rigollet and Hütter (2023).

## Remarks

- The source writes the variable `X`, the variance proxy `\sigma^{2}` and the threshold `t`; here the variable is $Z$, the parameter is $\kappa$ and the threshold is $\varepsilon$.
- The constant $2$ in front is the union bound over the two tails. A one-sided statement, $\mathbb{P}(Z > \varepsilon) \le \exp(-\varepsilon^2/(2\kappa^2))$, follows from the same argument without it.
- The bound is the tail that the parameter $\kappa$ fixes; it is not a statement about a sum of sub-Gaussian variables, which needs their parameters to be combined. The source's Proposition 3.15 does that for a weighted sum of independent sub-Gaussian variables.
