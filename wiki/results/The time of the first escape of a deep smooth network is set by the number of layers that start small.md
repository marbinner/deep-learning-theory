---
type: result
summary: "In a deep network with a smooth activation, the time to leave the saddle at the origin is of order one, a logarithm or a power of the inverse initialization scale, as one, two or more layers start small."
rigor: proved
kind: theorem
provenance: published
source: "[[rawal2026theory]]"
locator: "Theorem 4.2 with Corollaries 4.3 and 4.4"
assumes: ["[[Deep scalar network whose activation is linear plus a higher power near zero]]", "[[Centred inputs whose linear images have comparable moments]]", "[[A label with a nonzero correlation with the input and a controlled remainder]]", "[[The first layers start small and pass on the signal, and the other layers start at order one]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Fixed finite width]]"]
uses: ["[[Population risk]]"]
about: ["[[Saddle-to-saddle dynamics]]", "[[Escape from successive saddles]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Train a [[Deep scalar network whose activation is linear plus a higher power near zero|deep network with one output and a smooth activation]] of depth $L$ by [[Gradient flow (definition)|gradient flow]] on the population loss $\frac12 \mathbb{E}(f(x;\theta) - y)^2$. The [[Centred inputs whose linear images have comparable moments|inputs are centred with comparable moments]], and [[A label with a nonzero correlation with the input and a controlled remainder|the label is correlated with the input]], with

$$\Gamma = \lVert \mathbb{E}[y x] \rVert > 0 .$$

The first $r$ layers [[The first layers start small and pass on the signal, and the other layers start at order one|start at a small scale]] $\alpha$, and the others at order one.

The network has escaped when its small layers pass the signal on at a fixed strength. That is the first time $\tau$ at which $\lVert W^{(r)} \cdots W^{(1)} q_0 \rVert = \delta^r$, for a threshold $\delta$ that is small enough for the problem and does not depend on $\alpha$. Then, as $\alpha \to 0$ with everything else fixed,

$$\tau \asymp \frac{1}{\Gamma} \times \begin{cases} 1 & \text{if } r = 1, \\ \log(1/\alpha) & \text{if } r = 2, \\ \alpha^{-(r-2)} & \text{if } r \ge 3 . \end{cases}$$

Until then the factors by which the $r$ small layers pass the signal on stay comparable. The total depth, the width and the activation enter through constants only, and so does the covariance beyond its part in $\Gamma$. The factor $1/\Gamma$ holds uniformly over a family of problems with one architecture and common bounds on the other constants.

The theorem covers the time from the start to the first escape, $0 \le t \le \tau$, and nothing after it.

```quote
Let $r\geq 1$. Under Assumptions 2.1 and 4.1, fix an admissible small-signal radius $m_{0}$ and escape threshold $\vartheta$ as above. Then the escape occurs before $\tau_{m_{0}}$, [...] Here $\Gamma$ and the remaining problem parameters are fixed as $\varepsilon\to 0$; uniform comparison across problems with different signal strengths requires the common admissibility bounds stated below.
```

> [!notation]
> - $\Gamma$ — the length of the vector of correlations between the label and the input.
> - $\tau$ — the time of the first escape.
> - $\delta$ — the threshold of the escape, a small constant.

## Proof

In the source, Section 4.4. Near the origin the network is linear up to small terms, and the gradient of every layer has rank one to leading order. The layers that start small stay balanced up to the drift of [[The norms of successive layers of a smooth network drift apart by the homogeneity defect of its activation]]. What is left is an equation for one number, the common factor by which each small layer passes on the signal. It starts at $\alpha$ and grows at a rate of order $\Gamma$ times its power $r - 1$.

## Remarks

- For $r = L$ these are the orders of [[Gradient flow escapes the origin of a deep linear network along a rank-one path]]: the logarithm for depth two and a power of the inverse scale beyond. The theorem carries them over to smooth nonlinear networks and shows that the layers that start small count, and not all of them.
- The time is that of gradient flow. For steps of a finite size the source has experiments and no theorem: on MNIST and CIFAR-10 its prediction also holds for gradient descent on the full batch and for minibatch SGD (Appendix A.3, Figure 5).
- The source states the theorem for a teacher that is a sum of ridge functions, and extends it in Corollary 4.4 to any label with a nonzero correlation. The form above is the general one. The corollary also covers the average over a finite centred sample.
- The source writes `\varepsilon` for the scale of the small layers, `\vartheta` for the threshold, `X` for the common growth factor and `\alpha` for the slope of the activation at zero.
