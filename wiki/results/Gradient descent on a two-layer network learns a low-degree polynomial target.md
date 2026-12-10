---
type: result
summary: Gradient descent on a two-layer ReLU network learns the principal subspace of a low-degree polynomial target that depends on few directions, with a sample size far below the degree-dependent bound for kernel methods.
rigor: proved
kind: theorem
provenance: published
source: "[[damian2022neural]]"
locator: "Theorem 1"
models: ["[[Two-layer network]]"]
assumes: ["[[Low-degree polynomial target on a low-dimensional subspace]]", "[[Symmetric initialization of a two-layer network]]", "[[Isotropic Gaussian covariates]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the inputs be isotropic Gaussian, $x \sim \mathcal{N}(0, I_d)$, and let the target $f^\star$ be a polynomial of degree $p_1$ that depends on the input only through $r$ relevant directions, with the expected Hessian of rank $r$ and normalized condition number $\kappa$. Train a two-layer ReLU network of width $m$ by the two-step algorithm — one large gradient step on the first layer, then gradient descent on the output layer — on $n \ge \tilde{\Omega}(d^2 \kappa^2 r)$ samples, with $d \ge \tilde{\Omega}(\kappa r^{3/2})$. Then for a suitable penalty and step size, the excess population loss of the final iterate is at most

$$\tilde{O}\!\left(\sqrt{\frac{d\, r^{p_1} \kappa^{2p_1}}{n}} + \sqrt{\frac{r^{p_1} \kappa^{2p_1}}{m}} + \frac{1}{n^{1/4}}\right)$$

with probability at least $0.99$. Because $f^\star$ may have arbitrarily high degree $p_1$, the sample size $n \gtrsim d r^{p_1} + d^2 r$ is far below the $d^{p_1}$ that the kernel regime needs for such targets, a bound the source attributes to the work it cites ([26] and [54] in its numbering), and the network need only be of width $m \gtrsim r^{p_1}$.

```quote
Consider the data model, network and loss per Section 2 and train the network via Algorithm 1 [...] Furthermore, assume $n\geq\tilde{\Omega}(d^{2}\kappa^{2}r)$ and $d\geq\tilde{\Omega}(\kappa r^{3/2})$. Then, there exists $\lambda$ such that if $\eta$ is sufficiently small, $T=\tilde{\Theta}(\eta^{-1}\lambda^{-1})$ and $\theta^{(T)}$ denotes the final iterate of Algorithm 1, we have that the excess population loss in $L^{1}(\mathcal{D})$ is bounded with probability at least $0.99$ by [...] $\E_{x,y}\absolutevalue{f_{\theta^{(T)}}(x) - y}-\varsigma\leq\tilde{O}\quantity(\sqrt{\frac{d r^p \kappa^{2p}}{n}} + \sqrt{\frac{r^p \kappa^{2p}}{m}} + \frac{1}{n^{1/4}}).$
```

> [!notation]
> - $p_1$ — the degree of the target polynomial. Here $p_1$ is a degree, not the number of parameters.
> - $r$ — the number of relevant directions of the target.
> - $\kappa$ — the normalized condition number of the expected Hessian of the target.
> - $S^\star$ — the principal subspace of the target, the span of its $r$ relevant directions.
> - $\varsigma$ — the noise level of the labels, subtracted from the loss.
> - $T$ — the number of gradient-descent steps on the output layer.

## Proof

The proof is Sections 5 and 6 of the source. The first step aligns the first-layer weights with the principal subspace $S^\star$; a resampling argument then fits the output layer as a one-dimensional random feature model in the recovered direction, which is why the width need only be $m \gtrsim r^{p_1}$.

## Remarks

- The sample size is driven by learning from a degree-$2$ Hermite polynomial; the paper's lower bound for such functions rules out only $n \le d$, so the gap between the $d^2$ upper bound and the $d$ lower bound is open.
- The paper also proves a transfer result (Theorem 3): after pretraining on one polynomial target, refitting the output layer on a second learns it with $d^2 r + r^{p_1}$ samples, dropping a factor of $d$ from the second term.
- The source writes the degree as `p` and the network's output weight as `a`; this note renames the degree to $p_1$ because the wiki reserves $p$ for the number of parameters, and uses the wiki's $m$ for the width.