---
type: result
summary: In a deep linear network trained from a small initialization by gradient flow on a noiseless linear target, the tangent kernel at infinite time gains a term proportional to the label kernel that grows with depth.
rigor: heuristic
provenance: published
source: "[[shan2021theory]]"
locator: "Section 5.1, Eq. (12)"
assumes: ["[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Small initialization of the weights]]", "[[Noiseless linear target]]", "[[Isotropic Gaussian covariates]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]"]
quantity: ["[[Kernel-target alignment]]"]
about: ["[[Kernel alignment during training]]"]
review: draft
---

Consider a [[Deep linear network (definition)|deep linear network]] with $L$ hidden layers and $L+1$ weight matrices, with a scalar output,

$$f(x;\theta) = W^{(L+1)} W^{(L)} \cdots W^{(1)} x,$$

trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]], from a [[Small initialization of the weights|small initialization]], on a [[Noiseless linear target|noiseless linear target]] $y = \beta^\top x$ with inputs drawn from [[Isotropic Gaussian covariates]]. Then, in the limit of [[Infinite training time|infinite training time]], the tangent kernel on the training inputs satisfies

$$K_\infty \propto L\, yy^\top + K_0 .$$

The term in the direction of the labels is proportional to the depth $L$, while the initial kernel $K_0$ does not depend on the depth in this way. Hence, for a fixed $K_0$, a deeper linear network reaches a larger [[Kernel-target alignment]] with the target, and the kernel is not fully aligned even at infinite time because $K_0$ remains in the sum.

> [!notation]
> - $\beta$ — the coefficient vector of the linear target, $y = \beta^\top x$.
> - $r_l(t)$ — the unit vector of layer $l$ in the rank-one factorization $W^{(l)} = u(t)\, r_{l+1}(t) r_l(t)^\top$.
> - $u(t)$ — the scalar strength of the rank-one factorization of the weight matrices.

```quote
The fixed point for $\bm{r}_{1}$ is the direction of the linear teacher $\bm{\beta}$ , since the network must interpolate the data. Thus if one were to evaluate the kernel on the training data, they would obtain

$$\bm{K}_{\infty}\propto L\bm{y}\bm{y}^{\top}+\bm{K}_{0}.$$

(12)

This is the central result of our theory for linear networks and provides several insights. First, nonlinear activation functions are not necessary for kernel alignment. Second, Even at infinite time, the kernel is not fully aligned with the target function, $\bm{y}\bm{y}^{T}$, as observed in empirical studies(Bahri et al., 2021). Finally, since the first term is linear in network depth, this expression predicts that kernel alignment is more prominent in deeper networks.
```

## Derivation

In the source, Section 5.1 and Appendix A. From a small initialization, the conservation law of the weight products, $\frac{\mathrm{d}}{\mathrm{d}t}[W^{(l)} W^{(l)\top} - W^{(l+1)\top} W^{(l+1)}] = 0$, makes each layer approximately balanced, so each weight matrix is approximately rank one, $W^{(l)} = u(t)\, r_{l+1}(t) r_l(t)^\top$ with unit vectors $r_l$. Summing the contributions of the $L+1$ layers to the tangent kernel gives

$$K(x, x') = u(t)^{2L-2}\, x^\top\bigl[L\, r_1(t) r_1(t)^\top + I\bigr]x' .$$

The network must interpolate the data, so the fixed point of $r_1$ is the direction of the teacher $\beta$, and evaluating the kernel on the training inputs gives Eq. (12).

## Remarks

- The derivation is an approximation: the balancedness of the layers holds only up to the size of the initialization, and the rank-one form is a conclusion drawn from that conservation law, so it inherits the approximation. The source says that its derivations rest on heuristic assumptions and ansatzes that should be made rigorous.
- The source reports the numerical check of the prediction that deeper networks align more: two-layer ReLU MLPs of different depths, trained on the same MNIST task, reach higher final alignment when they are deeper (Figure 5). That check is for nonlinear networks and is not part of this linear result.
- The source writes `L` for the number of hidden layers and `w^{L+1}` for the output weights; this note writes the output weights as $W^{(L+1)}$, a matrix of one row, and counts $L+1$ weight matrices, as in [[Deep linear network (definition)]].
- The source's numerical experiment draws the inputs from a Gaussian; the derivation of Eq. (12) itself uses only that the target is linear and that the network interpolates the data. The Gaussian is the data condition of the setting the source states, not a step of the derivation.
