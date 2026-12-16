---
type: definition
kind: quantity
summary: The worst-case number of queries to a function or gradient oracle that an algorithm class needs to reach a point with gradient norm at most epsilon.
source: "[[carmon2020lower]]"
locator: "Section 2.3, Eqs. (6)-(7)"
review: draft
---

For an algorithm class and a class of smooth objectives, the **oracle query complexity** is the least number of oracle queries that an algorithm from the class needs, in the worst case over objectives, to produce an [[Epsilon-stationary point|$\varepsilon$-stationary point]]. Equivalently, it is the first query index at which the gradient norm is at most $\varepsilon$; for a randomized algorithm the source defines it as the index by which the probability that every iterate so far has gradient larger than $\varepsilon$ is at most one half, and then takes the worst case over the class of objectives.

```quote
As we consider finding stationary points of $f$, the
natural performance measure is the number of iterations (oracle queries)
required to find
a point $x$ such that $\left\|{\nabla f(x)}\right\|\leq\epsilon$. Thus for a
deterministic sequence $\{x^{(t)}\}_{t\in\mathbb{N}}$ we define

$$\mathsf{T}_{\epsilon}\big(\{x^{(t)}\}_{t\in\mathbb{N}},f\big):=\inf\left\{t\in\mathbb{N}\mid\big\|{\nabla f(x^{(t)})}\big\|\leq\epsilon\right\},$$

and refer to it as the complexity of $\{x^{(t)}\}_{t\in\mathbb{N}}$ on $f$. [...] The complexity $\mathsf{T}_{\epsilon}\big(P,f\big)$ is also the median of the random variable
$\mathsf{T}_{\epsilon}\big(\{x^{(t)}\}_{t\in\mathbb{N}},f\big)$ for $\{x^{(t)}\}_{t\in\mathbb{N}}\sim P$. [...] With this setup, we define the complexity of algorithm class $\mathcal{A}$ on function class $\mathcal{F}$ as

$$\mathcal{T}_{\epsilon}\big(\mathcal{A},\mathcal{F}\big):=\inf_{\mathsf{A}\in\mathcal{A}}\sup_{f\in\mathcal{F}}\mathsf{T}_{\epsilon}\big(\mathsf{A},f\big).$$
```

> [!notation]
> - $\mathcal{A}$ — the class of algorithms whose worst-case complexity is being measured.
> - $\mathcal{G}$ — the class of objectives over which the worst case is taken (the source writes `\mathcal{F}`; the wiki reserves $\mathcal{F}$ for the function class that a model computes).
> - $\mathcal{T}_{\varepsilon}(\mathcal{A}, \mathcal{G})$ — the worst-case query complexity of algorithm class $\mathcal{A}$ on the objective class $\mathcal{G}$.

## Remarks

- The source counts a query as one access to the oracle at a point; when the oracle returns the function value and several derivatives at that point, one access is one query. In the stochastic oracle with $K$ simultaneous batch queries, the bounds count oracle queries as the paper states them and hold for every $K$.
- This is a worst-case quantity over the chosen function class and algorithm class. A lower bound on it says that no algorithm in the class can do better on every function in the class; it does not say that a particular algorithm is slow on a particular function.
