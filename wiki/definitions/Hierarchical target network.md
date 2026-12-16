---
type: definition
kind: object
axis: target
summary: A target function built as a composition of quadratic layers of decreasing width, with an information gap between the layers, the concept class of Allen-Zhu and Li.
source: "[[allen2020backward]]"
locator: "Section 1.1, Eq. (1.3); Section 2; Section 3"
review: draft
---

A **hierarchical target network** of depth $L$ is a function $G^\star : \mathbb{R}^d \to \mathbb{R}$ built from layers

$$G^\star_0(x) = x, \qquad G^\star_1(x) = \varphi(x) - \mathbb{E}[\varphi(x)], \qquad G^\star_\ell(x) = \varphi\Bigl(\sum_{j \in \mathcal{J}_\ell} W^\star_{\ell,j} G^\star_j(x)\Bigr) \in \mathbb{R}^{m_\ell}$$

for $\ell \ge 2$, and read out as the sum of the layers weighted by their coefficients,

$$G^\star(x) = \sum_{\ell=2}^{L} \alpha_\ell \sum_{j=1}^{m_\ell} G^\star_{\ell,j}(x),$$

where the activation $\varphi$ is the square; the index set $\mathcal{J}_\ell \subseteq \{0, 1, \dots, \ell-3\} \cup \{\ell-1\}$ contains $\ell-1$ and, for $\ell \ge 3$, at least one index at most $\ell-3$, so that every layer above the second has a skip link; and the coefficients satisfy $\alpha_2 = 1$ and $\alpha_{\ell+1} < \alpha_\ell$, which the source calls the *information gap*. For $\ell \ge 2$, the feature of layer $\ell$ — its pre-activation — is a polynomial of degree $2^{\ell-1}$ in the input, and the output of that layer, the feature passed through the square, is a polynomial of degree $2^\ell$.

```quote
Target network.  We consider a target network defined as

$\displaystyle\textstyle G^{\star}_{0}(x)$
$\displaystyle=x\in\mathbb{R}^{d},\hskip 10.00002pt\textstyle G^{\star}_{1}(x)=\sigma(x)-\operatornamewithlimits{\mathbb{E}}[\sigma(x)]\in\mathbb{R}^{d},\hskip 10.00002pt\textstyle G^{\star}_{\ell}(x)=\textstyle\sigma\left(\sum_{j\in\mathcal{J}_{\ell}}\mathbf{W}^{\star}_{\ell,j}G^{\star}_{j}(x)\right)\in\mathbb{R}^{k_{\ell}}\hskip 10.00002pt\forall\ell\geq 2$

where the weight matrices $\mathbf{W}^{\star}_{\ell,j}\in\mathbb{R}^{k_{\ell}\times k_{j}}$ for every $\ell,j$. Each index set $\mathcal{J}_{\ell}$ is a subset of $\{0,1,2,\cdots,\ell-3\}\cup\{\ell-1\}$. We assume that (1) $\ell-1\in\mathcal{J}_{\ell}$ (so there is a connection to the immediate previous layer) and (2) for every $\ell\geq 3$, $|\mathcal{J}_{\ell}|\geq 2$ (so there is at least one skip connection).
We use the convention $\mathbf{W}^{\star}_{\ell,j}=0$ if $j\notin\mathcal{J}_{\ell}$.

Our concept class to be learned consists of functions $G^{\star}\colon\mathbb{R}^{d}\to\mathbb{R}$ written as coordinate summation of each layer:1010
10

Our result trivially extends to the case when $\mathbf{Sum}(v)$ is replaced with $\sum_{i}p_{i}v_{i}$ where $p_{i}\in\{\pm 1\}$ for half of the indices. We refrain from proving that version for notational simplicity.

$\displaystyle\textstyle G^{\star}(x)=\sum_{\ell=2}^{L}\alpha_{\ell}\cdot\mathbf{Sum}(G^{\star}_{\ell}(x))\stackrel{{\scriptstyle\mathrm{\scriptscriptstyle def}}}{{=}}\sum_{\ell=2}^{L}\alpha_{\ell}\sum_{i\in[k_{\ell}]}G^{\star}_{\ell,i}(x)$

where $\mathbf{Sum}(v)\stackrel{{\scriptstyle\mathrm{\scriptscriptstyle def}}}{{=}}\mathbf{1}^{\top}v=\sum_{i}v_{i}$,
and it satisfies $\alpha_{2}=1$ and $\alpha_{\ell+1}<\alpha_{\ell}$. We will provide more explanation of the meaningfulness and necessity of information-gap $\alpha_{\ell+1}<\alpha_{\ell}$ in Section 3.2.
```

```figure
id: hierarchical-target-degree
title: Degree of the feature of layer *ℓ* against the layer index *ℓ*
about: The degree of the target network's features in Section 2 of Allen-Zhu and Li, "Backward Feature Correction: How Deep Learning Performs Deep (Hierarchical) Learning" (2023), following Eq. (1.3): for ℓ ≥ 2 the pre-activation *S*⋆_ℓ(x) is a polynomial of degree 2^(ℓ−1) and the output *G*⋆_ℓ(x) = φ(*S*⋆_ℓ(x)) has degree 2^ℓ. Drawn for the layer index ℓ from 2 to 10, where the degrees run from 2 to 512 before the square and from 4 to 1024 after it.
x: layer *ℓ* | 2 .. 10
y: polynomial degree | 0 .. 1100
series: pre-activation degree | 2^(x - 1)
series: output degree | 2^x
```

The definition above has no quantitative restriction. The source's concept class — the targets the polynomial-time result learns — restricts these networks further, and the source states the restrictions in Section 3, not with the definition: the widths do not increase, $d \ge m_2 \ge m_3 \ge \dots \ge m_L$; the expected sum of the entries of each layer is bounded; and, for every $\ell$ and $j \in \mathcal{J}_\ell$, the singular values of $W^\star_{\ell,j}$ lie between $1/\kappa$ and $\kappa$.

> [!notation]
> - $G^\star$ — the target function of a hierarchical target network.
> - $\alpha_\ell$ — the coefficient of layer $\ell$ in the readout of the target network.
> - $\mathcal{J}_\ell$ — the set of layers whose outputs feed layer $\ell$ of the network.
> - $\kappa$ — the bound on the singular values of the target network's weight matrices: they lie between $1/\kappa$ and $\kappa$.
> - $\mathbf{Sum}$ — the sum of the entries of a vector.
> - $C$, $C_1$ — the absolute integer constants of the theorem that uses the class, with $C > C_1 \ge 2$.

## Remarks

- The paper writes the layer recursion with a scalar activation `σ`; this note writes it $\varphi$, the wiki's symbol for an activation, and it writes the width of layer $\ell$ as `k_ℓ` where this note writes $m_\ell$. The wiki's registry fixes `$m$` as the width of a hidden layer ($m_l$ the width of layer $l$), which is what $m_\ell$ is here; the source's $m$ for the learner's over-parameterization is a different symbol of the source's, used where this note says "over-parameterization" in words.
- The class is a teacher-student class: the labels are the values of one such network, and the learner sees no noise in the realizable case. [[allen2020backward]] also states an agnostic version, in which the labels differ from the best target by a term that the source calls `OPT`.
- The quantitative bounds on the class — widths at most a power of the dimension that shrinks with the depth, an information gap of the same kind, normalized sums bounded by $2^{C_1^\ell}$ times the width, and a singular-value bound growing at most doubly exponentially with the depth — are stated in the result that uses them, because they are the constants of one theorem and not part of the definition.
