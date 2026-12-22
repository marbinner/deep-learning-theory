---
type: definition
kind: object
axis: target
summary: A target built in levels. The input is cut into patches, one shared filter and one activation turn each patch into a number, and the same step is applied to the numbers until one is left.
source: "[[bruna2026multiscale]]"
locator: "Section 2.1, Eq. (1)"
models: ["[[Multiscale single-index model]]"]
review: draft
---

A **multiscale single-index model** with $L$ levels and patch size $s$ is a function of $d = s^L$ variables. Write the input $x \in \mathbb{R}^d$ as an array with $L$ indices, each from $1$ to $s$. Level $l$ has one filter, a unit vector $u^{(l)} \in \mathbb{R}^s$, and all levels share the activation $\varphi$. Start from $\zeta^{(0)} = x$ and set, for $l = 1, \dots, L$,

$$\zeta^{(l)}_{i_{l+1}, \dots, i_L} = \varphi\Bigl( \sum_{j=1}^{s} u^{(l)}_j \, \zeta^{(l-1)}_{j, i_{l+1}, \dots, i_L} \Bigr).$$

Each level removes one index, so $\zeta^{(L)}$ is a single number, and the target is $f^\star(x) = \zeta^{(L)}$. Level $l$ cuts its input into $s^{L-l}$ patches of length $s$ that do not overlap, and applies the same filter to every patch. The filters $u^{(1)}, \dots, u^{(L)}$ are called **planted**: they are what a learner has to find.

> [!notation]
> - $s$ — the patch size: the number of entries that one filter reads, and the length of a filter.
> - $u^{(l)}$ — the planted filter of level $l$, a unit vector in $\mathbb{R}^s$.
> - $\zeta^{(l)}$ — the output of level $l$, an array with $L - l$ indices; $\zeta^{(0)}$ is the input.

```figure
id: multiscale-single-index-two-levels
title: A target of two levels: one filter reads every patch, a second filter reads the results
about: A schematic of the multiscale single-index model with two levels and patch size three, as its definition states it. The input has nine entries in three patches that do not overlap. The filter of the first level is the same for every patch and turns each into one number. The filter of the second level reads the three numbers and gives the value of the target.
frame: 0 .. 12 | -0.4 .. 7.4
box: (0.4, 0) (3.4, 1) | patch 1 of *x*
box: (4.5, 0) (7.5, 1) | patch 2 of *x*
box: (8.6, 0) (11.6, 1) | patch 3 of *x*
region: (0.4, 1) (3.4, 1) (1.9, 3.2) | | grey
region: (4.5, 1) (7.5, 1) (6, 3.2) | | grey
region: (8.6, 1) (11.6, 1) (10.1, 3.2) | | grey
line: (1.9, 3.2) (6, 6.2) | | second
line: (6, 3.2) (6, 6.2) | | second
line: (10.1, 3.2) (6, 6.2) | | second
dot: (1.9, 3.2) | *u*⁽¹⁾ | left
dot: (6, 3.2) | *u*⁽¹⁾ | left
dot: (10.1, 3.2) | *u*⁽¹⁾ | right
dot: (6, 6.2) | *f*★(*x*), filter *u*⁽²⁾ | second above
```

```quote
We model the input as a $K$-th order Gaussian tensor of dimension $d$, i.e. $X\in(\mathbb{R}^{d})^{\otimes K}$ has independent $N(0,1)$ entries. Given unit vectors $\theta_{1},\ldots,\theta_{K}\in S^{d-1}$, define $Z^{(0)}=X$, and recursively [...] At the final layer $Z^{(K)}\in\mathbb{R}$, and we write $f_{\theta}(X):=Z^{(K)}$. [...] As illustrated in Figure 1, this is a stylized model of a neural network with physical structure: each layer computes local and translation-invariant features at a fixed spatial scale.
```

## Remarks

- The source writes `K` for the number of levels and `d` for the patch size, so that its input has `d^K` entries. This note writes $L$ and $s$, because $d$ is the input dimension everywhere in this wiki. It writes the planted filters `θ_k` as $u^{(l)}$, and the activation `φ` as $\varphi$.
- With $L = 1$ the target is a [[Single-index models|single-index model]] whose link is the activation. With the identity as activation it is the inner product of the input with the outer product of the filters.
- The target is itself a convolutional network with one filter in each of its $L$ layers and a stride equal to the filter length. It has $Ls$ parameters, against $s^L$ entries of the input.
- [[oymak2018end]] study this network, with filters whose length may change from layer to layer, and [[bruna2026multiscale]] credit the model to them. [[dai2026multiscale]] allow the activation of the top level to differ from that of the level below.
- The source includes Gaussian inputs in the model. Here they are a condition of their own, [[Isotropic Gaussian covariates]].
