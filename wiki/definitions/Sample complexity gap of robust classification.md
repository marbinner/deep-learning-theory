---
type: definition
kind: property
summary: A classification task needs more samples for a given robust accuracy than for the same standard accuracy, by a factor that grows with the dimension or the difficulty of the task.
source: "[[schmidt2018adversarially]]"
locator: "Section 2.1"
review: draft
---

A classification task has the **sample complexity gap of robust classification** when, for the same distribution of inputs and labels, the number of samples a learning algorithm needs to reach a given [[Robust classification error|robust classification error]] exceeds the number it needs to reach the same standard classification error, by a factor that grows with the dimension or with the difficulty of the task. In the Gaussian model the gap is a property of the task and not of an algorithm: the lower bound there holds for every learning algorithm, and no amount of algorithmic ingenuity removes it. In the Bernoulli model the lower bound holds only for linear classifiers, and thresholding removes the gap.

> [!notation]
> - $\beta$ — the robust classification error: the probability that the classifier errs on some input within the allowed perturbation of a fresh example.

```quote
Comparing Theorems 5 and 6, we see that the sample complexity $n$ required for robust generalization is bounded as

$$\frac{c}{\log d}\;\leq\;\frac{n}{\varepsilon^{2}\sqrt{d}}\;\leq\;c^{\prime}\;.$$

Hence the lower bound is nearly tight in our regime of interest.
When the perturbation has constant $\ell_{\infty}$-norm, the sample complexity of robust generalization is larger than that of standard generalization by $\sqrt{d}$, i.e., polynomial in the problem dimension.
This shows that for high-dimensional problems, adversarial robustness can provably require a significantly larger number of samples.
```

## Remarks

- The gap is a property of the task, the perturbation set and the classifiers allowed together: a task that has the gap for one perturbation set or one class of classifiers need not have it for another, and the source leaves other norms and other notions of robustness for future work.
- The property is shown by a lower bound on the number of samples and excluded by a result that reaches robustness from one sample: a task in which one sample suffices has no gap, whatever its standard sample complexity. Both directions are statements in this wiki, and they are about different distributions.
- The source states the gap for a perturbation of constant $\ell_\infty$ norm as a factor of $\sqrt{d}$ in the number of samples. It does not claim that $\sqrt{d}$ is the largest possible factor; it says that question is open.
