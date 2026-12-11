---
type: definition
kind: object
family: activation
summary: "The gated linear unit whose gate is the Gaussian error linear unit: one linear projection of the input multiplied entry by entry by the GELU of a second projection."
axis: architecture
source: "[[shazeer2020glu]]"
locator: "Eq. (5)"
formula: "\\operatorname{GELU}(Ux)\\otimes Vx"
smooth: yes
monotone: no
bounded: no
positively-homogeneous: no
polynomial: no
gated: yes
variant-of: "[[GLU]]"
built-from: "[[GELU]]"
review: draft
---

**The gated linear unit with the Gaussian error linear unit as its gate** (GeGLU, written `GEGLU` in the source) is the activation that takes two linear projections of the input and multiplies them entry by entry, after passing the first through the [[GELU|Gaussian error linear unit]]:

$$\varphi(x) = \operatorname{GELU}(Ux) \otimes Vx,$$

where $x$ is the input, $U$ and $V$ are the weight matrices of the two projections, each in $\mathbb{R}^{m \times d}$, $\operatorname{GELU}$ is the Gaussian error linear unit, and $\otimes$ is the component-wise product of two vectors. A feed-forward layer that uses it in place of the first linear transformation and the activation, as the source does in the transformer, has three weight matrices instead of two, and the source reduces the hidden width by a factor of two thirds so that the parameter and operation counts stay those of the two-matrix layer.

```quote
We can also define GLU variants using other activation functions:

$$\begin{split}\textrm{ReGLU}(x,W,V,b,c)&=\textrm{max}(0,xW+b)\otimes(xV+c)\\
\textrm{GEGLU}(x,W,V,b,c)&=\textrm{GELU}(xW+b)\otimes(xV+c)\\
\textrm{SwiGLU}(x,W,V,b,c,\beta)&=\textrm{Swish}_{\beta}(xW+b)\otimes(xV+c)\\
\end{split}$$
```

> [!notation]
> - $U$ — the weight matrix of the gate projection of the gated unit, in $\mathbb{R}^{m \times d}$.
> - $V$ — the weight matrix of the value projection of the gated unit, in $\mathbb{R}^{m \times d}$.
> - $\operatorname{GELU}$ — the Gaussian error linear unit.

## Remarks

- The source defines the unit with a bias on each projection, `GEGLU(x,W,V,b,c) = GELU(xW+b)⊗(xV+c)`, in its Eq. (5), and omits both in the feed-forward layer of its Eq. (6), which is `FFN_GEGLU(x,W,V,W_2) = (GELU(xW)⊗xV)W_2`. The formula above is the bias-free one.
- The function is smooth, because the Gaussian error linear unit is and the projections are linear. It is neither monotone nor bounded, and it is not positively homogeneous: the gate takes both signs and is not monotone, and scaling the input by a positive number does not scale the output by the same number, because the gate does not scale with its argument.
- The same construction with the sigmoid in place of the Gaussian error linear unit is the [[GLU]], and with the rectifier or the Swish function it gives [[ReGLU]] and [[SwiGLU]], which the source defines beside it. The source tests all of the variants as the feed-forward layer of a T5 encoder-decoder transformer.
- The source writes the input as a row vector, so that the two projections are `xW` and `xV` with `W` and `V` the weight matrices; this note writes the input as a column, as the wiki does, so that they are $Ux$ and $Vx$, and it writes the gate matrix as $U$ because $W^{(l)}$ is the weight matrix of layer $l$ in this wiki.
