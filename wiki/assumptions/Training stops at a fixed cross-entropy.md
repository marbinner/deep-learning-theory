---
type: assumption
summary: Training runs an optimizer on the training sample and stops when an estimate of the average cross-entropy loss on that sample reaches a fixed small target, the same target for every model that is compared.
axis: algorithm
source: "[[jiang2020fantastic]]"
locator: "Section 3"
review: draft
---

Training runs an optimizer on the training sample and stops when an estimate of the average cross-entropy loss on that sample reaches a fixed small target, the same target for every model that is compared, rather than after a fixed number of epochs or steps. The estimate itself is noisy, so the recorded losses need not be identical: in the first source they form a long-tailed distribution centred at the target, because the training loss is estimated on 100 randomly sampled minibatches rather than evaluated over the whole sample. The parameters that are recorded are those at the stopping time, so that the models are compared at a common stopping criterion and not at a common amount of optimization work.

```quote
We trained these models to convergence. Convergence criterion is chosen as when cross-entropy loss reaches the value 0.01.
```

## Remarks

- The target is part of the statement that cites this condition, not of the condition. The sources of [[Empirical evaluation of generalization measures]] use $0.01$: [[jiang2020fantastic]] estimates the training loss on 100 randomly sampled minibatches (Section 3) and [[dziugaite2020search]] computes it over the entire training dataset (Appendix C.4).
- The rule is part of the algorithm because it decides which parameters are recorded. The same optimizer run for a fixed number of steps defines a different distribution over the returned parameters.
- The first source states why it prefers it to a fixed number of epochs: a faster optimizer would otherwise fit the training data more, and the training loss itself would predict the generalization gap. It also reports that models with the same cross-entropy have very similar training error (Appendix A.2). The second source uses the same criterion in order to match the first, rather than giving a separate argument for it (Section 5, footnote 3; Appendix C.4).
- This is not [[Training stops at zero training error]], though in these experiments the recorded networks reach above 99% training accuracy in the first source (Section 3), and the second source states that its criterion also yields zero training error (Section 5, footnote 3).
- The condition says nothing about which optimizer is run; that is a separate condition on the algorithm.