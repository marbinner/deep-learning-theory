---
type: definition
kind: object
family: activation
formula: "\\operatorname{Swish}_\\beta(u)\\otimes v"
smooth: yes
monotone: no
bounded: no
positively-homogeneous: no
polynomial: no
gated: yes
summary: "The gated linear unit whose gate is the Swish activation: the Swish of one linear projection of the input, multiplied entry by entry by a second linear projection."
axis: architecture
source: "[[shazeer2020glu]]"
locator: "Section 2, Eq. (5)"
variant-of: "[[GLU]]"
built-from: "[[SiLU]]"
review: draft
---

**The Swish-gated linear unit** (SwiGLU) is the gated activation that applies the Swish activation, with shape parameter $\beta$, to one linear projection of its input and multiplies the result, entry by entry, by a second linear projection:

$$\operatorname{SwiGLU}_\beta(u,v) = \operatorname{Swish}_\beta(u)\otimes v, \qquad \operatorname{Swish}_\beta(z) = z\,\varsigma(\beta z),$$

where $u$ and $v$ are the two linear projections of the input, with their biases, and $\varsigma(z) = 1/(1+\exp(-z))$ is the logistic function. It is the variant of the [[GLU]] whose gate is the Swish, in place of the sigmoid; at $\beta = 1$ that gate is the [[SiLU]]. In the feed-forward layer of a [[Transformers|transformer]] the paper sets $\beta = 1$ and omits the biases, and so computes the layer as the product of the Swish of one projection with the other, followed by an output projection; the layer has three weight matrices in place of the two of the ReLU feed-forward layer, and the paper reduces its hidden width by a factor of $2/3$ so that the number of parameters and the computation stay the same.

```quote
We can also define GLU variants using other activation functions:

$$\begin{split}\textrm{ReGLU}(x,W,V,b,c)&=\textrm{max}(0,xW+b)\otimes(xV+c)\\
\textrm{GEGLU}(x,W,V,b,c)&=\textrm{GELU}(xW+b)\otimes(xV+c)\\
\textrm{SwiGLU}(x,W,V,b,c,\beta)&=\textrm{Swish}_{\beta}(xW+b)\otimes(xV+c)\\
\end{split}$$
```

> [!notation]
> - $\operatorname{SwiGLU}_\beta$ — the Swish-gated linear unit: the map this note defines, with shape parameter $\beta$.
> - $\operatorname{Swish}_\beta$ — the Swish activation with shape parameter $\beta$, $\operatorname{Swish}_\beta(z) = z\,\varsigma(\beta z)$.
> - $\beta$ — the shape parameter of the Swish activation.
> - $u$ — the first linear projection of the input, with its bias: the one passed through the Swish.
> - $v$ — the second linear projection of the input, with its bias: the one that the Swish is multiplied by.
> - $z$ — the input to the Swish activation: the first of the two projections.
> - $\varsigma$ — the logistic function, $\varsigma(z) = 1/(1+\exp(-z))$.

## Remarks

- The source writes `W` and `V` for the two projections, `b` and `c` for their biases and `W_2` for the output projection, and it writes the Swish as `\textrm{Swish}_{\beta}(x)=x\sigma(\beta x)`. This note writes the two projections as $u$ and $v$, because $W$ and $b$ are the weight matrix and the bias of a layer in this wiki, and it writes the logistic function as $\varsigma$, because $\sigma$ is a standard deviation; it keeps the source's $\beta$.
- The properties in the box are read off the formula and are not claims of the source. The product of two smooth projections is infinitely differentiable. The Swish is not monotone: it decreases for sufficiently negative inputs before rising, so the unit is not monotone in $u$. Neither projection is bounded, so neither are the values of the unit. It is not a polynomial, and it is not positively homogeneous: scaling a projection by a positive number does not scale the Swish of that projection by the same number.
