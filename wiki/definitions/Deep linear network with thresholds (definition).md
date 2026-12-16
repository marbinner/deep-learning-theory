---
type: definition
kind: object
summary: A deep linear network whose layers are affine maps, each with a weight matrix and a threshold (bias) vector, so the network computes an affine function of its input.
axis: architecture
source: "[[aoyagi2025singular]]"
locator: "Section 4"
models: ["[[Deep linear network]]"]
review: draft
---

A **deep linear network with thresholds** of depth $L$ has layer widths $m_0=d,m_1,\dots,m_L=c$ and, for each layer $l=1,\dots,L$, a weight matrix $W^{(l)}\in\mathbb{R}^{m_l\times m_{l-1}}$ and a threshold (bias) vector $b^{(l)}\in\mathbb{R}^{m_l}$. It computes the affine map

$$f(x;\theta)=W^{(L)}\bigl(\cdots W^{(2)}\bigl(W^{(1)}x+b^{(1)}\bigr)+b^{(2)}\cdots\bigr)+b^{(L)}.$$

It differs from the bias-free [[Deep linear network (definition)|deep linear network]] by the threshold vectors, which are trained alongside the weights.

```quote
In this section, we introduce the linear case with thresholds, which differs slightly from the case without thresholds.

We denote constants
by superscript $*$, for example, $a^{*}$, $b^{*}$, and $w^{*}$.

Define matrices $A^{(s)}$ of size $H^{(s)}\times H^{(s+1)}$
and vectors $B^{(s)}$ of dimension $H^{(s)}$, for $s=1,\ldots,L$,

$\displaystyle A^{(s)}=(a^{(s)}_{ij}),$

$\displaystyle(1\leq i\leq H^{(s)},1\leq j\leq H^{(s+1)}),$

$\displaystyle B^{(s)}=(b^{(s)}_{j}),$

$\displaystyle(1\leq i\leq H^{(s)}).$

Let $W$
be the set of parameters

$$W=\{\{A^{(s)}\}_{1\leq s\leq L},\{B^{(s)}\}_{1\leq s\leq L}\}.$$

Let $F^{(s)}(x)=A^{(s)}x+B^{(s)}$ be a function from ${\bf R}^{H^{(s+1)}}$ to
${\bf R}^{H^{(s)}}$.

Denote the input value by $x\in{\bf R}^{H^{(L+1)}}$
with probability density function $q(x)$
and output value $y\in{\bf R}^{H^{(1)}}$
for the multiple-layered neural network with linear units,
which is given by

$\displaystyle h(x,A,B)$
$\displaystyle=$
$\displaystyle F^{(1)}\circ F^{(2)}\circ\cdots\circ F^{(L)}(x)$

$\displaystyle=$
$\displaystyle\prod_{s=1}^{L}A^{(s)}x+\sum_{S=2}^{L}\prod_{s=1}^{S-1}A^{(s)}B^{(S)}+B^{(1)}.$
```

## Remarks

- The source indexes the layers from the output backwards: its matrix `A^{(s)}` maps from width `H^{(s+1)}` to width `H^{(s)}`, with `H^{(1)}` the output width and `H^{(L+1)}` the input width. Here the layers are counted from the input with the wiki's $W^{(l)}$ and $b^{(l)}$, as for the bias-free network.
- The threshold vectors can be absorbed into an extended weight matrix, but with a fixed input width the source proves its learning-coefficient formulas with the thresholds present as separate parameters (Section 4, Theorem 4).
