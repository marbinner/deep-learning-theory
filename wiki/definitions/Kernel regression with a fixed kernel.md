---
type: definition
kind: procedure
axis: algorithm
summary: A predictor that is a weighted sum of the kernel evaluated at the training inputs, with weights that may depend on the data, the labels and the target.
source: "[[allen2020backward]]"
locator: "Appendix H.1, Theorem H.1"
review: draft
---

**Kernel regression with a fixed kernel** predicts

$$\mathfrak{K}(x) = \sum_{i=1}^{n} K(x, x_i) \, v_i$$

from $n$ training inputs $x_1, \dots, x_n$ and their labels, where $K$ is a Mercer kernel on $\mathbb{R}^d$ fixed in advance and the weights $v_i \in \mathbb{R}$ may depend on the kernel, on the training inputs, on the labels and on the target's coefficients $\alpha_1, \dots, \alpha_L$. The kernel is not trained, and no feature is learned from the data.

```quote
For all kernel regression functions

$$\textstyle\mathfrak{K}(x)=\sum_{n\in[N]}K(x,x^{(n)})\cdot v_{n}$$

where weights $v_{i}\in\mathbb{R}$ can depend on $\alpha_{1},\cdots,\alpha_{L},x^{(1)},\dots,x^{(N)},K$ and the training labels $\{y^{(1)},\cdots,y^{(N)}\}$, it must suffer population risk
```

> [!notation]
> - $\mathfrak{K}$ — the predictor of kernel regression with a fixed kernel.
> - $v_i$ — the weight of training input $x_i$ in the predictor.
> - $\alpha_\ell$ — the coefficient of layer $\ell$ in the readout of the target network.

## Remarks

- The source writes the number of training inputs as `N`; this note writes it $n$, the wiki's symbol for the number of samples.
- Kernel ridge regression is the case in which the weights minimize the squared loss plus a ridge penalty; the definition here is the wider class of functions that the lower bound of [[allen2020backward]] covers.
