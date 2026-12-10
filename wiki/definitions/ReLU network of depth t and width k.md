---
type: definition
kind: object
summary: A fully connected ReLU network with t layers, k units in each hidden layer and a linear output layer.
axis: architecture
source: "[[malach2019deeper]]"
locator: "Section 3"
review: draft
---

A **ReLU network of depth $t$ and width $k$** is a fully connected feed-forward network whose first $t-1$ layers apply the ReLU to an affine map, and whose last layer is linear:

$$x^{(0)}=x,\qquad x^{(l)}=\varphi\bigl(W^{(l)}x^{(l-1)}+b^{(l)}\bigr),\qquad x^{(t)}=W^{(t)}x^{(t-1)}+b^{(t)},$$

with $W^{(1)}\in\mathbb{R}^{k\times d}$, $W^{(2)},\dots,W^{(t-1)}\in\mathbb{R}^{k\times k}$ and $W^{(t)}\in\mathbb{R}^{1\times k}$.

```quote
A ReLU neural-network $\mathcal{N}_{{\bm{\mathsfit{W}}},{\bm{B}}}:\mathcal{X}\to\mathcal{Y}$
of depth $t$ and width $k$ is a function defined recursively
such that ${\bm{x}}^{(t)}:=\mathcal{N}_{{\bm{\mathsfit{W}}},{\bm{B}}}({\bm{x}})$, and:

- 1.

${\bm{x}}^{(0)}={\bm{x}}$

- 2.

${\bm{x}}^{(t^{\prime})}=\sigma({\bm{W}}^{(t^{\prime})}{\bm{x}}^{(t^{\prime}-1)}+{\bm{b}}^{(t^{\prime})})$
for every $t^{\prime}\in\{1,\ldots,t-1\}$

- 3.

${\bm{x}}^{(t)}={\bm{W}}^{(t)}{\bm{x}}^{(t-1)}+{\bm{b}}^{(t)}$

Where ${\bm{W}}^{(1)}\in\mathbb{R}^{k\times d},{\bm{W}}^{(2)},\dots,{\bm{W}}^{(t-1)}\in\mathbb{R}^{k\times k},{\bm{W}}^{(t)}\in\mathbb{R}^{1\times k}$,
${\bm{b}}^{(1)},\dots,{\bm{b}}^{(t-1)}\in\mathbb{R}^{k},{\bm{b}}^{(t)}\in\mathbb{R}$,
and $\sigma({\bm{x}}):=\max({\bm{x}},0)$.
```

## Remarks

- The source calls the family of all such functions $\mathcal{H}_{k,t}$ and uses the same symbol for the network and the function it computes.
- The depth counts the affine layers, so a network of depth $2$ has one hidden ReLU layer and a linear output layer.
