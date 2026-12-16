---
type: result
summary: For any stochastic learning algorithm, the absolute difference between the expected disagreement rate of two of its runs and the expected test error of one run is at most the class aggregated calibration error of its ensemble.
rigor: proved
kind: theorem
provenance: published
source: "[[jiang2022assessing]]"
locator: "Theorem 4.2"
assumes: ["[[Two independent runs of one stochastic training algorithm]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
quantity: ["[[Class aggregated calibration error]]"]
about: ["[[Deep ensembles]]"]
uses: ["[[Generalization disagreement equality of a stochastic learning algorithm]]", "[[Class aggregated calibration error]]"]
review: draft
---

Let $\mathcal{A}$ be any stochastic learning algorithm and $\tilde h$ the [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] of its runs on the distribution $\mathcal{D}$. Then

$$\Bigl| \mathbb{E}_{h, h' \sim \mathscr{H}_{\mathcal{A}}}\bigl[\texttt{Dis}_{\mathcal{D}}(h, h')\bigr] - \mathbb{E}_{h \sim \mathscr{H}_{\mathcal{A}}}\bigl[\texttt{TestErr}_{\mathcal{D}}(h)\bigr] \Bigr| \leq \text{CACE}_{\mathcal{D}}(\tilde h) ,$$

with $\text{CACE}_{\mathcal{D}}(\tilde h)$ the [[Class aggregated calibration error]] of the ensemble on $\mathcal{D}$: the deviation from GDE is bounded by how far the ensemble is from [[Class-aggregated calibration]], with no assumption that it is close. When the ensemble is exactly calibrated the right-hand side is zero and the equality of [[Calibration of the ensemble implies the generalization disagreement equality]] is recovered; the bound holds for any algorithm and any distribution.

```quote
We show below that GDE holds approximately when the calibration error is low (and naturally, as a special case, holds perfectly when calibration error is zero). [...] In other words, for each confidence value $q$, we look at the absolute difference between the left and right hand sides of Definition 4.3, and then weight the difference by the proportion of instances where a confidence value of $q$ is achieved.
```

> [!notation]
> - $\texttt{Dis}_{\mathcal{D}}(h, h')$ — the [[Disagreement rate of two hypotheses|disagreement rate]] of the hypotheses $h$ and $h'$ on the distribution $\mathcal{D}$.
> - $\texttt{TestErr}_{\mathcal{D}}(h)$ — the test error of the hypothesis $h$ on the distribution $\mathcal{D}$: the probability that $h$ predicts the true label wrongly on a new draw from $\mathcal{D}$.

## Proof

The source defers the proof to Appendix B.3; [[kirsch2022note]] give a short one (their Theorem 4.5): the CACE integral is bounded below by the integral of the two weighted terms taken separately, which are the expected test error and the expected disagreement; monotonicity of integration gives the first inequality and the triangle inequality the second, which bounds the absolute value of the difference of the two integrals.

## Remarks

- The bound is loose in the source's measurements: on CIFAR-10 with ResNet18 and 10,000 training examples, the gap between test error and disagreement is $0.012$ for AllDiff while the CACE of the 100-model ensemble is $0.0437$ (its Table 1); the source suggests this may indicate a lack of data or models, or that the theory can be refined (its Section 5).
- Measuring CACE needs labels on $\mathcal{D}$, so the bound does not by itself give a label-free estimate of the test error; the source notes this as a gap (its Section 5, Caveats), and [[kirsch2022note]] call the resulting argument circular.
- The result holds more generally for any probabilistic classifier in place of the ensemble: if a single calibrated network predicts with softmax probabilities, the disagreement rate between two independently sampled one-hot predictions from it equals the test error of the softmax predictions (its Section 4, Remark after Theorem 4.2).