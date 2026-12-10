---
type: assumption
summary: "A near-homogeneous network whose gradient flow reaches an empirical risk small compared with the homogeneous error the near-homogeneity defines. This is the condition under which the margin of a near-homogeneous network increases."
axis: data
source: "[[cai2025implicit]]"
locator: "Assumption 2"
review: draft
---

Let $f$ be a network that is near-$M$-homogeneous in the sense of the source's Definition 1, with the polynomial $\mathsf{p}_{\mathrm{a}}$ that its near-homogeneity defines. The [[Strong separability condition]] holds when there is a time $s > 0$ at which the gradient flow iterate $\theta_s$ satisfies

$$\mathcal{L}(\theta_s) < \exp(-\mathsf{p}_{\mathrm{a}}(\lVert \theta_s \rVert)) / n ,$$

where $\mathcal{L}$ is the training loss under the exponential loss and $n$ is the number of samples. For a homogeneous network $\mathsf{p}_{\mathrm{a}} = 0$ and the condition reduces to the separability condition that the training loss falls below $1/n$. For a non-homogeneous network it requires the empirical risk to fall far enough that the normalized margin can increase; the source shows by example that a generic near-homogeneous network without it need not exhibit margin growth.

> [!notation]
> - $M$ — the order of homogeneity of the network, the minimum degree for which near-homogeneity holds.
> - $\mathsf{p}_{\mathrm{a}}$ — the polynomial that the near-homogeneity of the network defines, which measures the homogeneous error.
> - $s$ — a time at which the gradient flow iterate satisfies the stated empirical risk.

```quote
Assumption 2 (Strong separability condition). Let $f(\bm{\theta};\mathbf{x})$ be a network satisfying Assumption 1. Assume that there exists a time $s>0$ such that $\bm{\theta}_{s}$ given by Equation GF satisfies $\mathcal{L}(\bm{\theta}_{s})<e^{-\mathsf{p}_{a}(\|\bm{\theta}_{s}\|)}/n,$ where $\mathsf{p}_{a}$ is defined in Equation 4 and $n$ is the number of samples.
```

## Remarks

- The condition restricts the data through the loss the gradient flow reaches: it is the non-homogeneous analogue of separability, not a condition on the inputs alone.
- It is weaker than it looks for homogeneous networks, where it is exactly the separability condition of Lyu and Li, and stronger for non-homogeneous ones, where the source states it is necessary for a generic near-homogeneous model to exhibit implicit bias.