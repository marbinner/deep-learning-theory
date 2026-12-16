---
type: result
summary: No estimator of a compositional target achieves a worst-case prediction error better than the compositional rate, when the input design has a bounded density and the composition adds no dimensions at deeper layers.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2020nonparametric]]"
locator: "Theorem 3"
assumes: ["[[Target in a Holder ball of a composition class]]", "[[Inputs with a density bounded above and below on the cube]]", "[[Nesting condition on the active-variable counts]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Nonparametric regression with deep networks]]"]
review: draft
---

Let the target $f^\star$ lie in the class $\mathcal{G}$ of [[Target in a Holder ball of a composition class|the composition class]]. For any non-negative integer $Q$, any dimensions $d_i$, any active-variable counts $u_i$ satisfying $u_i \le \min(d_0, \ldots, d_{i-1})$ for every layer $i$ — no deeper layer adds dimensions — any smoothness indices $\beta_i$, and every Hölder radius $\rho$ sufficiently large, let the inputs be drawn from a distribution on the cube $[0,1]^d$ whose Lebesgue density is bounded below and above by positive constants. Then there is a positive constant $c$, depending on the separation of the constructed family and on the bounds of the design density — the source writes it `c=c(\kappa,\gamma)`, with `$\kappa$` the separation constant of the family and `$\gamma$` the lower bound of the density — such that for every estimator $\hat f_n$

$$\inf_{\hat f_n} \sup_{f^\star \in \mathcal{G}} R(\hat f_n, f^\star) \ge c\, r_n ,$$

where $r_n$ is the compositional rate of [[A near-empirical-risk-minimum deep ReLU estimator attains the compositional rate|the upper-bound result]]. The bound is over the whole class, so it holds for every estimator, deep networks included.

```quote
#### Theorem 3 . Consider the nonparametric regression model (1) with $\mathbf{X}_{i}$ drawn from a distribution with Lebesgue density on $[0,1]^{d}$ which is lower and upper bounded by positive constants. For any non-negative integer $q,$ any dimension vectors $\mathbf{d}$ and $\mathbf{t}$ satisfying $t_{i}\leq\min(d_{0},\ldots,d_{i-1})$ for all $i,$ any smoothness vector $\bm{\beta}$ and all sufficiently large constants $K>0,$ there exists a positive constant $c,$ such that [...] where the $\inf$ is taken over all estimators $\widehat{f}_{n}.$
```

> [!notation]
> - $c$ — the constant of the lower bound: a positive constant, depending on the separation of the constructed family and on the bounds of the design density (the source writes it `c=c(\kappa,\gamma)`).

## Proof

The source's Section 7.3. The design density is bounded below and above, so the prediction error is at least a constant times the squared $L^2$ distance, and the Kullback–Leibler divergence between the laws of two targets is at most a constant times the sample size times their squared $L^2$ distance. The source then builds, through Theorem 2.7 of its reference [73], a family of targets of the class indexed by binary vectors, each built from bumps of Hölder smoothness with pairwise disjoint supports at a scale that tends to zero with the sample size, so that any two members of a large separated subfamily differ by at least a constant times the square root of the rate. A Varshamov–Gilbert bound gives such a subfamily, and the two conditions of the theorem of [73] hold, which gives the lower bound. The two-point computation of the source's Section 3 is a sketch for the special case in which every map of the composition is univariate: it replaces one bump for two hypotheses, and obtains the one-dimensional rate of the effective smoothness through Theorem 2.2 (iii) of the same reference.

The construction is a multiple-testing lower bound: separated hypotheses in the target class must be hard to distinguish from their data laws, and an estimator that beat the claimed rate would distinguish them.

## Remarks

- The nesting condition $u_i \le \min(d_0, \ldots, d_{i-1})$ marks the regime in which the source states the lower bound: outside it the source says the minimax rate is hard to determine and another composition of the same function can give a faster rate (Section 3).
- The condition on the design is a density bounded above and below on the cube; the source's upper bound does not need it, but this lower bound does.
- The source writes the target with a subscript zero and the rate with the Greek letter phi; this note writes $f^\star$ and $r_n$, and the active-variable count `t_i` as $u_i$, following [[Target in a Holder ball of a composition class]].
- The bound says nothing about which estimator attains it; the upper-bound result shows that a near-empirical-risk-minimum deep network attains it up to the factors $L \log^2 n$.