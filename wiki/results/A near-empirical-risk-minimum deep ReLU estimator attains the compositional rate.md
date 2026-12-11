---
type: result
summary: An estimator in the sparse deep ReLU class whose empirical risk is close to the minimum over the class has prediction error at most the compositional rate times the depth times a squared logarithm of the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2020nonparametric]]"
locator: "Theorem 1, with Corollary 1"
assumes: ["[[Target in a Holder ball of a composition class]]", "[[Regression model with inputs in the unit cube and normal noise]]", "[[Estimator within the stated gap of the minimum empirical risk]]", "[[Empirical risk minimization]]"]
independent-of: [initialization, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Nonparametric regression with deep networks]]"]
review: draft
---

Let the target $f^\star$ lie in the class $\mathcal{G}$ of [[Target in a Holder ball of a composition class|the composition class]], let the inputs be drawn under the regression model of [[Regression model with inputs in the unit cube and normal noise]], let the estimator $\hat f_n$ take values in the class $\mathcal{W}(L, \mathbf{p}, s, A)$ of sparse deep ReLU networks — every parameter of the network bounded in absolute value by one, and at most $s$ of them nonzero — and let the depth $L$, the widths $\mathbf{p}$ and the number of active parameters $s$ satisfy the conditions of the source's Theorem 1, in particular $s \asymp n r_n \log n$ and $L$ between a logarithmic lower bound and of the order of $n r_n$. Then, if the gap

$$\Delta_n(\hat f_n, f^\star) := \mathbb{E}_{f^\star}\Bigl[ \hat R(\hat f_n) - \inf_{f \in \mathcal{W}(L, \mathbf{p}, s, A)} \hat R(f) \Bigr]$$

between the expected empirical risk of the estimator and the minimum over the class satisfies $\Delta_n(\hat f_n, f^\star) \le C\, r_n L \log^2 n$ for a constant $C$ that depends only on the composition, the prediction error $R(\hat f_n, f^\star)$ is bounded by

$$R(\hat f_n, f^\star) \le C\, r_n\, L\, \log^2 n,$$

with the same constant $C$ up to a factor; and if the gap is at least $C\, r_n L \log^2 n$, the prediction error is of the same order as the gap, within constants. Here $r_n$ is the compositional rate

$$r_n := \max_{i=0,\ldots,Q} n^{-\frac{2\beta_i^\star}{2\beta_i^\star + u_i}}, \qquad \beta_i^\star := \beta_i \prod_{\ell=i+1}^{Q} (\beta_\ell \wedge 1),$$

built from the effective smoothness $\beta_i^\star$ of the composition. In particular, an [[Empirical risk minimization|empirical risk minimizer]] over the class has prediction error at most $C\, r_n\, L\, \log^2 n$ (Corollary 1), and choosing the depth $L$ of the order of $\log n$ gives

$$R(\check f_n, f^\star) \le C\, r_n\, \log^3 n,$$

where $\check f_n$ is such a minimizer.

```quote
#### Theorem 1 . Consider the $d$-variate nonparametric regression model (1) for composite regression function (6) in the class $\mathcal{G}(q,\mathbf{d},\mathbf{t},\bm{\beta},K).$ Let $\widehat{f}_{n}$ be an estimator taking values in the network class $\mathcal{F}(L,(p_{i})_{i=0,\ldots,L+1},s,F)$ satisfying [...] There exist constants $C,C^{\prime}$ only depending on $q,\mathbf{d},\mathbf{t},\bm{\beta},F,$ such that if [...] In order to minimize the rate $\phi_{n}L\,\log^{2}n,$ the best choice is to choose $L$ of the order of $\log_{2}n.$ The rate in the regime $\Delta_{n}(\widehat{f}_{n},f_{0})\leq C\phi_{n}\,\log^{3}n$ becomes then [...]
```

> [!notation]
> - $\hat f_n$ — the estimator: a function of the sparse network class computed from the sample; the source writes it with a hat over the function.
> - $\mathcal{W}(L, \mathbf{p}, s, A)$ — the class of ReLU networks of depth $L$, width vector $\mathbf{p}$, at most $s$ active parameters and uniform norm at most $A$, with every parameter bounded in absolute value by one; the source writes it with the script letter for the function class.
> - $\mathbf{p}$ — the width vector of the network: the number of units of each layer; the source writes it in bold.
> - $s$ — the number of active parameters: the entries of the weight matrices and shift vectors that are nonzero; the source writes it `s`.
> - $A$ — the bound on the uniform norm of the functions of the class; the source writes it `F`.
> - $\Delta_n(\hat f_n, f^\star)$ — the gap between the expected empirical risk of the estimator and the minimum empirical risk over the class; the source writes it with a capital delta and a subscript $n$.
> - $r_n$ — the compositional rate of the target class, the maximum over the layers of the one-dimensional rates of the effective smoothness; the source writes it with the Greek letter phi and a subscript $n$.
> - $\beta_i^\star$ — the effective smoothness of the $i$-th layer: its Hölder index times the indices of the layers above, each capped at one.
> - $C$ — a constant that depends only on the composition and not on the sample; the source writes a second constant with a prime on it, and this note writes both with $C$.
> - $\check f_n$ — an empirical risk minimizer over the class; the source writes it with a tilde over the function.

## Proof

The source's Section 7. The upper bound is an oracle inequality (the source's Theorem 2) for the sparse network class, proved by empirical-process bounds on the covering numbers of the class, together with an approximation construction (the source's Theorem 5) that writes a function of the composition class as a network in the class with the stated depth and number of active parameters.

## Remarks

- The source writes the target with a subscript zero, the rate with the Greek letter phi, the network class with the script letter for the function class, the smoothness vector in bold, the composition depth with the letter `q` and the network norm bound with the letter `F`; this note writes $f^\star$, $r_n$, $\mathcal{W}$, $\beta_i$, $Q$ and $A$. The correspondence is given in the notation block above.
- The theorem is stated for an estimator whose empirical risk is close to the minimum over the class; the gap $\Delta_n$ is the price of a training procedure that does not reach the minimum, and the source discusses whether stochastic gradient descent keeps it small only as a heuristic (Section 2).
- The rate is not a lower bound on its own: the source's Theorem 3 proves that no estimator does better than $r_n$ uniformly over the class, so the bound is optimal up to the factors $L \log^2 n$.
- The conditions on the architecture and the sparsity are conditions (i)–(iv) of the source's Theorem 1, summarized here; they fix the depth, the widths and the number of active parameters in terms of $n$ and the composition.