---
type: result
summary: "On a wide quadratic teacher, online SGD that keeps the weight vectors orthonormal, with a small least-squares fit at the end, has the risk curve of gradient flow. For fast decaying weights it needs nearly linearly many samples."
rigor: proved
kind: theorem
provenance: published
source: "[[benarous2025learning]]"
locator: "Theorem 2 and Corollary 2, Section 4; Appendices D.4, E and F"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Quadratic teacher with power-law weights over a number of directions that grows with the dimension]]", "[[Quadratic student with centred units and no output weights]]", "[[Student weight vectors drawn uniformly among orthonormal families]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Online SGD on orthonormal weight matrices with a final least-squares fit]]", "[[Student width in proportion to a slowly decaying teacher and fixed for a fast decaying one]]"]
uses: ["[[Gradient flow on a quadratic network learns the directions of a wide teacher at times inverse to their weights]]"]
shows: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]", "[[Online learning dynamics in teacher-student models]]", "[[Effective dynamics of summary statistics]]"]
review: draft
---

Take the inputs, the teacher, the student and the sizes of [[Gradient flow on a quadratic network learns the directions of a wide teacher at times inverse to their weights]], and use the risk $\mathcal{E}$, the time $\tau_0$ and the number $m_1$ of directions that the width can hold, as defined there. Start from [[Student weight vectors drawn uniformly among orthonormal families|a uniformly random orthonormal family]] and train by [[Online SGD on orthonormal weight matrices with a final least-squares fit]], with one fresh example at each step and a learning rate of order

$$\eta \asymp \frac{1}{d\, P^{\gamma}\, \operatorname{polylog}(1 + d/m)} \ \text{ for } \gamma < \tfrac12, \qquad \eta \asymp \frac{1}{d\, \operatorname{polylog}(d)} \ \text{ for } \gamma > \tfrac12 .$$

Then, with probability $1 - o(d^{-2}) - O(m^{-2})$:

- **Curve.** Each direction $k \le m_1$ is learned after $k^\gamma \tau_0 / \eta$ steps. After $t \tau_0/\eta$ steps, the network that the final fit gives has the risk of gradient flow at the time $t\tau_0$, up to $o(1)$ and away from the jumps. For $\gamma > 1/2$ its limit is of the order of $t^{-(2\gamma - 1)/\gamma} + m^{-(2\gamma - 1)}$ for $t \ge 1$. The source states this last shape with probability $1 - O(1/m)$.
- **Number of steps, which is also the number of examples.** The risk is within $o(1)$ of the smallest risk of a network of this width after
$$T \ge d\, P^{1 + \gamma} \operatorname{polylog}(1 + d/m) \ \text{ for } \gamma < \tfrac12, \qquad T \ge d\, \operatorname{polylog}(d) \ \text{ for } \gamma > \tfrac12 .$$

**The theorem covers training from the random start until the best risk of the width is reached.**

```quote
a sufficiently small learning rate $\eta$ ensures that running online SGD for $t$ steps closely tracks the population gradient flow trajectory (GF) at time $\eta t$, exhibiting the same scaling behavior.
```

> [!notation]
> - $P$ — the number of directions of the teacher.
> - $T$ — the number of steps after which the best risk of the width is reached.
> - $\operatorname{polylog}$ — a power of the logarithm of its argument.

## Proof

In the source, Section 5.2 and Appendix F. The matrix of the overlaps follows a discrete version of the Riccati equation of gradient flow, plus noise from the single examples. The noise is moved out of the unknown by a change of variables. What is left lies between two noiseless recursions that keep the order of their starting points, and both follow gradient flow. The number of overlaps grows with the dimension for $\gamma < 1/2$, so the usual limit theorems for a fixed number of statistics do not apply.

## Remarks

- **The algorithm is not plain SGD.** The weight vectors are made orthonormal after every step. That SGD on the free weights has the same curve is a conjecture of the source (Remark 3), which it supports with a simulation of online SGD with batches of $d$ examples at $d = 3200$ and $P = 2400$ (Figure 1).
- The final fit uses of the order of $m^2 \log^5 d$ more examples, which is small against the examples of the steps.
- **How good is the number of examples?** For $\gamma > 1/2$ it is linear in $d$ up to logarithms, which the source calls optimal up to logarithms. Kernel methods need of the order of $d^2$ examples for a quadratic target. For $0 < \gamma < 1/2$ the source conjectures that $dP$ examples are enough, up to logarithms, so that its bound would be too large by a factor $P^\gamma$ (Remark 4).
- For $\gamma > 1/2$ the student has a fixed width, and the probability of failure does not go to zero with the dimension.
