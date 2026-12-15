---
type: result
summary: "An overparameterized two-layer MLP module trained with gradient descent learns a vector-valued polynomial target with sample complexity growing with the number of polynomial terms T and the norms of the directions of their linear forms."
rigor: proved
kind: theorem
provenance: published
source: "[[xu2019whatchan]]"
locator: "Theorem 3.5"
assumes: ["[[Random initialization of an overparameterized two-layer MLP]]", "[[Inputs of unit norm with bounded labels]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Gaussian first layer with a fixed second layer of random signs]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Algorithmic alignment]]"]
review: draft
---

Let $\mathcal{A}$ be an overparameterized and randomly initialized two-layer MLP trained with gradient descent for a sufficient number of iterations. Suppose the target $g: \mathbb{R}^d \to \mathbb{R}^c$ has components whose terms are polynomials in linear forms of degree one or an even positive integer,

$$g(x)^{(i)} = \sum_j \alpha_j^{(i)} \bigl(\beta_j^{(i)\top} x\bigr)^{e_j^{(i)}}, \qquad e_j^{(i)} = 1 \ \text{or}\ e_j^{(i)} = 2l \quad (l \in \mathbb{N}_+),$$

with $\beta_j^{(i)} \in \mathbb{R}^d$ and $\alpha_j^{(i)} \in \mathbb{R}$. Then the sample complexity $\mathcal{C}_{\mathcal{A}}(g, \varepsilon, \delta)$ of learning $g$ with $\mathcal{A}$ is

$$\mathcal{C}_{\mathcal{A}}(g, \varepsilon, \delta) = O\!\Big(\frac{\max_i \sum_{j=1}^{\mathrm{T}} e_j^{(i)} |\alpha_j^{(i)}| \cdot \lVert \beta_j^{(i)} \rVert_2^{e_j^{(i)}} + \log(c/\delta)}{(\varepsilon/c)^2}\Big),$$

where $\mathrm{T}$ is the number of polynomial terms and $c$ the output dimension of the module. The bound grows with $\mathrm{T}$ and with the norms $\lVert \beta_j^{(i)} \rVert_2$ of the directions of the linear forms, so a target that aggregates over many objects — a for-loop, in the source's reading — needs many terms or large norms $\lVert \beta_j^{(i)} \rVert_2$ of the directions of the linear forms and is expensive for the module.

```quote
(Sample complexity for overparameterized MLP modules). [...] Let $\mathcal{A}$ be an overparameterized and randomly initialized two-layer MLP trained with gradient descent for a sufficient number of iterations. Suppose $g:\mathbb{R}^{d}\rightarrow\mathbb{R}^{m}$ with components $g(x)^{(i)}=\sum_{j}\alpha_{j}^{(i)}\big(\beta_{j}^{(i)\top}x\big)^{p_{j}^{(i)}}$, where $\beta_{j}^{(i)}\in\mathbb{R}^{d}$, $\alpha\in\mathbb{R}$, and $p_{j}^{(i)}=1$ or $p_{j}^{(i)}=2l\left(l\in\mathbb{N}_{+}\right)$. The sample complexity $\mathcal{C}_{\mathcal{A}}(g,\epsilon,\delta)$ is [...] $\displaystyle\mathcal{C}_{\mathcal{A}}(g,\epsilon,\delta)=O\Big(\frac{\max_{i}\sum_{j=1}^{K}p_{j}^{(i)}|\alpha_{j}^{(i)}|\cdot\|\beta_{j}^{(i)}\|_{2}^{p_{j}^{(i)}}+\log\left(m/\delta\right)}{(\epsilon/m)^{2}}\Big).$ [...] Theorem 3.5 suggests that functions that are “simple” when expressed as a polynomial, e.g., via a Taylor expansion, are sample efficiently learnable by an MLP module. Thus, algorithm steps that perform computation over many objects may require many samples for an MLP module to learn, since the number $K$ of polynomials or $\|\beta_{j}^{(i)}\|$ can increase in Eqn. (3.2).
```

> [!notation]
> - $g$ — the target of the module: the function the module computes, here a vector-valued polynomial.
> - $c$ — the output dimension of the module; the source writes it `m`, which this wiki reserves for the width of a layer.
> - $\mathrm{T}$ — the number of polynomial terms of the target; the source writes it `K`, which this wiki reserves for a kernel.
> - $\alpha_j^{(i)}$ — the coefficient of the $j$-th polynomial term of the $i$-th component of the target.
> - $\beta_j^{(i)}$ — the direction of the $j$-th polynomial term of the $i$-th component of the target.
> - $e_j^{(i)}$ — the degree of that term: one, or twice a positive integer; the source writes it `p_j`, which this wiki reserves for the number of trainable parameters.
> - $\mathcal{C}_{\mathcal{A}}(g, \varepsilon, \delta)$ — the sample complexity of the target for the algorithm, as in [[Algorithmic alignment (definition)]].
> - $\varepsilon$, $\delta$ — the error parameter and the failure probability, as in that definition.

## Proof

The source proves it in its Appendix, summarizing and extending Theorem 6.1 of [[arora2019fine]] for overparameterized MLP modules to vector-valued functions, by the neural tangent kernel analysis of that paper (Section 3.1).

## Remarks

- The theorem bounds the sample complexity of one module from above; it does not say that the bound is tight, and the source reads it as a reason that algorithm steps performing computation over many objects — for-loops — are expensive for an MLP module, since the number $\mathrm{T}$ of polynomial terms or the norms $\lVert \beta_j^{(i)} \rVert$ grow with the number of objects aggregated over.
- The bound is stated at given $\varepsilon$ and $\delta$ and for targets in the polynomial class it names, so neither the regime nor the target is recorded as free. The source's Appendix C states that Theorem 3.5 generalizes Theorem 6.1 of [[arora2019fine]] and refers there for the complete list of assumptions: i.i.d. data with unit-norm inputs and labels of absolute value at most one ([[Inputs of unit norm with bounded labels]]), the quadratic [[Squared loss]], and gradient descent on the first layer with the output layer fixed ([[Gradient descent (definition)]], [[Gaussian first layer with a fixed second layer of random signs]]). The initialization is recorded in `assumes` under [[Random initialization of an overparameterized two-layer MLP]], since the theorem is stated for an "overparameterized and randomly initialized two-layer MLP".
- The bound holds for a target whose terms are polynomials in linear forms of degree one or an even positive integer; a target outside that class is outside the statement.
- It is the tool with which [[Better algorithmic alignment improves the sample complexity]] and the corollary [[An MLP's sample complexity bound for a pairwise quadratic target is quadratic in the number of objects larger than a GNN's]] compare architectures.