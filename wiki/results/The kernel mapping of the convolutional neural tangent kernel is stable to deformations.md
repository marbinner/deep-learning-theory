---
type: result
kind: proposition
summary: The kernel mapping of the convolutional neural tangent kernel changes by a bounded amount under a deformation of the input, with the bound growing as the square root of the deformation.
rigor: proved
provenance: published
source: "[[bietti2019inductive]]"
locator: "Proposition 12"
assumes: ["[[Continuous square-integrable signals]]", "[[Convolutional NTK parameterization]]", "[[Infinitely many channels]]"]
uses: ["[[Convolutional neural tangent kernel]]"]
independent-of: [target, objective, algorithm]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $x$ be a [[Continuous square-integrable signals|continuous square-integrable signal]] on $\mathbb{R}^d$, not a discrete image of finite size. Let $\Phi$ be the kernel mapping of the [[Convolutional neural tangent kernel|convolutional neural tangent kernel]] of a convolutional network with the rectified linear unit, linear pooling by normalized Gaussian filters and an anti-aliasing filter at the input, in the limit of [[infinitely many channels]] with the [[Convolutional NTK parameterization|initialization of the source]]. Let every offset of the patch that layer $l$ reads be at most $\beta s_{l-1}$ in norm, where $\beta$ is a constant and $s_{l-1}$ the scale of the pooling of the layer before it. Let $\tau$ be a continuously differentiable diffeomorphism of the input space with $\lVert \nabla\tau \rVert_\infty \le 1/2$, and let $x_\tau$ be the signal $x$ acted on by it, $x_\tau(u) = x(u - \tau(u))$. Then

$$\lVert \Phi(x_\tau) - \Phi(x) \rVert \le \Bigl( \delta(\beta)^{1/2} \delta_1 L^{7/4} \lVert \nabla\tau \rVert_\infty^{1/2} + \delta(\beta)\, \delta_2 L^2 \lVert \nabla\tau \rVert_\infty + \sqrt{L+1}\, \frac{\delta_3}{s_L} \lVert \tau \rVert_\infty \Bigr) \lVert x \rVert,$$

where $\delta_1$, $\delta_2$ and $\delta_3$ depend only on the input dimension and $\delta(\beta)$ also on $\beta$.

```quote
Let $\Phi_{n}(x)=\Phi(A^{0}x)$, and assume $\|\nabla\tau\|_{\infty}\leq 1/2$. We have the following stability bound: [...] where $C,C^{\prime},C^{\prime\prime}$ are constants depending only on $d$, and $C(\beta)$ also depends on $\beta$ defined in (13).
```

> [!notation]
> - $\Phi$ — the kernel mapping of the convolutional neural tangent kernel: the feature map of its reproducing kernel Hilbert space, with $\Theta(x, x') = \langle \Phi(x), \Phi(x') \rangle$.
> - $\tau$ — a continuously differentiable diffeomorphism of the input space: the deformation of the signal.
> - $\beta$ — the constant that bounds the size of a patch by the scale of the pooling before it.
> - $s_l$ — the scale of the pooling filter of layer $l$; $s_L$ is the scale of the last pooling.
> - $\delta_1$, $\delta_2$, $\delta_3$ — constants that depend only on the input dimension.
> - $\delta(\beta)$ — a constant that depends on the input dimension and on $\beta$.

## Proof

In the source, Appendix B. The kernel mapping is built from the patch operators and the pooling operators, and the proof bounds the change of each of them under the deformation: the pooling operator is non-expansive, the patch operator preserves the norm, and the pointwise operator that combines the kernel mappings of the activation and of its derivative is Hölder rather than Lipschitz, with the square-root term coming from the arc-cosine kernel of degree zero (Lemma 10). Composing the bounds over the $L$ layers gives the statement.

## Remarks

- The bound has two parts. The term in $\lVert \tau \rVert_\infty$ controls translation invariance, and it falls as the scale $s_L$ of the last pooling grows; the terms in $\lVert \nabla\tau \rVert_\infty$ control the stability to a deformation, and the first of them grows as the square root of the deformation size, which is weaker than the linear growth of the kernel with the earlier layers fixed.
- The source states the result for continuous signals in $L^2(\mathbb{R}^d)$, not for a discrete image of finite size, and with an anti-aliasing filter at the input; both are part of the setting of the statement.
- The bound grows with the depth $L$, and the source says that its dependence on the depth is poorer than that of the kernel with all layers but the last fixed (Section 4). It reports numerically that the kernel mapping of the convolutional neural tangent kernel moves faster under small deformations than the kernel mapping of that convolutional kernel network (Figure 1).
- The source writes the depth as `n`, the number of feature maps as `m_k`, the pooling scale of the last layer as `\sigma_n`, the action of the deformation as `L_{\tau}` and the constants as `C`, `C^{\prime}`, `C^{\prime\prime}` and `C(\beta)`; this note translates the depth to $L$, the pooling scale to $s_L$ and the action to $x_\tau$, renames the constants $\delta_1$, $\delta_2$, $\delta_3$ and $\delta(\beta)$, and keeps `m_k`, because $n$ is the number of samples and $\sigma$ a standard deviation in this wiki.
