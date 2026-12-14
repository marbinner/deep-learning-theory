---
type: result
summary: In two-layer mean-field networks trained on a single example, richer training lowers the variance of the test prediction over random initializations, and the square deviation from the infinite-width dynamics falls as one over the width.
rigor: heuristic
provenance: published
source: "[[bordelon2023dynamics]]"
locator: "Section 6.1, Proposition 4 (Eq. (8)) and Figure 3"
assumes: ["[[Mean-field parameterization at fixed feature-learning strength]]", "[[Gradient flow with the mean-field learning rate]]"]
independent-of: [data, target]
uses: ["[[Feature and gradient kernels]]"]
quantity: "[[Variance of the order parameters over random initializations]]"
models: ["[[Two-layer network]]"]
about: ["[[Finite-width corrections]]", "[[Randomness of learned features at finite width]]"]
review: draft
---

Take a two-layer network in the [[Mean-field parameterization at fixed feature-learning strength|mean-field parameterization]], trained by [[Gradient flow with the mean-field learning rate|gradient flow with the mean-field learning rate]] on a single training example, with feature-learning strength $\gamma$. Then the covariance of the vector of the training error, the test prediction, and the train and train-test neural tangent kernels, over the random initialization, is given in closed form by the propagator of [[The covariance of a finite-width network's order parameters over random initializations falls with the width|the previous result]]: it is coupled through the sensitivity of the kernels to the error signal, with the uncoupled variances of the kernels as its source. The source reports from the ensemble of Figure 3, in $1000$ two-layer tanh networks of width $256$ trained on a single training point: the square deviation of every order parameter from the infinite-width dynamics scales as $O(1/m)$; the variance of the training error initially increases and then decreases as the point is fit, peaking earlier and lower for richer training; and the variance of the test prediction increases with time but decreases with $\gamma$. The train-error variance goes to zero at late time as the model approaches interpolation, but the test-prediction variance does not: the richer networks reach a lower asymptotic variance.

```quote
As predicted by theory, all average squared deviations from the infinite width DMFT scale as $\mathcal{O}(N^{-1})$. [...] The variance of the train error $\Delta(t)$ peaks earlier and at a lower value for richer training, but all variances go to zero at late time as the model approaches the interpolation condition $\Delta=0$. [...] While the train prediction variance goes to zero, the test point prediction does not, with richer networks reaching a lower asymptotic variance.
```

## Derivation

The source computes the Hessian of the mean-field action for this setting and inverts it (Appendix I): the covariance is the inverse of a block matrix built from the Heaviside-coupled kernels and errors, times the block of uncoupled variances of the kernels, times the transpose of the first inverse (Proposition 4, Eq. (8)).

> [!notation]
> - $\gamma$ — the feature-learning strength of the [[Mean-field parameterization at fixed feature-learning strength|mean-field parameterization]]: the output is divided by it and by the width, and the learning rate is scaled by its square.

## Remarks

- The source derives this at the level of physics, as a perturbative expansion around the mean-field limit, not as a formally rigorous proof (Section 10).
- The reduction of the test-prediction variance with $\gamma$ is the source's explanation of why feature-learning networks show less seed-to-seed variance than lazy ones; it says the reduction is not from a smaller uncoupled variance, which increases in $\gamma$, but from the coupling of perturbations across time (Section 6.1, Figure A.1).
- The statement is about one training example; with several training examples the variance correction is of order the number of examples over the width, and the leading approximation breaks down when the two become comparable (Section 6.2).
- The source names no condition on the regime beyond "wide" and "a single training example": the width is large and finite, the sample count is one, and no scaling of the depth or the input dimension is stated, so this note records no condition on the regime. The loss is left open in Section 6, though the error dynamics the propagator is built from are the squared-error ones (Appendix H).
- The source writes the width as `N` and the feature-learning strength as `\gamma`; this wiki writes them $m$ and $\gamma$.