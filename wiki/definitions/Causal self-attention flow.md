---
type: definition
kind: object
summary: "The continuous-time flow of tokens on the sphere in which each token attends only to itself and earlier tokens through a softmax score matrix and a value matrix."
axis: architecture
source: "[[yi2026attention]]"
locator: "Section 2, Eq. (CSA)"
review: draft
---

Let $x_1, \dots, x_N$ be tokens on the unit sphere $\mathbb{S}^{d-1}$, with a fixed score matrix $A = \beta Q^\top C$ and a fixed value matrix $V$. For $1 \le j \le i \le N$ define

$$a_{ij} = \frac{\exp(x_i^\top A x_j)}{\sum_{r=1}^{i} \exp(x_i^\top A x_r)}, \qquad h_i = \sum_{j=1}^{i} a_{ij}\,Vx_j, \qquad \alpha_i = \langle x_i, h_i \rangle.$$

The **causal self-attention flow** is

$$\dot{x}_i = h_i - \langle x_i, h_i \rangle x_i = \mathsf{P}_{x_i} h_i, \qquad i = 1, \dots, N,$$

where $\mathsf{P}_x = I - x x^\top$ projects onto the tangent space of the sphere at $x$. The sum over $j \le i$ includes the self-edge $j = i$.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $A$ — the score matrix, equal to $\beta Q^\top K$.
> - $\beta$ — the inverse temperature of the self-attention: the scale of the inner products in the softmax weights.
> - $Q$ — the query matrix.
> - $C$ — the key matrix; the source writes `K`.
> - $V$ — the value matrix.
> - $a_{ij}$ — the causal attention weight of token $i$ on token $j$.
> - $r$ — a summation index over tokens no later than $i$.
> - $h_i$ — the attention vector of token $i$.
> - $\alpha_i$ — the inner product of token $i$ with its attention vector.
> - $\mathsf{P}_x$ — the orthogonal projection onto the tangent space of the sphere at $x$.

```quote
We study $n$ tokens $x_{1},\dots,x_{n}$ on the unit sphere $\mathbb{S}^{d-1}\subset\mathbb{R}^{d}$, $d\geq 2$, driven by fixed real
$d\times d$ matrices: a score matrix $A=\beta Q^{\top}K$ (the inverse temperature $\beta>0$ and the query and key
matrices $Q,K$ enter only through $A$) and a value matrix $V$. For $1\leq j\leq i\leq n$ let

$$p_{ij}(X)=\frac{e^{x_{i}^{\top}Ax_{j}}}{\sum_{\ell\leq i}e^{x_{i}^{\top}Ax_{\ell}}},\qquad h_{i}(X)=\sum_{j\leq i}p_{ij}(X)\,Vx_{j},\qquad\alpha_{i}(X)=\langle x_{i},h_{i}(X)\rangle,$$

(1)

and consider the causal self-attention flow

$$\dot{x}_{i}=h_{i}-\langle x_{i},h_{i}\rangle\,x_{i}=\mathbf{P}_{x_{i}}h_{i},\qquad i=1,\dots,n,$$

(CSA)

where $\mathbf{P}_{x}=I-xx^{\top}$ projects onto the tangent space of the sphere at $x$. This is the dynamics (CSA) of
Karagodin et al. (2024) (their weights are $e^{\beta\langle Qx_{i},Kx_{j}\rangle}$, i.e. $e^{x_{i}^{\top}Ax_{j}}$); the self-edge
$j=i$ is included.
```

## Remarks

- Causality makes the flow triangular: the velocity of token $i$ depends only on $x_1, \dots, x_i$, so the first token follows the linear flow of $V$ projected onto the sphere ([[yi2026attention]]).
- This is the causal variant of the [[self-attention flow of tokens on the sphere]], with a general score matrix $A = \beta Q^\top C$ and value matrix $V$ and with attention restricted to earlier positions.
- The source's attention weights $p_{ij}(X)$ are written $a_{ij}$ here because $p$ is reserved for the number of trainable parameters.
