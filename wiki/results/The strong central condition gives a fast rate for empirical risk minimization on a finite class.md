---
type: result
summary: On a finite class with bounded loss, the strong central condition gives empirical risk minimization excess risk at most a constant times the log of class size and confidence over n.
rigor: proved
kind: theorem
provenance: published
source: "[[vanerven2015fast]]"
locator: "Theorem 7.56"
assumes: ["[[Central condition]]", "[[Finite hypothesis class]]", "[[Bounded loss on one example]]", "[[Empirical risk minimization]]", "[[Training set drawn independently from the data distribution]]"]
independent-of: [initialization, regime]
quantity: ["[[Excess risk]]"]
about: ["[[Fast rates]]"]
review: draft
---

Let $\mathcal{F}$ be a [[Finite hypothesis class|finite]] [[Hypothesis class|hypothesis class]] of size $N$, let $\ell$ be a nonnegative loss taking values in $[0,C]$ under [[Bounded loss on one example]], and suppose that $(\ell,\mathcal{D},\mathcal{F})$ satisfies the [[Central condition|strong $\gamma$-central condition]] for some $\gamma>0$. Let $\hat f_n$ be a predictor returned by [[Empirical risk minimization]] from $n$ examples drawn under [[Training set drawn independently from the data distribution]]. Then for every $n\ge1$ and every $\delta\in(0,1)$, with probability at least $1-\delta$ over the training sample,

$$R(\hat f_n)-R(f_{\mathcal{F}})\le \frac{5\max\{C,1/\gamma\}\left(\log(1/\delta)+\log N\right)}{n},$$

where $R(f_{\mathcal{F}})$ is the smallest population risk in $\mathcal{F}$, so the left-hand side is the [[Excess risk|excess risk]] of the returned predictor.

```quote
Let $(\ell,\operatorname{\mathit{P}},\mathcal{F})$ satisfy the strong $\eta^{*}$-central condition, where $|\mathcal{F}|=N$, $\ell$ is a nonnegative loss, and $\sup_{f\in\mathcal{F}}\ell_{f}(Z)\leq V$ a.s. for a constant $V$. Then for all $n\geq 1$, with probability at least $1-\delta$

$\displaystyle\E_{Z\sim P}[\ell_{\hat{f}_{\mathbf{Z}}}(Z)]\leq\E_{Z\sim P}[\ell_{f^{*}}(Z)]+\frac{5\max\left\{V,\frac{1}{\eta^{*}}\right\}\left(\log\frac{1}{\delta}+\log N\right)}{n}.$
```

> [!notation]
> - $\delta$ — the allowed failure probability of the bound, a number in $(0,1)$.

## Proof

The source proves the theorem in Appendix A.4 with the Cramér–Chernoff method. For each predictor in the finite class with excess risk above a threshold proportional to $1/n$, it takes the largest parameter at which the exponential moment of its negative excess loss equals one, bounds its cumulant generating function at half that parameter by scaling the excess loss to $[-1,1]$ and applying Corollary 7.54, and applies Lemma 7.51 with zero threshold and that half parameter. A union bound over the $N$ predictors and inversion then give the high-probability oracle inequality with leading constant one.

## Remarks

- The source writes the central-condition parameter as `\eta^*`, the upper bound on the loss as `V`, and the distribution as `P`; here they are $\gamma$, $C$ and $\mathcal{D}$. The source's assumption that $\ell$ is nonnegative and bounded by `V` almost surely is [[Bounded loss on one example]] with the same bound.
- The bound is an exact oracle inequality: the factor multiplying $R(f_{\mathcal{F}})$ is one, and the excess risk is at most an explicit constant times $(\log(1/\delta)+\log N)/n$. The logarithmic dependence on $1/\delta$ and on the class size is the price of holding with high probability uniformly over the finite class.
- The source proves an extension to VC-type classes with a covering-number bound in Theorem 7.57, and derives intermediate rates for its weakened central condition in Corollary 7.58.
