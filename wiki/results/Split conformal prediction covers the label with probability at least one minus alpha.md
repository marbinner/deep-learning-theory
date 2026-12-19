---
type: result
summary: "Split conformal prediction sets contain the true label with probability at least one minus alpha, for any score function and any distribution of i.i.d. data."
rigor: proved
kind: theorem
provenance: published
source: "[[angelopoulos2023gentle]]"
locator: "Theorem 1; the statement with the upper bound is Theorem D.1 and Theorem D.2 of Appendix D"
assumes: ["[[Independent training examples]]", "[[Split conformal prediction]]"]
independent-of: [target, architecture, initialization, objective, regime]
uses: ["[[Nonconformity score]]", "[[Marginal coverage]]"]
review: draft
---

Let $(x_i, y_i)$, $i = 1, \dots, n$, be [[Independent training examples|i.i.d.]] calibration examples and $(X_{\mathrm{test}}, Y_{\mathrm{test}})$ a fresh test example from the same distribution. Let $\hat q$ be the $\frac{\lceil (n+1)(1-\alpha) \rceil}{n}$ empirical quantile of the calibration scores $s_1, \dots, s_n$ of a [[Nonconformity score|score function]] $s$, and let $\mathcal{C}(X_{\mathrm{test}}) = \{ y : s(X_{\mathrm{test}}, y) \leq \hat q \}$ be the [[Split conformal prediction|split conformal prediction set]] at error rate $\alpha$. Then

$$\mathbb{P}\big( Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}}) \big) \geq 1-\alpha,$$

whatever the score function and whatever the distribution of the data. When the scores have a continuous joint distribution, the coverage is also at most $1-\alpha + \frac{1}{n+1}$, so the [[Marginal coverage|marginal coverage]] is almost exactly $1-\alpha$.

```quote
Suppose $(X_{i},Y_{i})_{i=1,\dots,n}$ and $(X_{\rm test},Y_{\rm test})$ are i.i.d. and define $\hat{q}$ as in step 3 above and $\mathcal{C}(X_{\rm test})$ as in step 4 above. Then the following holds: $P\Big(Y_{\rm test}\in\mathcal{C}(X_{\rm test})\Big)\geq 1-\alpha.$ [...] This is the same coverage property as (1) in the introduction, but written more formally. As a technical remark, the theorem also holds if the observations to satisfy the weaker condition of exchangeability; see [1]. [...] Additionally, if the scores $s_{1},...,s_{n}$ have a continuous joint distribution, then $P\Big(Y_{\rm test}\in\mathcal{C}(X_{\rm test},U_{\rm test},\hat{q})\Big)\leq 1-\alpha+\frac{1}{n+1}.$$
```

## Proof

In the source, Appendix D: the event that the test example is covered is the event that its score does not exceed $\hat q$, and by exchangeability of the calibration scores and the test score, the rank of the test score among the $n+1$ scores is uniform, so this event has probability $\frac{\lceil (n+1)(1-\alpha) \rceil}{n+1} \geq 1-\alpha$. The upper bound $\leq 1-\alpha + \frac{1}{n+1}$ is Theorem D.2 of the source, whose proof refers to Theorem 2.2 of [[lei2018distribution]], which states the corresponding bound $1-\alpha + \frac{2}{n+2}$ for the split band of its Algorithm 2, on $n/2$ calibration points.

## Remarks

- The source attributes the guarantee to Vovk, Gammerman and Saunders (1999), and notes that it holds under the weaker condition of [[Exchangeable examples|exchangeability]] rather than i.i.d. data; the statement here names the i.i.d. condition the source states in Theorem 1.
- The guarantee holds for any score function, including an uninformative one: a random score gives a prediction set that is a random sample of the label space, large enough to cover but useless (Section 1.1 of [[angelopoulos2023gentle]]). The score function decides the size of the set, not its coverage.
- The correction in the quantile level, $\frac{\lceil (n+1)(1-\alpha) \rceil}{n}$ instead of $1-\alpha$, is what makes the bound finite-sample; the coverage of the set is then exactly $1-\alpha$ on average over the draw of the calibration set, and the upper bound $1-\alpha + \frac{1}{n+1}$ holds when the scores are continuous.
- The result says nothing about conditional coverage, $\mathbb{P}( Y_{\mathrm{test}} \in \mathcal{C}(X_{\mathrm{test}}) \mid X_{\mathrm{test}} ) \geq 1-\alpha$, which conformal prediction does not guarantee (Section 3.1 of [[angelopoulos2023gentle]]).