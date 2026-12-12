---
type: result
summary: On the neural quadratic model of a two-layer ReLU network trained by full-batch gradient descent on one training example, the loss rises to order m over log m then falls, for learning rates between two and four over the initial curvature.
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2024quadratic]]"
locator: "Theorem 1"
assumes: ["[[Neural quadratic model (definition)]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Width much larger than the data]]", "[[Learning rate above the initial stability threshold]]"]
independent-of: ["data", "target", "initialization"]
about: ["[[Catapult phase]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Train the [[Neural quadratic model (definition)|neural quadratic model]] of a two-layer fully connected ReLU network of width $m$ with the [[Squared loss|squared loss]] on a single training example $(x, y)$ by full-batch [[Gradient descent (definition)|gradient descent]] at fixed step size $\eta$, with the input and label bounded, $\lVert x\rVert = O(1)$ and $|y| = O(1)$, and the width much larger than the data, $m \gg \max\{d, n\}$ ([[Width much larger than the data]]). Let $\lambda_0$ be the tangent kernel at initialization and let the learning rate be super-critical, $\eta \in \left[\frac{2+\varepsilon}{\lambda_0}, \frac{4-\varepsilon}{\lambda_0}\right]$ with $\varepsilon = \Theta(\log m / \sqrt{m})$ ([[Learning rate above the initial stability threshold]]). Then the [[Catapult mechanism|catapult]] happens: with high probability over the random initialization, the loss increases to the order $\Omega\!\left(\frac{m(\eta\lambda_0-2)^2}{\log m}\right)$ and then decreases to $O(1)$.

> [!notation]
> - $\lambda_0$ — the tangent kernel of the model at initialization, a scalar for a single training example.
> - $\varepsilon$ — the width-dependent margin by which the learning rate stays away from the two ends of the band.

```quote
#### Theorem 1 (Catapult dynamics on a single training example) .
Consider training the NQM Eq. (10) with squared loss on a single training example by GD. With a super-critical learning rate $\eta\in\left[\frac{2+\epsilon}{\lambda_{0}},\frac{4-\epsilon}{\lambda_{0}}\right]$ where $\epsilon=\Theta\left(\frac{\log m}{\sqrt{m}}\right)$, the catapult happens: with high probability over random initialization, the loss increases to the order of $\Omega\left(\frac{m(\eta\lambda_{0}-2)^{2}}{\log m}\right)$ then decreases to $O(1)$.
```

## Proof

In the source, Section 3.1. The dynamics of the model's output $f_{\mathrm{quad}}(t)$ and its tangent kernel $\lambda(t)$ reduce, under the change of variables of the source, to two equations in non-negative auxiliary quantities that the source tracks through an increasing phase and a decreasing phase; the full equations are in the source's Eqs. (13) and (14).

## Remarks

- The source states the result for the neural quadratic model of a two-layer fully connected ReLU network, with the dynamics equations (11) and (12) derived in its Appendix B.1; the two-layer linear network of [[lewkowycz2020large]] is the special case with the linear feature term zero ([[The curvature of the one-sample linear network falls during the catapult phase]] states that model directly).
- The margin $\varepsilon$ vanishes with the width, so the band of learning rates is $\left[\frac{2}{\lambda_0}, \frac{4}{\lambda_0}\right]$ up to $O(\log m/\sqrt{m})$; the source's $\eta_{\max} = 4/\lambda_0$ is the same maximum as the linear network's.
- The peak height $\Omega\!\left(m(\eta\lambda_0-2)^2/\log m\right)$ grows with the width: the source notes that the length of the optimization path grows with $m$, since otherwise the path would stay in a ball in which the network is approximated by its linearization, whose dynamics diverge.
- The result says nothing about the generalization of the trained model; the source reports that separately, empirically, in its Section 4.
- The source states the initialization in its Section 3: the first-layer weights are drawn from $\mathcal{N}(0, I_d)$ and the second-layer weights from $\operatorname{Unif}\{-1, 1\}$ independently; with high probability over it, $|\lambda_0| = \Theta(1)$ and the output at initialization is $O(1)$.