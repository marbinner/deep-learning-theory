---
type: result
summary: "Processing a random variable cannot increase the information it carries about another: if one variable is a function of another, the mutual information with a third can only fall."
rigor: proved
kind: theorem
provenance: published
source: "[[chodrow2017divergence]]"
locator: "Theorem 8"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Mutual information]]"]
uses: ["[[Mutual information]]", "[[Chain rule for mutual information]]", "[[Gibbs' inequality]]"]
about: ["[[Information theory basics]]"]
review: draft
---

Let $U$, $V$ and $T$ be random variables with values in finite sets, and suppose that $T = g(V)$ for a function $g$. Then

$$\mathrm{I}(U;T) \le \mathrm{I}(U;V) .$$

```quote
#### Theorem 8 (Data Processing Inequality) . Let $X$ and $Y$ be random variables, and let $Z=g(Y)$, where $g$ is any function $g:\mathcal{Y}\rightarrow\mathcal{Z}$. Then, $$I(X,Z)\leq I(X,Y).$$
```

> [!notation]
> - $g$ — a function from the values of $V$ to the values of $T$.

## Proof

In the source, from the [[chain rule for mutual information]] applied in two ways. Since $T$ is a function of $V$, the variables $U$ and $T$ are independent given $V$, so $\mathrm{I}(U;T \mid V) = 0$. The chain rule gives

$$\mathrm{I}(U;(V,T)) = \mathrm{I}(U;T) + \mathrm{I}(U;V \mid T) = \mathrm{I}(U;V) + \mathrm{I}(U;T \mid V) ,$$

and $\mathrm{I}(U;V \mid T) \ge 0$ by [[Gibbs' inequality]], so $\mathrm{I}(U;T) \le \mathrm{I}(U;V)$.

## Remarks

- The source calls this a special case of the data processing inequality and notes that the hypothesis $T = g(V)$ can be weakened to $U$ and $T$ being independent given $V$.
- The result is used in [[Information-theoretic generalization bounds]] to say that pre-processing the sample or post-processing the hypothesis cannot increase its [[input-output mutual information]].
- It is stated for discrete variables; the source does not treat general random variables in these notes.
