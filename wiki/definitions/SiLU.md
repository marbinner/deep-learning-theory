---
type: definition
kind: object
family: activation
formula: "x\\,\\operatorname{sigm}(x)"
smooth: yes
monotone: no
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
aliases: [Swish, Sigmoid-weighted linear unit, Sigmoid linear unit]
summary: "The sigmoid-weighted linear unit, the activation that multiplies its input by the logistic sigmoid of the input; at unit scale the same function is called Swish."
axis: architecture
source: "[[elfwing2017sigmoid]]"
locator: "Section 2.2, Equation 9"
review: draft
---

**The sigmoid-weighted linear unit** (SiLU) is the activation function

$$\varphi(x) = x\,\operatorname{sigm}(x),$$

where $\operatorname{sigm}$ is the logistic sigmoid, $\operatorname{sigm}(x) = 1/(1+\mathrm{e}^{-x})$. It multiplies its input by a number between zero and one that increases with the input, so for inputs of large magnitude it is approximately the rectifier: approximately zero for large negative inputs and approximately the input itself for large positive ones. Unlike the rectifier it is not monotonically increasing, but has a global minimum of approximately $-0.28$ at an input of approximately $-1.28$, so it is bounded below and unbounded above. The function that [[ramachandran2017searching]] calls Swish is the input multiplied by the sigmoid of a scaled input; at a scale of one it is this function.

```quote
In this study, motivated by the high performance of the EE-RBM in both the classification (Elfwing et al.,, 2015) and the reinforcement learning (Elfwing et al.,, 2016) domains, we propose the SiLU as an activation function for neural network function approximation in reinforcement learning. The activation $a_{k}$ of a SiLU $k$ for an input vector $\mathbf{s}$ is computed by the sigmoid function multiplied by its input:

$$a_{k}(\mathbf{s})=z_{k}\sigma(z_{k}).$$
```

> [!notation]
> - $\operatorname{sigm}$ — the logistic sigmoid function, $\operatorname{sigm}(x) = 1/(1+\mathrm{e}^{-x})$.

## Remarks

- The source writes the activation as `z_k\sigma(z_k)`, where `\sigma` is the logistic sigmoid and `z_k` is the input to unit $k$. The wiki writes the logistic sigmoid as $\operatorname{sigm}$, because $\sigma$ is a standard deviation (see [[Notation]]); the input to the activation is $x$.
- The entry is the function at unit scale, which is how the source defines it. [[ramachandran2017searching]] states that for a scale of one Swish is equivalent to the unit that [[elfwing2017sigmoid]] proposed, and that as the scale grows the sigmoid approaches a step and the function becomes like the rectifier.
- The same function is the Sigmoid Linear Unit of [[hendrycks2016gaussian]], obtained there by using the logistic distribution function in place of the standard normal one in the [[GELU]], whose appendix records that the paper introduced and coined that name.
- `gated` is `no` in the sense of the catalogue: the function multiplies the input by a nonlinearity of that same input, not by a second linear projection of it as the GLU variants do.