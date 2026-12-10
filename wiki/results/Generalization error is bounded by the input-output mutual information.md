---
type: result
summary: With independent examples and a sub-Gaussian loss, the expected gap between the test and training risk of a learning algorithm is at most the square root of its input-output mutual information divided by the sample size.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2017information]]"
locator: "Theorem 1, Eq. (10)"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Sub-Gaussian loss for every hypothesis]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
quantity: ["[[Generalization gap (definition)]]"]
uses: ["[[Input-output mutual information]]", "[[Generalization gap (definition)]]"]
review: draft
---

Let the training sample $S$ consist of $n$ examples drawn independently from a distribution $\mathcal{D}$ ([[Training set drawn independently from the data distribution]]), and let the loss on one example be $\kappa$-sub-Gaussian for every hypothesis ([[Sub-Gaussian loss for every hypothesis]]). Then every learning algorithm, randomized or deterministic, whatever its hypothesis class, satisfies

$$\bigl| \mathbb{E}\bigl[\operatorname{gap}(f)\bigr] \bigr| \le \sqrt{\frac{2\kappa^2}{n} \, \mathrm{I}(S; f)} ,$$

where $f$ is the hypothesis the algorithm returns on $S$, the expectation is over the draw of $S$ and the randomness of the algorithm, and $\mathrm{I}(S; f)$ is the [[Input-output mutual information|input-output mutual information]].

```quote
If $\ell(w,Z)$ is $\sigma$-subgaussian for all $w\in{\mathsf{W}}$, then $f(S,w)$ is $\sigma/\sqrt{n}$-subgaussian due to the i.i.d. assumption on $Z_{i}$’s, hence $f(\bar{S},\bar{W})$ is $\sigma/\sqrt{n}$-subgaussian. This, together with Lemma 1, leads to the following theorem. [...] Suppose $\ell(w,Z)$ is $\sigma$-subgaussian under $\mu$ for all $w\in{\mathsf{W}}$, then [...] $\big|{\rm gen}(\mu,P_{W|S})\big|\leq\sqrt{\frac{2\sigma^{2}}{n}I(S;W)}$.
```

## Proof

In the source, from a decoupling estimate (its Lemma 1): for a pair of random variables and an independent copy, the difference of the expectations of a sub-Gaussian function is at most the square root of twice its parameter squared times their mutual information. The empirical risk is that function of the sample and the hypothesis, and the population risk is its expectation over an independent example; the average over $n$ independent examples is $\kappa/\sqrt{n}$-sub-Gaussian, which gives the bound.

## Remarks

- The source writes the hypothesis `W`, the loss `\ell(w,Z)`, the parameter `\sigma`, and the generalization error `{\rm gen}(\mu,P_{W|S})`; here they are $f$, $\ell(f, Z)$, $\kappa$ and the expected [[Generalization gap (definition)|generalization gap]], because $\sigma$ is the standard deviation of the label noise throughout the wiki.
- The bound is on the absolute value of the expected gap. The source also gives a high-probability version under a bound on the mutual information, and a bound on the expected absolute gap (its Theorems 3 and 4), which need a sample complexity polynomial in the inverse accuracy rather than logarithmic.
- The hypothesis class, the distribution and the algorithm enter only through $\mathrm{I}(S; f)$; the paper presents this as the advantage of the framework over bounds that depend on one of them alone.
