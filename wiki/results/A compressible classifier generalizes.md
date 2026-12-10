---
type: result
summary: A classifier that agrees with a member of a class of few discrete parameters on every training example has test error at most its training margin error plus a term of order the square root of the number of bits divided by the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[arora2018stronger]]"
locator: "Theorem 2.1, with the proof in Appendix A.1"
about: ["[[Compression bounds]]"]
assumes: ["[[Training set drawn independently from the data distribution]]", "[[The compressed class is fixed before the training sample is seen]]"]
independent-of: [target, architecture, initialization, objective, regime]
quantity: ["[[Classification error]]"]
review: draft
---

Let $f$ be a classifier that assigns a real score to each of $k$ classes, let the training sample $S$ of $n$ examples be drawn under [[Training set drawn independently from the data distribution]], and let $\mathcal{G} = \{g_z : z \in \mathcal{Z}\}$ be a class of classifiers indexed by a parameter set $z$ of $q$ parameters, each taking at most $r$ discrete values. The class is fixed before $S$ is drawn, as [[The compressed class is fixed before the training sample is seen]] requires. Suppose $f$ is [[Compressible classifier|$(\gamma, S)$-compressible]] via $\mathcal{G}$ at tolerance $\gamma$. Then, with probability at least $1 - \delta$ over the draw of the training sample, where the constant in the order notation depends on $\delta$, there is a parameter set $z$ such that the [[Classification error]] of the compressed classifier is bounded by the empirical margin loss of $f$ at margin $\gamma$,

$$\varepsilon(g_z) \le \hat L_\gamma(f) + O\left(\sqrt{\frac{q \log r}{n}}\right),$$

where $\hat L_\gamma(f)$ is the fraction of training examples on which the score of the true class exceeds the best score of another class by at most $\gamma$.

```quote
Suppose $G_{\mathcal{A},s}=\{g_{A,s}|A\in\mathcal{A}\}$ where $A$ is a set of $q$ parameters each of which can have at most $r$ discrete values and $s$ is a helper string. Let $S$ be a training set with $m$ samples. If the trained classifier $f$ is $(\gamma,S)$-compressible via $G_{\mathcal{A},s}$ with helper string $s$, then there exists $A\in\mathcal{A}$ with high probability over the training set,
```

> [!notation]
> - $\mathcal{G}$ — the class of compressed classifiers: the classifiers $g_z$ indexed by the parameter sets $z \in \mathcal{Z}$.
> - $\mathcal{Z}$ — the set of parameter sets from which the compressed classifier is drawn.
> - $\hat L_\gamma$ — the empirical margin loss of $f$ at margin $\gamma$: the fraction of training examples on which the score of the true class exceeds the best score of another class by at most $\gamma$.
> - $\tau$ — the deviation of the training classification loss from the test classification error in the concentration bound of the proof.
> - $s$ — the helper string: a string fixed before the training sample is seen, which the compressed classifier may use.
> - $\delta$ — the confidence: the bound holds with probability at least $1 - \delta$.

## Proof

The source proves it in Appendix A.1 in two steps. For a fixed parameter set $z$, the training classification loss of $g_z$ is an average of $n$ independent Bernoulli variables with mean its test classification error, so a Chernoff bound puts the gap above $\tau$ at probability at most $\exp(-2\tau^2 n)$; there are at most $r^q$ parameter sets, so a union bound over them holds except with probability $r^q \exp(-2\tau^2 n)$, which is at most $\delta$ when $\tau$ is of order $\sqrt{(q \log r + \log(1/\delta))/n}$. Second, on every training example at which $f$ has margin at least $\gamma$, the compressed classifier $g_z$ classifies the example as $f$ does, because the two scores differ by at most $\gamma$; so the training classification loss of $g_z$ is at most the training margin loss of $f$ at margin $\gamma$. Adding the two gives the bound.

## Remarks

- The theorem bounds the error of the compressed classifier $g_z$, not of the trained classifier $f$. The source says in the remark after the theorem that a bound on $f$ itself would follow if the compressibility held on the whole input domain rather than on the training sample, and leaves that for future work.
- The bound is stated for the 0--1 classification loss of a multiclass classifier; the margin loss at $\gamma$ is the fraction of training examples on which the correct class is not ahead of every other class by more than $\gamma$.
- The source states the theorem with a helper string $s$ fixed before the sample is seen; here it is stated without one. The class $\mathcal{G}$ is fixed before the sample is drawn, as [[The compressed class is fixed before the training sample is seen]] records. Allowing a helper string only enlarges the family of classes that may be used, and the theorem holds for each fixed string.
- The condition that the class is fixed in advance is not cosmetic: if the class could be chosen after seeing $S$, one could take $\mathcal{G}=\{f\}$ for the trained classifier $f$ and the theorem would claim a bound on the test error of $f$ with no complexity term. The source fixes the class through the helper string and takes the probability over the sample only.
- The source writes the sample size as `m`, the test classification loss as `L_0` and the parameter set as `A`; here the sample size is $n$, the error is $\varepsilon$ and the parameter set is $z$.
