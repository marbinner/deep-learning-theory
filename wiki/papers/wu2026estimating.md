---
type: paper
title: "Estimating the expected output of wide random MLPs more efficiently than sampling"
authors: [Wilson Wu, Victor Lecomte, Michael Winer, George Robinson, Jacob Hilton, Paul Christiano]
year: 2026
venue: arXiv preprint
arxiv: "2605.05179"
summary: Shows that the expected output of a wide random MLP over Gaussian inputs can be estimated without sampling, by propagating low-order cumulants, in less time than Monte Carlo sampling as the width grows.
review: draft
---

## What it shows

- Fixes the estimation problem, in Section 2.2: for a multilayer perceptron with equal input, hidden and output dimension, no biases and no final activation, whose weights are drawn independently from $\mathcal{N}(0, 2/m)$, estimate the expected output over $x \sim \mathcal{N}(0, I_m)$ from the weights alone, to a mean squared error of a target size $\varepsilon^2$, averaged over the weights. The estimate is of the expected output over inputs at fixed weights, which the paper calls a quenched average, and the theorem then averages its squared error over the weights; the paper says the infinite-width literature studies the output distribution at fixed inputs over random weights, in Section R.3.
- Gives a sample-free procedure, cumulant propagation, which represents the distribution of each layer's activations by its cumulants of order at most a chosen maximum order, propagates them through the linear step and the nonlinear step, and returns the estimated mean of the output, in Sections 4.1 and S.4.
- Proves that for polynomial activations and a fixed depth, this procedure reaches a mean squared error of $O(\varepsilon^2)$ in time $O(m^2/\varepsilon^2)$ — the same order as Monte Carlo sampling — for every error tolerance that is at least a fixed inverse power of the width for all large enough widths (the paper's "noticeable" functions), in Theorem 5.1.
- Proves that the factorized version, which keeps the cumulant tensor of the largest order in a factored form and leaves the lower orders unfactored, reaches the same error in time $O(m/\varepsilon^2)$ when $\varepsilon^2 = O(1/m^2)$, a factor of the width faster than sampling, in Theorem 5.2, Section 4.3 and Section S.8.5.
- Proves that the cumulant of order $r$ of a layer's preactivation has expected squared size $O(m^{2-r})$ when $r$ is even and every index occurs an even number of times, and $O(m^{1-r})$ otherwise, in Corollary S.2.14. This is the fact that the truncation exploits: the expected squared size of the higher cumulants of a wide random network's activations vanishes as the width grows.
- States a Hermite-based diagram summation formula, which expresses the cumulants of the activation applied to a random vector as a sum over diagrams in the cumulants of the vector and the Hermite coefficients of the activation, in Theorem A.2, and recovers the covariance propagation formula of Wright et al. (2024, Theorem 1) as its case of order two, in Corollary A.3.
- Reports experiments on ReLU multilayer perceptrons of width up to 256 and 2 to 12 hidden layers: the factorized versions reach a variance-normalized mean squared error lower than Monte Carlo sampling at the same number of floating-point operations by a factor of about 1,000 at 2 hidden layers and 10 to 100 at 4, and underperform sampling at 8 hidden layers once the cumulant order reaches 4, in Section 6.2 and Figure 2.
- Reports that the mean squared error of the basic version follows the predicted decay in the width, that an ablated version without the paper's two adjustments has an error that does not decay instead, and that the procedure estimates probabilities about 100 times below the reciprocal of the number of samples with a relative error under 30%, in Sections 6.3, 6.4 and 6.6.
- Demonstrates mechanistic distillation, in which a student network is trained by gradient descent on the cumulant-propagation estimate of its loss against a random teacher of a different width, and reports that it is slightly less efficient than distillation by stochastic gradient descent at a comparable number of operations per step, in Section 6.7 and Appendix H.

> [!notation]
> - $\varepsilon$ — the error tolerance of the estimation procedure: the mean squared error it is asked to reach.
> - $r$ — the order of a cumulant.

## Limits

- The theorems are stated for polynomial activation functions. The paper says that its proofs are not carried out for general measurable, polynomially bounded activations, and that it believes the extension needs additional analytic work, in Section S.1 and footnote 7 of Section 5.
- The number of hidden layers is held fixed in the theorems, and the dependence on it is not proved: the paper conjectures a mean squared error of at most a constant times a power of the ratio of the depth to the width, the power being the maximum cumulant order, and observes a growth like that power of the depth in Appendix D, which is worse than sampling, whose error does not grow with depth.
- The guarantees are for random weights at initialization. The paper says its algorithms "only have good guarantees for random networks, not partially trained ones", in Section 6.7, and discusses what an extension to trained networks would need in Section 7.2.
- The computational cost is counted in floating-point operations, with an adjustment that removes the redundant computation of symmetric tensors; measured in wall-clock time the advantage is smaller, and the paper attributes the difference to its unoptimized implementation, in Section 6.8 and Appendix I.
- The methods are developed for a loss that is the network's output or a closed-form function of it; the paper says that a loss that also depends on the input requires more work, and treats one such case in Appendix H.
