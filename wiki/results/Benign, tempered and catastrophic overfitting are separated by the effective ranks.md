---
type: result
summary: For a fixed spectrum with infinitely many non-zero eigenvalues, overfitting is benign, tempered or catastrophic when k over the first effective rank tends to zero, to a finite positive limit, or to infinity, respectively.
rigor: heuristic
provenance: published
source: "[[zhou2023agnostic]]"
locator: "Theorem 6"
assumes: ["[[Gaussian design ansatz]]", "[[Kernel ridge regression (definition)]]", "[[Squared loss]]", "[[Optimally tuned ridge penalty]]"]
independent-of: [target, initialization, regime]
frameworks: ["[[Kernel methods]]"]
models: ["[[Kernel ridge regression]]"]
about: ["[[Kernel methods]]"]
review: draft
---

Keep the setup of [[The cost of overfitting is bounded by the overfitting coefficient]]. Suppose that the spectrum of the kernel is fixed as the sample size $n$ increases and contains infinitely many non-zero eigenvalues, and let $r_k$ be its first effective rank, as in [[Effective rank of a covariance]]. Then the cost of overfitting of the ridgeless fit falls into one of three classes:

- if $\lim_{k \to \infty} k / r_k = 0$, then overfitting is **benign**: $\lim_{n \to \infty} \mathcal{E}_0 = 1$;
- if $\lim_{k \to \infty} k / r_k \in (0, \infty)$, then overfitting is **tempered**: $\lim_{n \to \infty} \mathcal{E}_0 \in (1, \infty)$;
- if $\lim_{k \to \infty} k / r_k = \infty$, then overfitting is **catastrophic**: $\lim_{n \to \infty} \mathcal{E}_0 = \infty$.

```quote
Suppose that the spectrum $\{\lambda_{i}\}$ is fixed as $n$ increases and contains infinitely many non-zero eigenvalues.
[...]
If   $\lim_{k\to\infty}k/r_{k}=0$, then overfitting is benign: $\lim_{n\to\infty}\mathcal{E}_{0}=1$.
[...]
If   $\lim_{k\to\infty}k/r_{k}\in(0,\infty)$, then overfitting is tempered: $\lim_{n\to\infty}\mathcal{E}_{0}\in(1,\infty)$.
[...]
If   $\lim_{k\to\infty}k/r_{k}=\infty$, then overfitting is catastrophic: $\lim_{n\to\infty}\mathcal{E}_{0}=\infty$.
```

## Derivation

In the source, Section 3.3 and Appendix A.3: the three cases are the three behaviours of the ratio $k/r_k$ along the spectrum. The benign case is read off from the upper bound of Theorem 2 of the source; the tempered case from the lower bound of Theorem 3 together with the upper bound of Theorem 8; and the catastrophic case from Theorem 5.

## Remarks

- The source presents this as a resolution of an open problem of Mallinar et al. (2022), who had observed the three classes empirically and left the characterization open.
- The theorem is about the limit of the overfitting coefficient $\mathcal{E}_0$, which bounds the cost of overfitting from above; the source notes that when the optimally tuned ridge is consistent the bound is tight, and that in general $\mathcal{E}_0$ still captures the qualitative behaviour: $\mathcal{E}_0 \to 1$ gives $\tilde{C} \to 1$ whatever the target, $\mathcal{E}_0 \to \infty$ with noise gives $\tilde{C} \to \infty$ whatever the target, and $1 < \lim \mathcal{E}_0 < \infty$ leaves the overfitting either benign or tempered.
- The assumption that the spectrum is fixed as $n$ grows is needed for the limits over $k$ and over $n$ to refer to one object; the source's Examples 1, 4 and 5 satisfy it, its Example 3 does not.
- The wiki has no page for the three-way taxonomy itself; the phenomenon pages [[Benign overfitting]] and [[Double descent]] are the closest existing pages, and the concept [[Interpolation]] describes the regime the taxonomy concerns.