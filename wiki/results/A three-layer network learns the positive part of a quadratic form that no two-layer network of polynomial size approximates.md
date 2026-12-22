---
type: result
kind: theorem
summary: For one target, a three-layer network trained in two stages reaches an error that vanishes with the dimension from polynomially many samples, and a two-layer network needs a width or a weight that is super-polynomial to come as close.
rigor: proved
provenance: published
source: "[[nichani2023provable]]"
locator: "Theorem 4 and the remarks after it"
assumes: ["[[Inputs uniform on the sphere]]", "[[Target is the positive part of a balanced quadratic form]]", "[[Two-stage training of a three-layer network on a random first layer]]", "[[Polynomially bounded measurable activation]]", "[[Two-layer network (definition)]]", "[[Squared loss]]", "[[Dimension tending to infinity]]"]
quantity: ["[[Sample complexity of a task]]", "[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Role of depth in feature learning]]", "[[Depth separation]]", "[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the [[Inputs uniform on the sphere|inputs be uniform on the sphere]] of radius $\sqrt{d}$, let the [[Target is the positive part of a balanced quadratic form|target be the positive part of a balanced quadratic form]], and let all activations [[Polynomially bounded measurable activation|grow at most polynomially]]. The following holds for every large enough even $d$.

**Two layers.** Let $g$ be any [[Two-layer network (definition)|two-layer network]] of width $m$, written as a sum, $g(x) = \sum_{j=1}^m a_j\, \varphi(w_j^\top x + b_j)$ plus a constant, and let $\lVert \theta \rVert_\infty$ be the largest absolute value of its parameters. There are constants $C_1, C_2, C_3, c_3 > 0$ that depend on the activation only, such that for every $\varepsilon$ with $C_3\, d^{-2} \le \varepsilon \le c_3$

$$\mathbb{E}_x\bigl[(g(x) - f^\star(x))^2\bigr] \le \varepsilon \quad \Longrightarrow \quad \max\bigl(m, \lVert \theta \rVert_\infty\bigr) \ge C_1 \exp\bigl( C_2\, \varepsilon^{-1/2} \log(d\, \varepsilon) \bigr).$$

**Three layers.** Train a three-layer network of widths $m_1$ of the order of $d^{13/6}$ and $m_2$ of the order of $d^{2/3}$, up to logarithms, by [[Two-stage training of a three-layer network on a random first layer]] on $n$ samples for each stage. After a number of steps that is polynomial in $d$, $n$ and the widths, the trained network $f$ has

$$\mathbb{E}_x\bigl[(f(x) - f^\star(x))^2\bigr] \le C \left( \frac{d^4}{n} + \sqrt{\frac{d}{n}} + d^{-1/6} \right).$$

So with many more than $d^4$ samples the error of the three-layer network tends to zero as $d$ grows. A two-layer network with an error of the order of $d^{-1/6}$ has a width or a weight that is larger than every power of $d$.

> [!notation]
> - $g$ — a two-layer network with biases and a constant added to its output.
> - $a_j$ — the output weight of unit $j$ of the two-layer network.
> - $\varepsilon$ — the squared error of the two-layer network, averaged over the inputs.
> - $C_1$ — a constant that depends on the activation of the two-layer network.
> - $C_2$ — a constant that depends on the activation of the two-layer network.
> - $C_3$ — a constant that depends on the activation of the two-layer network.
> - $c_3$ — a constant that depends on the activation of the two-layer network.
> - $C$ — a constant that does not depend on $d$ or $n$.

```quote
such that for any $c_{3}\geq\epsilon\geq C_{3}d^{-2}$, any two layer neural network $N_{\theta}(x)$ of width $m$ and population $L^{2}$ error bound $\norm{N_\theta- f^*}_{L^{2}}^{2}\leq\epsilon$ must satisfy $\max(m,\norm{\theta}_{\infty})\geq C_{1}\exp\quantity(C_2 \epsilon^{-1/2}\log(d\epsilon))$. However, Algorithm 1 with $m_{1}=\tilde{\Theta}(d^{2/3}),m_{2}=\tilde{\Theta}(d^{13/6})$ outputs a predictor satisfying the population $L^{2}$ loss bound
```

## Proof

The source proves the theorem in Appendix G.

For two layers, split the input, in the coordinates of the quadratic form, into two halves. Given their lengths, the target is a function of the angle between the halves, and a unit of the network is a function of one projection of each. Such functions capture little of the part of the target that lies in high-degree spherical harmonics, unless there are very many of them or their values are very large. The positive part has enough weight in high degrees for this to give the bound.

For three layers, the single gradient step makes each unit of the second layer compute a multiple of one function: the target, averaged with the kernel of the random first layer. This average keeps the part of the target of degree two, which is close to the quadratic form $x^\top A x$ itself. The second stage then fits the positive part, a function of one variable, on top of it.

## Remarks

- **What is proved about training two layers.** The bound is about what a two-layer network with parameters of bounded size can represent. The source concludes in a remark that gradient descent with a stable step size on a two-layer network of polynomial width needs more than polynomially many steps, because some weight has to grow that large. It refers to another paper for the exact form of this argument.
- **How deep the training is.** The first layer is random and stays fixed, and the second takes one step. The source names the joint training of both as open (Section 6).
- **The number of samples.** For a smooth function of the quadratic form in place of the positive part, about $d^2$ samples are enough when the inner activation has no constant and no linear part (Corollary 1 of the source).
- The bound for three layers comes from a general theorem of the source that holds with high probability over the initialization and the samples (Theorem 1). The proof also uses a condition on the inner activation that the theorem does not repeat: its component of degree two in the expansion on the sphere is of the usual size (Assumption 8). The source says that ReLU satisfies it.
- The source writes the widths `m_2` and `m_1` for $m_1$ and $m_2$, and calls the two-layer network `N_θ`.
