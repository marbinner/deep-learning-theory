---
type: paper
title: "Agnostic Learning of a Single Neuron with Gradient Descent"
authors: ["Spencer Frei", "Yuan Cao", "Quanquan Gu"]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2005.14426"
summary: Shows that gradient descent on the empirical squared risk learns a best-fitting single neuron in the agnostic setting, with risk O(OPT) for strictly increasing Lipschitz activations and O(OPT^1/2) for ReLU under marginal spread.
review: draft
---

## What it shows

> [!notation]
> - $\mathsf{OPT}$ — the smallest population risk achievable by a single neuron in the model class.
> - $F$ — the population squared risk of the trained neuron.
> - $\delta$ — the failure probability of the guarantee.
> - $v$ — the weight vector of a best-fitting neuron.
> - $\xi$ — zero-mean sub-Gaussian label noise around the teacher.
> - $\varepsilon$ — the target accuracy of the realizable sample complexity.

- Considers a bias-free single neuron $x \mapsto \sigma(w^\top x)$ trained by full-batch gradient descent from $w_0 = 0$ on the empirical square loss, with no assumption relating labels to inputs beyond bounded inputs and labels (Section 1 and Section 3).
- When $\sigma$ satisfies Assumption 3.1 (continuous, nondecreasing, differentiable a.e., every derivative on a compact interval bounded below, and Lipschitz), gradient descent with a sufficiently small fixed step size reaches population risk at most a constant times $\mathsf{OPT}$ plus a term of order $n^{-1/2}$ with probability at least $1-\delta$ after polynomially many iterations, with constants depending on the input bound, the label bound, the Lipschitz constant and the lower derivative bound (Theorem 3.3).
- When $\sigma$ is ReLU and the input distribution satisfies the marginal spread condition of Assumption 3.2, the same gradient descent reaches population risk of order $\mathsf{OPT}^{1/2} + n^{-1/4}$ (Theorem 3.3).
- When the labels are $y = \sigma(v^\top x) + \xi$ with $\lVert v \rVert \le 1$ and $\sigma(v^\top x) - y$ sub-Gaussian, bounded inputs imply $F(w_t) \le \mathsf{OPT} + O(n^{-1/2}\sqrt{\log(d/\delta)})$ for strictly increasing activations and for ReLU with marginal spread (Theorem 4.1).
- In the realizable setting with $\mathsf{OPT}=0$, Appendix D gives a faster online SGD guarantee with sample and runtime complexity $O(\varepsilon^{-1})$ (Theorem D.1).

## Limits

- The neuron is bias-free, the inputs and labels are bounded, and the guarantees are for the squared loss; the strictly increasing condition excludes ReLU, while the ReLU guarantee holds only under the two-dimensional marginal spread condition and is a square-root multiplicative approximation.
- The sample and runtime complexity is independent of the dimension up to the constants for the input and label bounds and the activation constants, which may depend on the dimension (Section 3 and Appendix A).
- The results are for vanilla gradient descent on the empirical risk from zero with a fixed step size, not for arbitrary optimizers or architectures.
