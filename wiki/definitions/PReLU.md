---
type: definition
kind: object
family: activation
formula: "\\max(0, x) + a_i \\min(0, x)"
smooth: no
monotone: no
bounded: no
positively-homogeneous: yes
polynomial: no
gated: no
summary: "The parametric rectified linear unit, a rectifier whose slope on the negative half-line, $a_i$, is learned with the rest of the model."
axis: architecture
source: "[[he2015delving]]"
locator: "Section 2.1, Eq. (1)"
review: draft
---

The **parametric rectified linear unit** (PReLU), [[he2015delving]]'s generalization of the rectifier, acts on an input $x$ of one channel as

$$\varphi(x) = \max(0, x) + a_i \min(0, x),$$

where $a_i$ is the coefficient of the negative part, one learned parameter for each channel $i$, trained jointly with the rest of the network. It keeps the identity of the rectifier on positive inputs and scales the negative ones by $a_i$ instead of zeroing them. The source says the activation improves model fitting with nearly zero extra computational cost and little overfitting risk: the number of extra parameters is equal to the total number of channels, which it calls negligible against the total number of weights. The coefficient is trained by backpropagation like any other weight, initialized at $0.25$ throughout the source's paper, and updated without weight decay, which the source says would push $a_i$ towards zero and thus bias PReLU towards ReLU. On its 14-layer model on ImageNet the channel-wise coefficient reduced the top-1 error from 33.82% with ReLU to 32.64%, and the channel-shared version, which adds a single parameter per layer, reached 32.71%. Table 1 of the source lists the learned coefficients of its 14-layer model: every one lies in $(0, 1]$, the first conv layer is the largest (0.681 channel-shared and 0.596 channel-wise), and for the channel-wise version the deeper conv layers in general have smaller coefficients.

```quote
Formally, we consider an activation function defined as:

$$f(y_{i})=\begin{cases}y_{i},&\mbox{if }y_{i}>0\\
a_{i}y_{i},&\mbox{if }y_{i}\leq 0\end{cases}.$$ (1)

Here $y_{i}$ is the input of the nonlinear activation $f$ on the $i$th channel, and $a_{i}$ is a coefficient controlling the slope of the negative part. [...] Eqn.(1) is equivalent to $f(y_{i})=\max(0,y_{i})+a_{i}\min(0,y_{i})$.
```

> [!notation]
> - $a_i$ — the coefficient of the negative part of the parametric rectified linear unit: one learned parameter for each channel $i$, the subscript $i$ indexing the channel.

## Remarks

- With $a_i = 0$ the activation is the rectifier; with a small fixed value it is the leaky rectifier, which the source takes at $a_i = 0.01$ and attributes to Maas et al.; PReLU learns the coefficient instead of fixing it (Section 2.1).
- The source considers two ways of sharing the coefficient: one per channel, which adds as many parameters as the layer has channels, and one per layer, shared by all its channels, which adds a single parameter; on its 14-layer model the two perform comparably (Section 2.1, Table 2).
- The activation is positively homogeneous for every value of $a_i$. The source does not constrain the range of $a_i$, "so that the activation function may be non-monotonic" (Section 2.1): for a learned coefficient outside $[0, 1]$ the negative branch has a slope of the other sign, and the function is then non-monotone. The source reports learned coefficients rarely of magnitude larger than one in its experiments, and the learned coefficients of its 14-layer model in Table 1 all lie in $(0, 1]$.
- The initialization the source derives for rectifier networks changes for PReLU: with coefficient initialized at $a$, the variance condition becomes $\frac{1}{2}(1 + a^2) n_{\mathrm{in}} \operatorname{Var}(w) = 1$, the rectifier's for $a = 0$ and the linear case of [[Xavier initialization]] for $a = 1$ ([[Rectifier initialization]], Section 2.2, Eq. (15)).
