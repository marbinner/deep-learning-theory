---
type: definition
kind: property
summary: A training run in which the input weights of hidden units, initialized small, align to a few isolated directions and stop changing their orientation.
source: "[[zhou2021condensation]]"
locator: "Eq. (9), Section 5"
review: draft
---

The source defines condensation for the weight $w$ of one unit of a fully connected network — any hidden layer's weight, the input weights together with the bias — under [[Gradient flow (definition)|gradient flow]] with a sufficiently small learning rate, in the initial stage of training. Write the weight as $w_j = r_j u_j$, with amplitude $r_j = \lVert w_j \rVert$ and unit orientation $u_j = w_j / r_j$. Under gradient flow the unit's weight moves by $-\nabla_{w_j} R$, and the orientation turns by

$$\dot u_j = \frac{\dot w_j - (\dot w_j \cdot u_j)\, u_j}{r_j} .$$

The run **condenses** when the orientation of a weight stops changing, $\dot u_j = 0$, that is when

$$\mathcal{P} w_j := \dot w_j - u_j (\dot w_j \cdot u_j) = 0 ,$$

so that $\dot w_j$ is parallel to $u_j$ and the weight only grows or shrinks along the direction it already has. A run condenses onto an *orientation* when many units share the same stable direction $u$, so that their input weights become parallel and the network behaves as if it had fewer effective neurons.

```quote
For convenience, we define an operator $\mathcal{P}$ satisfying $\mathcal{P}\bm{w}:=\dot{\bm{w}}-\bm{u}(\dot{\bm{w}}\cdot\bm{u}).$ To specify the condensation for theoretical analysis, we make the following definition,

Condensation: the weight evolves towards a direction which will not change in the direction field and is defined as follows,

$$\dot{\bm{u}}=0\ \Leftrightarrow\ \mathcal{P}\bm{w}:=\dot{\bm{w}}-\bm{u}(\dot{\bm{w}}\cdot\bm{u})=0.$$
```

> [!notation]
> - $r_j$ — the amplitude of the input weight of unit $j$: $r_j = \lVert w_j \rVert$.
> - $u_j$ — the orientation of the input weight of unit $j$: the unit vector $u_j = w_j / r_j$.
> - $\mathcal{P}$ — the operator that removes the component of a vector along its own direction: $\mathcal{P}w = \dot w - u(\dot w \cdot u)$.

## Remarks

- Condensation is a property of a **training run** under small initialization, not of the network alone: it is the direction field of the weights that has a few stable lines, and the run settles on them.
- The source defines condensation through the orientation $u$ of one weight; the phenomenon it names is that many weights share a few orientations. [[luo2021phase]] call the same phenomenon the **condensed regime**, where the input weights move infinitely far from initialization as the width grows and the active neurons concentrate at discrete directions.
- The definition is made for the weights of any hidden layer of a fully connected network under gradient flow with a sufficiently small learning rate, and the run is in the initial stage of training, the period over which the leading-order Taylor expansion stays valid (Sections 3, 5 of [[zhou2021condensation]]).
- It is distinct from [[Neural collapse]], which is about the last-layer features of each class collapsing late in training, and from [[Low-rank bias]], which is about the effective rank of trained weight matrices. Condensation is about the input weights of the hidden layer aligning to few directions early in training.
- The source writes the weight as a bold `\bm{w}` and the orientation as `\bm{u}`; this wiki writes them as $w$ and $u$ ([[Notation]]).