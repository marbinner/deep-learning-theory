---
type: definition
kind: procedure
summary: Layer-wise training that reuses each fresh batch in two consecutive normalized first-layer SGD steps, then fits the second layer by ridge regression.
axis: algorithm
source: "[[lee2024neural]]"
locator: "Section 3.1 and Algorithm 1"
review: draft
---

The network is a [[Two-layer network (definition)|two-layer network]] with width $m$, first-layer weights $w_j$, output weights $a_j$ and biases $b_j$. Its first layer is trained in two phases.

In Phase I, for $t = 0, \dots, T_1 - 1$, when $t$ is even a fresh independent example $(x,y)$ is drawn from the data distribution, and this same example is used at $t$ and at the following odd step. At each step the hidden weight is first interpolated toward its value two steps earlier, $w_j \gets w_j - \xi_j^t (w_j - w_j^{t-2})$ for $t>0$, normalized on the unit sphere, and then updated by one projected SGD step with step size $\eta^t$ on the squared loss $(f(x;\theta)-y)^2$. The biases are drawn independently uniformly on $[-C_b, C_b]$. In Phase II, $T_2$ fresh examples are drawn and the output weights are chosen by ridge regression on the squared loss with penalty $\lambda \lVert a \rVert^2$.

```quote
Algorithm 1 Gradient-based training of two-layer neural network

Input : Step sizes $\eta^{t}$; momentum parameters $\xi^{t}$; training time $T_{1},T_{2}$; $\ell_{2}$ regularization $\lambda$.

1
Initialize $\boldsymbol{w}^{0}_{j}\sim\mathbb{S}^{d-1}(1)$, $a_{j}\sim\mathrm{Unif}\{\pm c_{a}\}$.

2
Phase I: normalized SGD on first-layer parameters

3
for $t=0$ to $T_{1}$ do

4
if $t$ is even then

5
$\boldsymbol{x}\sim\mathcal{N}(0,\boldsymbol{I}_{d}),~y=f_{*}(\boldsymbol{x})+\varsigma$ ; // Draw i.i.d. data $(\boldsymbol{x},y)$

6
${\boldsymbol{w}}^{t}_{j}\leftarrow\boldsymbol{w}^{t}_{j}-\xi_{j}^{t}(\boldsymbol{w}^{t}_{j}-\boldsymbol{w}^{t-2}_{j})$, (when $t>0$) ; // Interpolation step

7
$\boldsymbol{w}^{t}_{j}\leftarrow\boldsymbol{w}^{t}_{j}/\|\boldsymbol{w}^{t}_{j}\|$ ; // Normalization

8
$\boldsymbol{w}^{t+1}_{j}\leftarrow\boldsymbol{w}^{t}_{j}-\eta^{t}\tilde{\nabla}_{\boldsymbol{w}}(f_{\boldsymbol{\Theta}}(\boldsymbol{x})-y)^{2},~~(j=1,\dots,N)$ ; // SGD step

9
Initialize $b_{j}\sim\mathrm{Unif}([-C_{b},C_{b}])$.

10
Phase II: SGD on second-layer parameters

11
$\hat{\boldsymbol{a}}\leftarrow\mathrm{argmin}_{\boldsymbol{a}\in\mathbb{R}^{N}}\frac{1}{T_{2}}\sum_{i=1}^{T_{2}}\mathopen{}\mathclose{{\left(f_{\boldsymbol{\Theta}}(\boldsymbol{x}_{i})-y_{i}}}\right)^{2}+\lambda\|\boldsymbol{a}\|^{2}$
; // Ridge regression

Output : Prediction function $\boldsymbol{x}\mapsto f_{\hat{\boldsymbol{\Theta}}}(\boldsymbol{x})$ with $\hat{\boldsymbol{\Theta}}=(\hat{a}_{j},\boldsymbol{w}^{T_{1}}_{j},b_{j})_{j=1}^{N}$.
```

> [!notation]
> - $T_1$, $T_2$ — the numbers of Phase-I steps and of Phase-II examples.
> - $a$ — the vector of output weights; $a_j$ is the weight of unit $j$.
> - $\xi_j^t$ — the interpolation coefficient of unit $j$ at step $t$.
> - $C_b$ — the radius of the uniform interval from which the biases are drawn.

## Remarks

- The source writes the width as `N`, the first-layer weights as `\mathbf{w}_j`, the output weights as $a_j$, and the sampled example as `(\mathbf{x},\mathbf{y})`; this note uses the wiki's width notation $m$ in the article and keeps `N` only in the quotation.
- The two consecutive updates on the same example are the source's form of data reuse: a fresh batch is drawn every two gradient steps, not at every step.
- Phase I uses a normalized projected gradient on the sphere and returns to the sphere after the interpolation step; Phase II is a ridge regression on a fresh sample, not a continuation of the same SGD trajectory.
