---
type: definition
kind: procedure
summary: Training a network with its weights constrained to a random low-dimensional linear subspace around a fixed initialization, which makes the trained model compressible to the subspace coordinates.
source: "[[lotfi2022compression]]"
locator: "Section 4, Equation (3)"
axis: algorithm
about: ["[[Non-vacuous generalization bounds at scale]]"]
review: draft
---

Let $\theta_0 \in \mathbb{R}^p$ be a fixed initialization of the parameters and $P \in \mathbb{R}^{p \times s}$ a fixed matrix with approximately orthonormal columns, chosen at random (a Gaussian matrix normalized, or a Kronecker-structured or sparse approximation of it). **Random linear subspace training** parameterizes the model by

$$\theta = \theta_0 + P c , \qquad c \in \mathbb{R}^s ,$$

and trains only the $s$ coordinates $c$ by backpropagating through the transformation. The trained model differs from the initialization by a vector in an $s$-dimensional subspace, so its description length is the description length of $c$ and not of $\theta$; with quantization of $c$ and arithmetic coding this is the compressed size that enters the bounds of [[lotfi2022compression]] and [[lotfi2024languagemodels]]. The method rests on the intrinsic dimensionality of Li et al. (2018), which scales with the complexity of the task — more complex tasks require a larger intrinsic dimension; the papers choose the subspace dimension by search to produce the best bound.

```quote
The weights of a neural network $\theta\in\mathbb{R}^{D}$ are parametrized in terms of an initialization $\theta_{0}$ and a projection $w\in\mathbb{R}^{d}$ to a lower dimensional subspace through a fixed matrix $P\in\mathbb{R}^{D\times d}$, [...] To facilitate favorable conditioning during optimization, $P$ is chosen to be approximately orthonormal [...] In its original form, intrinsic dimensionality (ID) is only used as a scientific tool to measure the complexity of the learning task. [...] ID combined with quantization can serve as an effective model compression method.
```

> [!notation]
> - $P$ — the projector of the subspace: a fixed matrix with approximately orthonormal columns, chosen at random.
> - $s$ — the dimension of the subspace: the number of coordinates that are trained. Here $s$ is a dimension, not a subsample size.
> - $c$ — the coordinates of the trained parameters in the subspace.

## Remarks

- The parameterization comes from the intrinsic dimensionality of Li et al. (2018), which used it as a scientific tool to measure the complexity of a task; the compression papers use it as a training method that produces compressible models.
- The construction matters for the bound only through the description length of $c$: any $P$ with approximately orthonormal columns gives a valid code, and the papers compare dense, sparse and Kronecker-structured projectors for speed and training quality; the bound depends on the projector choice through the subspace dimension, which both papers optimize to produce the best bound.
- [[lotfi2022compression]] adds learned quantization of $c$ and arithmetic coding over the empirical probabilities of the quantization levels, which is what brings the description length down to a few kilobytes on image tasks; [[lotfi2024languagemodels]] composes the subspace with low-rank adaptation ([[SubLoRA]]) for language models.