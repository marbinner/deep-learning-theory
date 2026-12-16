---
type: paper
title: "The Generative Leap: Sharp Sample Complexity for Efficiently Learning Gaussian Multi-Index Models"
authors: [Alex Damian, Jason D. Lee, Joan Bruna]
year: 2025
arxiv: "2506.05500"
summary: "Introduces the generative leap exponent of a Gaussian multi-index model, proves a low-degree detection bound at d to half that power, and gives a U-statistic that recovers the index space at that sample size."
review: draft
---

## What it shows

A Gaussian multi-index model has Gaussian inputs in $d$ dimensions and a label whose law depends on the input only through the projection onto an unknown $r$-dimensional subspace (Definition 1). The paper extends the **generative exponent** of a single-index model to this setting as the **generative leap exponent** $k^\star$, read off a decomposition of the index space into leaps (Definition 3), and gives matching bounds on the sample complexity of recovering the index space.

- Proves a low-degree lower bound: for $d$ above $\max(r, k^\star)$, any polynomial degree up to $O(\log(d)^2)$, and any sample size below $d^{k^\star/2}$ by a power of the dimension, the likelihood ratio of a detection problem built from the leap decomposition has projection onto polynomials of that degree of norm $1 + o_d(1)$, so no such polynomial test weakly separates the two hypotheses (Theorem 1).
- Proves that the sample complexity $n = \tilde\Theta(d^{k^\star/2})$ is also sufficient: a matrix U-statistic over Hermite tensors, taken over disjoint pairs of samples and weighted by a positive semi-definite kernel of the labels, concentrates in operator norm once the sample size exceeds $d^{k/2}/\varepsilon + d r^k/\varepsilon^2$ up to constants (Theorem 2), and its leading eigenspace recovers the subspace of the next leap (Corollary 1). Iterating over the leaps recovers the whole index space to accuracy $\varepsilon$ from a sample size of that order, with no prior knowledge of the model (Theorem 3).
- Proves that the generative leap exponent is at most the information leap exponent of the model (Proposition 3), that a continuous piecewise-linear link, including any ReLU network with biases, has $k^\star \le 2$ (Proposition 5), and so recovers an arbitrary low-rank ReLU network target with a sample size linear in $d$ up to a constant (Corollary 2).
- Computes the exponent for $r$-Gaussian parity, which is $k^\star = r$ and needs $n = \Theta(d^{r/2})$ samples, and for staircase parities, intersections of half-spaces and polynomials, all with $k^\star \le 2$ (Proposition 4).
- Conjectures that the constant of the upper bound can be exponentially large in the hidden dimension $r$, from a model whose first leap is quadratic and whose next leap needs the rotation of the first directions identified (Section 4.2).

> [!notation]
> - $k^\star$ — the generative leap exponent of a Gaussian multi-index model: the largest leap of its leap decomposition.
> - $r$ — the dimension of the index space of the model.
> - $\mathcal{P}$ — the joint law of the projection of the input onto the index space and the label, written `\mathsf{P}` in the source.
> - $U^\star$ — the index space: the subspace of $\mathbb{R}^d$ onto which the input is projected before the label depends on it.
> - $\mathcal{T}$ — a transformation of the label applied to the Hermite tensor of an input.
> - $\mathcal{K}$ — a positive semi-definite kernel of two labels in the U-statistic, written `K` in the source.
> - $\Phi_i$ — the degree-$k$ Hermite tensor of the $i$-th input, reshaped as a $d \times d^{k-1}$ matrix, written `\phi(x_i)` in the source.
> - $U_n$ — the matrix U-statistic over disjoint pairs of samples.
> - $\Lambda_k(S)$ — the Hermite tensor of the residual input of degree $k$, given the label and the projection onto a subspace $S$.
> - $\zeta_k$ — the conditional $k$-th Hermite moment of the projection given the label.
> - $\varepsilon$ — the accuracy of the recovered subspace, in the distance of the two subspaces.
> - $C$ — a constant that depends on the model and the kernel, independent of the dimension.
> - $\omega$ — an order-of-growth symbol: a degree that grows faster than $\log d$.

## Limits

- The lower bound is inside the low-degree polynomial class, for tests of degree $O(\log(d)^2)$; it is not a bound for every polynomial-time algorithm, and the paper says that polynomial tests of degree growing faster than $\log d$ are only a step towards ruling out all noise-tolerant polynomial-time algorithms (Section 3).
- The paper focuses on subspace estimation and writes that full end-to-end learning of the target function is future work (Section 6); after the subspace is recovered, learning the link is a non-parametric regression whose cost depends on $r$ and the accuracy and may be exponential in $r$ (Section 5.2).
- The constants in the upper bound are not made explicit and may scale badly in $r$: the paper conjectures an exponential dependence on one example (Section 4.2), and its algorithm assumes knowledge of the sizes and dimensions of the leaps, though it says this can be lifted by increasing the degree until outlier eigenvalues appear (Remark 4).
- The data is isotropic Gaussian; extending the leap decomposition to other input distributions is left to future work (Section 6).
- The analysis is asymptotic in the dimension, with $r = O_d(1)$: the number of indices stays bounded while $d$ grows.
