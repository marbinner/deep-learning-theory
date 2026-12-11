---
type: definition
kind: object
family: activation
formula: "\\max(0, W x + b) \\otimes (V x + c)"
smooth: no
monotone: no
bounded: no
positively-homogeneous: no
polynomial: no
gated: yes
summary: "The gated linear unit whose gate is the rectifier: the component-wise product of a rectified linear projection and a second linear projection."
axis: architecture
source: "[[shazeer2020glu]]"
locator: "Section 2, Eq. (5)"
variant-of: "[[GLU]]"
built-from: "[[ReLU]]"
review: draft
---

**The rectified gated linear unit** (ReGLU) is the [[GLU|gated linear unit]] whose gate is the [[ReLU|rectifier]]. For an input $x$, it applies two learned linear projections to $x$ and multiplies them component by component, the first of them rectified, so that it computes

$$\max(0, Wx + b) \otimes (Vx + c),$$

where $W$ and $V$ are the weight matrices of the two projections, $b$ and $c$ their bias vectors, and $\otimes$ is the component-wise product. In the feed-forward layer of a transformer the biases are left out and the product is passed through a third weight matrix $W_2$, so that the layer computes

$$W_2\,(\max(0, Wx) \otimes Vx) .$$

The source introduces ReGLU as one of several ways to replace the sigmoid of the gated linear unit by another activation, and tests it, with the other variants, in place of the rectified linear feed-forward layer of a T5 transformer.

```quote
We can also define GLU variants using other activation functions:

$$\begin{split}\textrm{ReGLU}(x,W,V,b,c)&=\textrm{max}(0,xW+b)\otimes(xV+c)\\
\textrm{GEGLU}(x,W,V,b,c)&=\textrm{GELU}(xW+b)\otimes(xV+c)\\
\textrm{SwiGLU}(x,W,V,b,c,\beta)&=\textrm{Swish}_{\beta}(xW+b)\otimes(xV+c)\\
\end{split}$$
```

> [!notation]
> - $V$ — the weight matrix of the second projection, in $\mathbb{R}^{m \times d}$.
> - $c$ — the bias vector of the second projection, in $\mathbb{R}^{m}$.
> - $W_2$ — the weight matrix of the output projection of the feed-forward layer, in $\mathbb{R}^{d \times m}$.

## Remarks

- The gate makes the unit quadratic in the input when the biases are zero: scaling $x$ by a positive number multiplies the product of the two projections by the square of that number, so the unit is not positively homogeneous. It is not monotone either: take a scalar input with $W=V=1$, $b=1$ and $c=-1$; then the product is zero below $x=-1$ and $x^2-1$, which is negative, just above it, so it falls as the input rises. It is unbounded above and not smooth, because the rectifier has a corner at zero.
- The source writes the input as a row vector and the two projections as `xW` and `xV`; this note writes the input as a column vector, so the matrices multiply it on the left, as in $Wx$.
- The source omits the biases in the feed-forward layer and reduces the hidden size by a factor of $2/3$, from 3072 to 2048 in its experiments, so that the three-matrix layer has the parameter count and the computation of the two-matrix layer it replaces (Sections 2 and 3.1). The definition of the unit above keeps the biases, as Eq. (5) of the source writes it.
