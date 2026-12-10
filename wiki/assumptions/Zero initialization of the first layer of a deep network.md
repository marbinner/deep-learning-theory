---
type: assumption
summary: Training starts with the weight matrix of the first layer equal to the zero matrix.
axis: initialization
source: "[[radhakrishnan2022mechanism]]"
locator: "Proposition 1"
review: draft
---

The weight matrix of the first layer of the network starts at the zero matrix, before any step of training. The layers above it may be initialized as the statement requires.

```quote
Let $f(z)=g(Bz)$ with $f:\mathbb{R}^{d}\to\mathbb{R}$ and $g:\mathbb{R}^{k}\to\mathbb{R}$. Given one training sample $(x,y)$, suppose that $f$ is trained to minimize $\frac{1}{2}(y-f(x))^{2}$ using gradient descent. Let $B^{(\ell)}$ denote $B$ after $\ell$ steps of gradient descent. If $B^{(0)}=\mathbf{0}$ and $f_{t}(z):=g(B^{(t)}z)$, then for all time steps $t$:
```

## Remarks

- The source proves its statements for functions of the form $f(x) = \chi(\Omega x)$ with $\Omega$ the only trainable matrix, which covers any network whose first layer is fully connected and the only trained layer; the zero initialization is of that matrix, the first layer. The source writes this matrix with a capital B, its argument with a z and the inner function with a lowercase g.

> [!notation]
> - $\chi$ — the fixed differentiable function of the inner variable in the source's form $f(x) = \chi(\Omega x)$: for a network the layers above the first. The source writes it with a lowercase g.
- Zero initialization is what makes the first gradient step exact: with the first layer at zero, every training example contributes the same gradient direction, so the first step's outer product of gradients is proportional to the weight Gram matrix (see [[The first gradient step from zero weights makes the gradient outer product proportional to the weight Gram matrix]]). With a non-zero initialization the source notes that the Gram matrix keeps a term of the initialization that disrupts the proportionality.
- This is the initialization of [[Zero initialization]] restricted to the first layer of a network; the wiki's general zero-initialization note is about all trainable parameters.