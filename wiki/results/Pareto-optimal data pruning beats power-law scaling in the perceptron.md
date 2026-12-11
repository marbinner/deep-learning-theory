---
type: result
summary: In the teacher-student perceptron with Gaussian inputs, a probe that matches the teacher and a compression level that falls as the data grow make the test error fall at least exponentially in the number of retained examples.
rigor: heuristic
provenance: published
source: "[[sorscher2022beyond]]"
locator: "Section 3 and Figure 1A"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Labels from a single-index teacher]]", "[[Linearly separable data]]", "[[Maximum-margin classifier]]", "[[Proportional asymptotics]]"]
independent-of: ["initialization"]
shows: ["[[Better-than-power-law scaling of the test error]]"]
models: ["[[Perceptron]]"]
review: draft
---

Let the inputs be [[Isotropic Gaussian covariates|isotropic Gaussian]] and the labels come from [[Labels from a single-index teacher|a single-index teacher]] whose link is the sign, so that the data are [[Linearly separable data|linearly separable]]. A probe classifier is trained on the $n$ examples, every example is scored by its margin under the probe, and a [[Data pruning algorithm|data pruning algorithm]] keeps the $n_{\mathrm{prune}} = r n$ examples with the smallest margins. A new classifier is fitted to the retained examples as their [[Maximum-margin classifier]], and its test error $R$ is measured on a fresh input. In the limit of [[Proportional asymptotics]], with the probe's weight vector at angle $\omega$ to the teacher's, take $\omega = 0$.

Then, at a fixed compression level $r$, the test error falls exponentially in the ratio $n_{\mathrm{prune}}/p$ at first and then returns to the power law $R \propto (n_{\mathrm{prune}}/p)^{-1}$ of training on random subsets of the same size, so that a fixed compression level gives no asymptotic gain. If instead the compression level is decreased as $n$ grows, the smallest test error over all compression levels at each $n_{\mathrm{prune}}$ — the Pareto frontier — falls at least exponentially in $n_{\mathrm{prune}}/p$ over the range of the calculation.

> [!notation]
> - $\omega$ — the angle between the probe's weight vector and the teacher's.

```quote
First, we note the test error curve for $f=1$ in Fig. A corresponding to no pruning, or equivalently to randomly pruning a larger dataset of size $\alpha_{\text{tot}}$ down to a size $\alpha_{\text{prune}}$, exhibits the well known classical perceptron learning power law scaling $\varepsilon\propto\alpha_{\text{prune}}^{-1}$. [...] A second prediction of our theory is that when keeping a fixed fraction $f$ of the hardest examples as $\alpha_{\text{tot}}$ increases [...] the error initially drops exponentially in $\alpha_{\text{prune}}=f\alpha_{\text{tot}}$, but then settles into the universal power law $\varepsilon\propto\alpha_{\text{prune}}^{-1}$ for all fixed $f$. Thus there is no asymptotic advantage to data pruning at a fixed $f$. However, by pruning more aggressively (smaller $f$) when given more initial data (larger $\alpha_{\text{tot}}$), one can achieve a Pareto optimal test error as a function of pruned dataset size $\alpha_{\text{prune}}$ that remarkably traces out at least an exponential scaling law (Fig. A, purple curve).
```

## Derivation

[[sorscher2022beyond]] computes the test error of the maximum-margin classifier on the pruned data with the replica method of statistical mechanics (Appendix A). The probe enters the calculation only through the angle $\omega$ between its weight vector and the teacher's; its weight vector is approximated as a random Gaussian vector conditioned on that angle. The result is a set of saddle-point equations for three order parameters, whose solution gives the test error as a function of the number of examples before pruning, the compression level and $\omega$. The Pareto frontier in the statement is the lower envelope of that surface over the compression level, at each number of retained examples.

The source explains the frontier through the information that each retained example carries about the teacher's decision boundary (Section 3 and Appendix A.6): with random data the information gain per example falls as a power law, while aggressive pruning can hold it at a positive rate, which is what permits the error to fall exponentially.

## Remarks

- The source writes `P` for the number of examples, `N` for the input dimension and the number of weights, `alpha_tot = P/N` and `alpha_prune = P_prune/N`; this note writes $n$, $p$ and $n_{\mathrm{prune}}$, and the ratio $n_{\mathrm{prune}}/p$ plays the role of `alpha_prune`.
- The calculation is a replica calculation. The source calls it asymptotically exact in the high-dimensional limit under the Gaussian approximation of the probe; it is not a proof for a finite perceptron.
- The conclusion is about a perceptron with Gaussian inputs and a noiseless sign teacher. It does not say that the same frontier is reached by a deep network, and the evidence for deep networks is the separate observation of [[Data pruning beats power-law scaling on ResNets trained on CIFAR-10, SVHN and ImageNet]].
- The statement is about the maximum-margin classifier, which is fixed by the retained data alone. That is why no part of the result depends on the initialization.
