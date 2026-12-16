---
type: assumption
summary: "The labels have conditional mean equal to a target single neuron and sub-Gaussian residuals around it."
axis: target
source: "[[frei2020agnostic]]"
locator: "Section 4"
models: ["[[Learning a single neuron]]"]
review: draft
---

There is a target weight $v \in \mathbb{R}^d$ with $\lVert v \rVert \le 1$ and an activation $\varphi$ such that the labels satisfy

$$\mathbb{E}[y \mid x] = \varphi(v^\top x),$$

and the residual $\varphi(v^\top x) - y$ is $s$-sub-Gaussian conditional on $x$ for a constant $s > 0$. The noise may depend on the input.

```quote
In this section, we consider the teacher network setting, where the joint distribution of $(x,y)\sim\mathcal{D}$ is given by a target neuron $v$ (with $\left\|v\right\|_{2}\leq 1$) plus zero-mean $s$-sub-Gaussian noise,

$$y|x\sim\sigma(v^{\top}x)+\xi,\quad\mathbb{E}\xi|x=0.$$
[...]
We further note that we only assume that $\mathbb{E}[y|x]=\sigma(v^{\top}x)$, i.e., the noise is not assumed to be independent of the input $x$, and thus falls into the probabilistic concept learning model of Kearns and Schapire (1994).
```

> [!notation]
> - $v$ — the weight vector of the target single neuron, with norm at most one.
> - $s$ — the sub-Gaussian parameter of the residual around the target neuron.

## Remarks

- The source writes the activation as `σ` and the noise as `ξ`; this note writes $\varphi$ and states the residual directly.
- The source requires the target weight to satisfy $\lVert v \rVert \le 1$ and the noise to be zero-mean conditional on the input, which is the identity $\mathbb{E}[y \mid x] = \varphi(v^\top x)$ above.
