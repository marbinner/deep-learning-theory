---
type: result
summary: After one step of gradient descent from zero weights on one training sample, the gradient outer product of the network equals the Gram matrix of the weight matrix up to a constant, and on n samples it is proportional to it.
rigor: proved
kind: proposition
provenance: published
source: "[[radhakrishnan2022mechanism]]"
locator: "Propositions 1 and 2"
assumes: ["[[Zero initialization of the first layer of a deep network]]", "[[Gradient descent (definition)]]", "[[Bias-free fully connected ReLU network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Average gradient outer product]]"]
independent-of: ["data", "target", "objective", "regime"]
supports: ["[[Neural feature ansatz]]"]
review: draft
---

Let the predictor be $f(x) = \chi(\Omega x)$, with $\chi$ a fixed differentiable function and $\Omega$ the only trainable matrix, trained by gradient descent on the half-squared loss. Then the result is in two parts, one sample and many.

- **One sample.** If $\Omega$ starts at zero and the predictor is trained on the single sample $(x, y)$, then for every step $t$ of gradient descent, the gradient outer product of the predictor at $z$ is proportional to the Gram matrix of the weights at that step:
$$\nabla f_{t}(z)\, \nabla f_{t}(z)^\top \propto {\Omega^{(t)}}^\top \Omega^{(t)}.$$

> [!notation]
> - $z$ — the input at which the gradient outer product of the predictor is evaluated in the statement of Proposition 1; it is arbitrary.
> - $\chi$ — the fixed differentiable function of the inner variable in the source's form $f(x) = \chi(\Omega x)$: for a network the layers above the first. The source writes it with a lowercase g.
- **Many samples.** If $\chi(0) = 0$ and $\nabla\chi(0) \neq 0$, and the predictor is trained on $n$ samples, then after the first step the gradient outer product is proportional to the Gram matrix of the weights:
$$\nabla f_{1}(z)\, \nabla f_{1}(z)^\top \propto {\Omega^{(1)}}^\top \Omega^{(1)}.$$

The proportionality factors are scalars that depend on the point $z$ and on the gradient of $\chi$ there (in the source's proofs, Appendix A: a quadratic form in the gradient of $\chi$ at the relevant point); the statement is about the matrices, not the factors.

```quote
Let $f(z)=g(Bz)$ with $f:\mathbb{R}^{d}\to\mathbb{R}$ and $g:\mathbb{R}^{k}\to\mathbb{R}$. Given one training sample $(x,y)$, suppose that $f$ is trained to minimize $\frac{1}{2}(y-f(x))^{2}$ using gradient descent. [...] If $B^{(0)}=\mathbf{0}$ and $f_{t}(z):=g(B^{(t)}z)$, then for all time steps $t$: $\displaystyle\nabla f_{t}(z)\nabla f_{t}(z)^{T}\propto{B^{(t)}}^{T}B^{(t)}~.$ [...] Let $f(z)=g(Bz)$ with $f:\mathbb{R}^{d}\to\mathbb{R}$ and $g:\mathbb{R}^{k}\to\mathbb{R}$. Assume $g(0)=0$ and $\nabla g(0)\neq\mathbf{0}$. Given $n$ training samples $\{(x_{i},y_{i})\}_{i=1}^{n}$, suppose that $f$ is trained to minimize $\frac{1}{2}\sum_{i=1}^{n}(y_{i}-f(x_{i}))^{2}$ using gradient descent. If $B^{(0)}=\mathbf{0}$ and $f_{1}(z):=g(B^{(1)}z)$, then $\displaystyle\nabla f_{1}(z)\nabla f_{1}(z)^{T}\propto{B^{(1)}}^{T}B^{(1)}~.$
```

## Remarks

- The proof is one line: from zero weights, the first gradient step is $\Omega^{(1)} = \eta \sum_i y_i x_i^\top$ times a fixed vector, the gradient of $\chi$ at zero, so the weight matrix is a rank-one matrix times fixed vectors and its Gram matrix is the same matrix as the gradient outer product up to a constant. The difficulty in extending the result beyond one step is that the gradients $\nabla\chi(\Omega x_i)$ are no longer equal across samples after the first step.
- This is the first of the provable cases of [[Neural feature ansatz]] in the source's Table 1: exact proportionality, for any number of samples after one step, from zero initialization.
- The result says the gradient outer product tracks the weight Gram matrix exactly during this first step; what happens after more steps, on finite networks, is what [[The neural feature ansatz holds for a deep ReLU network with a fixed first layer and infinite later widths]] and the empirical correlations of [[radhakrishnan2022mechanism]] address.