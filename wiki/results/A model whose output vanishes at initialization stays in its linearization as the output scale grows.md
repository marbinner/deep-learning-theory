---
type: result
summary: A model whose output is zero at initialization stays close to its linearization for a time of order one as the output scale grows, so training is lazy.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2019lazy]]"
locator: "Theorem 2.2"
assumes: ["[[Zero output at initialization]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
independent-of: [data, target, architecture]
about: ["[[Limitations of the kernel regime]]"]
models: ["[[Random features model]]"]
review: draft
---

Let a model compute a function of the parameters $w$ with values in a space of functions, and let its output be zero at the initialization. Scale the output by a factor $\alpha > 0$ and train the scaled model $\alpha g$ by [[gradient flow (definition)|gradient flow]] on the [[squared loss]] with a loss divided by $\alpha^2$. On any time horizon $T > 0$, the parameters of the scaled model stay within $O(1/\alpha)$ of $w_0$, the distance to the parameters of the linearized model is $O(1/\alpha^2)$, and the distance between the two outputs is $O(1/\alpha)$. Training the network is then training its linearization, and the limit $\alpha \to \infty$ is the kernel regime of [[Neural tangent kernel]].

```quote
Assume that $h(w_{0})=0$. Given a fixed time horizon $T>0$, it holds $\sup_{t\in[0,T]}\|w_{\alpha}(t)-w_{0}\|=O(1/\alpha)$,
[...]
$\displaystyle\sup_{t\in[0,T]}\|w_{\alpha}(t)-\bar{w}_{\alpha}(t)\|=O(1/\alpha^{2})$
[...]
$\displaystyle\sup_{t\in[0,T]}\|\alpha h(w_{\alpha}(t))-\alpha\bar{h}(\bar{w}_{\alpha}(t))\|=O(1/\alpha).$
[...]
For supervised machine learning problems, the bound on $\|w_{\alpha}(t)-\bar{w}_{\alpha}(t)\|$ implies that $\alpha h(w_{\alpha}(T))$ also generalizes like $\alpha\bar{h}(\bar{w}_{\alpha}(T))$ outside of the training set for large $\alpha$, see Appendix A.3.
```

> [!notation]
> - $g$ — the model: the function it computes from its parameters.
> - $\alpha$ — the scale by which the model output is multiplied.
> - $T$ — the time horizon on which the bound holds.
> - $F_\alpha$ — the training objective of the scaled model, the loss of $\alpha g$ divided by $\alpha^2$.

## Proof

In the source, Section 2.2 and Appendix B.1: the differential inequality that the gradient flow of $F_\alpha$ satisfies, integrated over $[0, T]$.

## Remarks

- The source states the theorem for a smooth model and loss, not only the squared loss; the squared loss is the case in which the bound is uniform in time and the constants can be tracked (Section 2.2).
- The source writes the model `h(w)`; this note writes $g$ for it because the wiki's [[Kernel methods need polynomially many samples in the degree of the target]] uses `h` for the radial function of a kernel, and the two are not the same symbol.
- The result says that the lazy regime is reached at large output scale, not that the large-scale model is a good one: [[Lazy training degrades the accuracy of convolutional networks]] reports what happens on CIFAR-10.
- The statement is about gradient flow on a fixed time horizon; the bound is uniform in $t$ only under the convexity assumptions of the source's Section 2.3.
