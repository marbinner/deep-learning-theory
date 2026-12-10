---
type: result
summary: The sum of independent bounded random variables deviates from its mean by more than a threshold with probability at most twice an exponential factor in the threshold squared over the sum of the variances plus a term linear in the threshold.
rigor: proved
kind: corollary
provenance: published
source: "[[zhang2021concentration]]"
locator: "Corollary 5.1"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Concentration inequalities]]"]
review: draft
---

Let $Z_1, \dots, Z_n$ be independent random variables with $\mathbb{E}Z_i = 0$ and $|Z_i| \le M$ almost surely for every $i$. Let $U_n = \sum_{i=1}^{n} Z_i$. Then for every $\varepsilon > 0$,

$$\mathbb{P}\left( \left| U_n \right| \ge \varepsilon \right) \le 2 \exp\left( -\frac{\varepsilon^2/2}{\sum_{i=1}^{n} \operatorname{Var} Z_i + M\varepsilon/3} \right).$$

```quote
#### Corollary 5.1 (Bernstein’s inequality with the bounded condition) .

Let $X_{1},\ldots,X_{n}$ be centralized independent variables such that $|X_{i}|\leq M$ a.s. for all $i$. Then, $\forall~t>0$

${P}(|S_{n}|\geq t)\leq 2e^{-{\frac{t^{2}/2}{\sum_{i=1}^{n}\mathrm{Var}X_{i}+Mt/3}}},~P\{|S_{n}|\geq(2t\sum_{i=1}^{n}\mathrm{Var}X_{i})^{1/2}+\frac{{Mt}}{3}\}\leq 2e^{-t}.$
```

> [!notation]
> - $Z$ — a real-valued random variable.
> - $M$ — the almost-sure bound on each variable: $|Z_i| \le M$.
> - $U_n$ — the sum of the $n$ independent variables.
> - $s$ — the argument of the moment generating function.
> - $\varepsilon$ — the deviation threshold: the value whose exceedance is bounded.

## Proof

In the source, Section 5.1, after Example 5.3. Each bounded and centred variable has the moment generating function bound

$$\mathbb{E}\left[\mathrm{e}^{sZ_i}\right] \le \exp\left( \frac{s^2 \operatorname{Var} Z_i / 2}{1 - M|s|/3} \right),$$

which the source derives as equation (31) by a Taylor expansion and the inequality $k!/2 \ge 3^{k-2}$. This is the sub-Gamma condition with variance factor $\operatorname{Var} Z_i$ and scale $M/3$; Proposition 5.8 of the source, for a sum of independent sub-Gamma variables, then gives the tail bound.

## Remarks

- The source writes the variables `X_i`, the bound `M` and the threshold `t`; here the variables are $Z_i$ and the threshold is $\varepsilon$.
- The inequality is "Bernstein's inequality with the bounded condition": it uses the variances, unlike a bound that uses only the lengths of the intervals. For large $n$ it is the sharper of the two when the variances are much smaller than the squared bound $M^2$; for smaller $n$ the source's Example 5.2 gives the conditions under which Hoeffding's confidence interval is the more accurate.
- The source gives a second form of the same corollary, with the right-hand side $2\mathrm{e}^{-t}$ at the deviation $\sqrt{2t\sum_i \operatorname{Var} Z_i} + Mt/3$, which is the form in which the bound is often applied; the first form above is the one whose right-hand side is explicit in the deviation.
- The proof in the source finishes by treating each bounded variable as sub-Gamma with the variance factor $\operatorname{Var} Z_i$ and the scale $M/3$, which is what equation (31) and the definition of a sub-Gamma variable give together. The printed sentence names the variance factor `Var X_i/2`; the factor that reproduces Corollary 5.1 from the definition is $\operatorname{Var} Z_i$, and the note follows equation (31) and the definition.
