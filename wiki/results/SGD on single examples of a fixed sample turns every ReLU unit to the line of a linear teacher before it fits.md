---
type: result
summary: "From a small start, SGD on single examples of one fixed sample first turns each ReLU unit to one of the two directions of a linear teacher, chosen by the sign of its output weight, and then fits the teacher with the units still aligned."
rigor: proved
kind: theorem
provenance: published
source: "[[tsikouras2026sgd]]"
locator: "Theorem 1, Section 3; Proposition B.1, Appendix B.7; Appendices B, C and F"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Noiseless linear target]]", "[[Two-layer ReLU network (definition)]]", "[[Small start with signed output weights and no ReLU unit turned far away from its side of a linear teacher]]", "[[Squared loss]]", "[[SGD on single examples drawn with replacement from one fixed sample]]", "[[Sample size and learning rate tied to the accuracy for SGD on a linear teacher]]"]
quantity: ["[[Population risk]]"]
models: ["[[Two-layer network]]"]
about: ["[[Neuron alignment and condensation]]", "[[Implicit bias of gradient descent]]"]
review: draft
---

Take [[Isotropic Gaussian covariates|isotropic Gaussian inputs]] and labels $y = \beta v^\top x$ for a unit vector $v$, without noise. Train both layers of a [[Two-layer ReLU network (definition)|two-layer ReLU network]] of width $m \ge 2$, $f(x;\theta) = \frac{1}{\sqrt m} \sum_j a_j \varphi(w_j^\top x)$, by [[SGD on single examples drawn with replacement from one fixed sample]] on half the squared error. The run begins at a [[Small start with signed output weights and no ReLU unit turned far away from its side of a linear teacher|small start]], and its sizes are as in [[Sample size and learning rate tied to the accuracy for SGD on a linear teacher]]. Let $s_j$ be the sign of $a_j$ at the start.

Then there are two numbers of steps $T_1 < T_2$, with $T_2 = O(D_1^2 \log^4(1/\varepsilon)/\varepsilon^3)$, that depend on $\varepsilon$, $\delta$, $d$ and $m$ only. With probability at least $1 - \delta$ over the sample and the order of the examples:

- No output weight changes its sign and no unit becomes zero up to step $T_2$.
- Up to step $T_1$ the network is still far too small to fit: $\bigl(\mathbb{E}\, f(x;\theta)^2\bigr)^{1/2} \le \beta \varepsilon^2$.
- At every step from $T_1$ to $T_2$, the angle between $w_j$ and $s_j v$ is at most $C \varepsilon \log(1/\varepsilon)$, for every unit $j$.
- At step $T_2$ the network fits the teacher on new inputs: $\bigl(\mathbb{E}\,(f(x;\theta) - y)^2\bigr)^{1/2} \le C \beta \varepsilon$.

**The theorem covers a finite number of steps, up to $T_2$.** This is more than one pass over the sample. It does not say that the run converges.

```quote
Directional alignment holds for every neuron at every iteration between $T_{1}$ and $T_{\star}$ (Phase II), while the fitting guarantee bounds the true population $L^{2}(\gamma_{d})$ error even though SGD only sees the $M$ training examples.
```

> [!notation]
> - $a_j$ — the output weight of unit $j$.
> - $T_1$ — the step at which all units have turned.
> - $T_2$ — the step at which the network fits, and the last one that the theorem covers.
> - $C$ — a universal constant.

## Proof

In the source, Section 3.1 and Appendices B to F. As long as the network is small, its output does not matter, and each unit feels the teacher alone. For Gaussian inputs the teacher pulls $w_j$ in the direction $s_j v$ with a strength proportional to $\lvert a_j \rvert$, whatever the direction of $w_j$ is. The part of $w_j$ along $s_j v$ and $\lvert a_j \rvert$ feed each other and grow exponentially, while the part across stays small. Then the network grows until it fits. The proof bounds how far the units can turn away during this growth. The noise of single examples is averaged over blocks of steps, and since the sample is fixed, the estimates hold for all weights at once.

## Remarks

- **The loss does not ask for this.** With two units, every network that equals the teacher has its units on the line of $v$. For every width $m \ge 4$ and every angle between zero and a right angle, there are networks that equal the teacher and whose units all make this angle with $s_j v$ (Corollary 2). SGD does not move from any of them, since the error is zero on every example (Section 4). That the units are aligned is therefore a choice made by the small start and the training.
- **What the aligned networks have in common.** Among all networks that equal the teacher, they are the ones with the smallest sum of $\lvert a_j \rvert \lVert w_j \rVert$. If the two layers are also balanced, they have the smallest sum of squared weights (Proposition 2). The theorem says that SGD comes near them. It does not say that SGD minimizes a norm in general.
- **Units go to one of two sides.** A unit with a positive output weight turns to $v$ and one with a negative output weight to $-v$. A linear function needs both.
- [[The start decides how SGD shares a linear teacher among the units of a ReLU network]] says how large each unit becomes.
- [[Gradient flow on orthonormal data adds one ReLU unit at a time as the initialization vanishes]] is a related result for gradient flow on orthonormal inputs, where the units are switched on one after another.
- Open according to the source: convergence of the same run, a larger start, larger learning rates and richer teachers (Section 7).
- The source writes the direction of the teacher as `\theta_\star`, the sample size as `M`, the second time as `T_\star` and `D` for $D_1$.
