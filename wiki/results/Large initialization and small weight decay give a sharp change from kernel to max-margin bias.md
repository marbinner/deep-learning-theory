---
type: result
summary: "Gradient flow on a homogeneous model from a large initialization with small weight decay classifies like a tangent-kernel machine until just before a critical time, and just after it comes close to a stationary point of the margin problem."
rigor: proved
kind: theorem
provenance: published
source: "[[lyu2023dichotomy]]"
locator: "Section 3.2, Assumptions 3.1 to 3.3, Theorems 3.4 and 3.5"
assumes: ["[[Homogeneous network]]", "[[Large output scale]]", "[[Zero output at initialization]]", "[[Exponential loss]]", "[[L2 regularization (definition)]]", "[[Binary labels in plus or minus one]]", "[[Gradient flow (definition)]]"]
uses: ["[[Neural tangent kernel (definition)]]", "[[Maximum-margin classifier]]", "[[Maximum-margin problem for homogeneous networks]]"]
about: ["[[Grokking]]"]
supports: ["[[Grokking arises when a network first fits in the lazy regime and leaves it late]]", "[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]"]
review: draft
---

Let $f(x; \theta)$ be [[Homogeneous network|homogeneous]] and twice continuously differentiable in $\theta$. Take [[Binary labels in plus or minus one|labels in plus or minus one]], and run [[Gradient flow (definition)|gradient flow]] on the average [[Exponential loss|exponential loss]] plus $\frac{\lambda}{2}\lVert\theta\rVert^2$. Start from $\theta_0 = \alpha v$, where $f(x; v) = 0$ for every $x$, and let $\lambda$ be of the order of a fixed negative power of $\alpha$. Suppose that a linear classifier separates the training data in the tangent features $\nabla_\theta f(x; v)$. Let $h^\star$ be the unit vector of largest margin on these features, and $\gamma$ its margin.

- **Kernel phase.** For every $c \in (0,1)$ and every $x$, at the time $t = \frac{1-c}{\lambda}\log\alpha$,
$$\frac{\gamma}{\log(\alpha^{c}/\lambda)}\, f(x;\theta_t) \to \nabla_\theta f(x; v)^\top h^\star \qquad \text{as } \alpha \to \infty .$$
- **Rich phase.** For every $c > 0$ and every sequence of scales $\alpha \to \infty$, there are times between $\frac{1}{\lambda}\log\alpha$ and $\frac{1+c}{\lambda}\log\alpha$ at which every limit point of $\theta_t / \lVert\theta_t\rVert$ has the direction of a KKT point, a point that meets the first-order conditions for an optimum, of the [[Maximum-margin problem for homogeneous networks|maximum-margin problem]] of the network.

```quote
By carefully analyzing the training dynamics, we rigorously prove that there is a sharp transition around $\frac{1}{\lambda}\log\alpha$. Before this point, gradient flow fits the training data perfectly while maintaining the parameter direction within a local region near the initial direction, which causes the classifier to behave like a kernel classifier based on Neural Tangent Kernel (NTK) [...] After the transition, however, the gradient flow escapes the local region and makes efforts to maximize the margin. [...] there exists a time sequence $\{t_{k}\}_{k\geq 1}$ such that $\frac{1}{\lambda}\log\alpha_{k}\leq t_{k}\leq T^{+}_{\mathrm{c}}(\alpha_{k})$ and every limit point of [...] is along the direction of a KKT point of (R1).
```

> [!notation]
> - $\alpha$ — the factor by which the fixed vector $v$ is scaled to give the initial parameters.
> - $v$ — a fixed vector of parameters at which the output is zero on every input.
> - $h^\star$ — the unit vector that separates the tangent features of the training data with the largest margin.
> - $\gamma$ — the margin of $h^\star$ on the tangent features of the training data.
> - $c$ — a constant that sets how far before or after the critical time the model is looked at.

## Proof

In Appendix C of the source. For the kernel phase (Appendix C.2), the parameters stay close to $\alpha \mathrm{e}^{-\lambda t} v$: weight decay shrinks their norm, and their direction hardly moves. Homogeneity and a Taylor expansion around $v$ then make the output nearly linear in the small change of direction, with a large factor in front that lets this small change fit the data. The factor stops being large at the critical time.

For the rich phase (Appendix C.3), the loss reached at the end of the kernel phase and the decay of the norm bound the integral of the squared gradient over the window. So there is a time in the window at which the gradient is small, and a small gradient of the regularized loss gives the KKT conditions approximately.

## Remarks

- For the squared loss the source proves the same pair of statements (Section 3.3, Theorems 3.9 and 3.10). The tangent features of the training data have to be linearly independent. In the first phase the output tends to that of the linear predictor of smallest norm that fits the labels on the tangent features, and in the second the limit points are KKT points of the problem of fitting the labels with the smallest parameter norm.
- The result is about which predictor the flow follows, not about the test error. It gives grokking where the first predictor generalizes badly and the second well. The source also shows a case in which the order is reversed and the test accuracy falls late (Section 3.2.3).
- The rich phase is the existence of suitable times. The theorem does not say that the parameters stay near a KKT point afterwards, and a KKT point need not be a global solution.
- It supports [[Grokking arises when a network first fits in the lazy regime and leaves it late]] with a limit: the norm of the weights changes much during the kernel phase, and only their direction stays put. The source points this out as the difference from the usual analysis with a tangent kernel.
- It supports [[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]] in one half: the critical time is set by the decay of the norm at the rate of the weight decay, while the training data are already fitted. In the other half it differs from that account, because the predictor changes sharply near the critical time and not little by little during the decay.
- ReLU networks are outside the theorem, because it asks for two continuous derivatives in the parameters.
