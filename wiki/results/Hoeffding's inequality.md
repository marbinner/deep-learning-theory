---
type: result
summary: The sum of independent random variables, each confined to an interval, deviates from its mean by more than a threshold with probability at most twice a Gaussian factor in the sum of the squared interval lengths.
rigor: proved
kind: corollary
provenance: published
source: "[[zhang2021concentration]]"
locator: "Corollary 2.7(b)"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Concentration inequalities]]"]
review: draft
---

Let $Z_1, \dots, Z_n$ be independent real-valued random variables with $\alpha_i \le Z_i \le \beta_i$ for each $i$. Then for every $\varepsilon > 0$,

$$\mathbb{P}\left( \left| \sum_{i=1}^{n} \left( Z_i - \mathbb{E}Z_i \right) \right| \ge \varepsilon \right) \le 2 \exp\left( -\frac{2\varepsilon^2}{\sum_{i=1}^{n} (\beta_i-\alpha_i)^2} \right).$$

```quote
#### Corollary 2.7 (Hoeffding’s inequality) .

Let ${X_{1}},\cdots,{X_{n}}$ be independent r.vs on $\mathbb{R}$ satisfying bound condition
${a_{i}}\leq{{X_{i}}}\leq{b_{i}}~\text{for}~i=1,2,\cdots,n.$
Then for $t,u>0$

- (a)

Hoeffding’s lemma: ${\rm{E}}e^{u\sum\limits_{i=1}^{n}({{X_{i}}}-{\rm{E}}{X_{i}})}\leq e^{\frac{u^{2}}{8}\sum\limits_{i=1}^{n}{(b_{i}-a_{i})^{2}}}~\text{and}~{\rm{E}}e^{u|\sum\limits_{i=1}^{n}({{X_{i}}}-{\rm{E}}{X_{i}})|}\leq 2e^{\frac{u^{2}}{8}\sum\limits_{i=1}^{n}(b_{i}-a_{i})^{2}}$;

- (b)

Hoeffding’s inequality: $P(|\sum_{i=1}^{n}({{X_{i}}}-{\rm{E}}{X_{i}})|\geq t)\leq 2e^{-{2t^{2}}/{\sum_{i=1}^{n}\left(b_{i}-a_{i}\right)^{2}}}$.
```

> [!notation]
> - $Z$ — a real-valued random variable.
> - $\alpha_i$, $\beta_i$ — the endpoints of the interval that contains the $i$-th variable: $\alpha_i \le Z_i \le \beta_i$.
> - $\varepsilon$ — the deviation threshold: the value whose exceedance is bounded.

## Proof

The source proves part (a), Hoeffding's lemma, by the convexity of the exponential: on the interval $[\alpha_i, \beta_i]$ the function $\mathrm{e}^{s x}$ lies below the chord, and taking the expectation with $\mathbb{E}Z_i$ inside the interval gives $\mathbb{E}[\mathrm{e}^{s(Z_i-\mathbb{E}Z_i)}] \le \exp(s^2(\beta_i-\alpha_i)^2/8)$. Part (b) then applies [[Chernoff's inequality]] to the sum: independence makes the moment generating function of the sum the product of the moment generating functions of the terms, and the infimum over $s>0$ of $\exp(-s\varepsilon + s^2\sum_i(\beta_i-\alpha_i)^2/8)$ is attained at $s = 4\varepsilon/\sum_i(\beta_i-\alpha_i)^2$. The source gives both steps after the corollary.

## Remarks

- The source writes the variables `X_i`, the endpoints `a_i` and `b_i`, the threshold `t` and the tilt `u`; here the variables are $Z_i$, the endpoints $\alpha_i$ and $\beta_i$ because $b$ is a bias vector, the threshold is $\varepsilon$ and the tilt is $s$.
- The bound is distribution-free: only the endpoints enter, and the variances of the variables do not. A bound that uses the variance as well as the endpoints is sharper for a variable with a small variance inside a wide interval.
- The bound holds for independent variables that are not identically distributed, and the intervals may differ from one variable to another. For a sum of $n$ variables in $[0,1]$ it reads $\mathbb{P}(|\sum_i(Z_i-\mathbb{E}Z_i)| \ge \varepsilon) \le 2\mathrm{e}^{-2\varepsilon^2/n}$.
