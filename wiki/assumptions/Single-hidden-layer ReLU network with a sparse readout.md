---
type: assumption
summary: A one-hidden-layer ReLU network whose first-layer weight vectors have norm at most one and whose readout has an L1 penalty, evaluated by its risk on the data distribution.
axis: [architecture, objective]
source: "[[freeman2016topology]]"
locator: "Section 2 (Equation 2), Section 2.3 (Equation 5), Section 2.3.2 (Equations 6 to 8)"
models: ["[[Two-layer network]]"]
review: draft
---

Let $(x, y)$ be drawn from a distribution $\mathcal{D}$ on $\mathbb{R}^d \times \mathbb{R}$ with $\mathbb{E}\lVert x \rVert^2 < \infty$. The network has one hidden layer of $m$ units and computes

$$f(x; \theta) = \beta^\top \varphi\bigl(W^{(1)} x\bigr),$$

where $W^{(1)} \in \mathbb{R}^{m \times d}$ has rows $w_j$ with $\lVert w_j \rVert \le 1$, and $\beta \in \mathbb{R}^m$. Write $\theta = (W^{(1)}, \beta)$. Its **risk** is the oracle risk

$$R(\theta) = \mathbb{E}\left[\left(f(x; \theta) - y\right)^2\right] + \kappa \lVert \beta \rVert_1 ,$$

with $\kappa > 0$, a condition of the note's own: the source states no sign of $\kappa$ for this setting, but the proof of Theorem 2.4 uses $\kappa^{-1}$ and $\kappa^{-2}$, so the bound means nothing at $\kappa = 0$. The parameter space $\mathcal{W}$ is the set of such pairs $(W^{(1)}, \beta)$ with every row of $W^{(1)}$ of norm at most one.

```quote
where $\Phi(x;\theta)$ encapsulates the feature representation that uses parameters $\theta\in{\mathbb{R}}^{S}$ and $\mathcal{R}(\theta)$ is a regularization term. [...] For convenience, in our analysis we will also use the oracle risk minimization: [...] Our setup considers the case where $\mathcal{R}$ consists on either $\ell_{1}$ or $\ell_{2}$ norms, as we shall describe below. [...] We now study the setting given by [...] where $\rho(z)=\max(0,z)$. The biases can be implemented by replacing the input vector $x$ with $\overline{x}=(x,1)$ and by rebranding each parameter matrix as [...] where $b_{i}$ contains the biases for each layer. [...] For that purpose, we start with a characterization of the oracle loss, and for simplicity let us assume $Y\in{\mathbb{R}}$ and let us first consider the case with a single hidden layer and $\ell_{1}$ regularization: [...] Before proving our main result, we need to introduce preliminary notation and results. We first describe the case with a single hidden layer of size $m$. We define [...] to be the oracle risk using $m$ hidden units with norm $\leq 1$ and using sparse regression. [...] For convenience, we redefine $W=W_{1}$ and $\beta=W_{2}$ [...]

In order to control the connectedness, we need a last definition. Given a hidden layer of size $m$ with current parameters $W\in{\mathbb{R}}^{n\times m}$, we define a “robust compressibility” factor as [...]
```

> [!notation]
> - $\beta$ — the readout coefficients of the one-hidden-layer network.
> - $\kappa$ — the strength of the $\ell_1$ penalty on the readout.
> - $\mathcal{W}$ — the parameter space of the network: first-layer rows of norm at most one.

## Remarks

- The source calls this the oracle risk and writes it `F_o`; it is the risk on the data distribution, not the average loss on a finite training sample.
- The regularization is a mix of a norm constraint on the first layer and an $\ell_1$ penalty on the readout, as the source notes when it discusses the theorem.
- The source does not state the sign of $\kappa$ for this setting; it writes $\kappa>0$ only in the linear case of Section 2.2. The note takes $\kappa > 0$ so that the $\ell_1$ penalty and the constant of Theorem 2.4, which depends on $\kappa$, are meaningful.
- The source writes the first layer as `W_1` and the readout as `W_2`; they are $W^{(1)}$ and $\beta$ here.
- The source writes the input dimension as `n`; it is $d$ here.
- The source's empirical-risk version replaces the distribution by the empirical measure and is not analysed in the paper.
