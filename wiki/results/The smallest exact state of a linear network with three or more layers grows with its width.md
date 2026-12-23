---
type: result
summary: "A two-layer linear network has an exact state of a size that does not depend on its width. With three or more layers there is none: the smallest has at least three times as many numbers as the narrowest hidden layer has units."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: numbers-that-a-deep-linear-network-needs
assumes: ["[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Training sets outside a null set]]", "[[Starts outside a null set]]"]
uses: ["[[Predictive summary of training]]", "[[The smallest exact state of a wide two-layer linear network is its function together with its tangent kernel]]"]
models: ["[[Deep linear network]]"]
independent-of: [regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

A [[Deep linear network (definition)|linear network]] $f(x)=W^{(L)}\cdots W^{(1)}x$ with $L\ge3$ layers, $d$ inputs, $c$ outputs and hidden widths $m_1,\ldots,m_{L-1}$ is trained in all layers by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] $\frac12\sum_i\lVert f(x_i)-y_i\rVert^2$ of $n$ examples. Let

$$r=\min(n,d,c),\qquad m_\star=\min_lm_l .$$

**1. No state of a fixed size.** For [[Training sets outside a null set|almost every training set]], every exact [[Predictive summary of training|predictive summary]] on any nonempty open set of starts has at least

$$(2r+1)\,m_\star$$

numbers. So the smallest exact state grows with the width. For two layers $\frac{(c+d)(c+d+1)}2-1$ numbers are enough [[The smallest exact state of a wide two-layer linear network is its function together with its tangent kernel|at every width]].

**2. What the symmetries leave.** Let $m_0=\min(n,d)$ and $m_L=c$. [[Starts outside a null set|Almost every start]] has a neighbourhood with an exact summary of

$$N=\sum_{l=1}^{L}m_lm_{l-1}-\sum_{l=1}^{L-1}\Bigl(\frac{m_l(m_l-1)}2-\frac{g_l(g_l-1)}2+[g_l\ge0]\Bigr),\qquad g_l=m_l-m_{l-1}-m_{l+1},$$

numbers, where the term $\frac{g_l(g_l-1)}2$ is left out for $g_l<0$, and $[g_l\ge0]$ is one for $g_l\ge0$ and zero otherwise.

**3. An exact count.** For $L=3$, equal hidden widths $m$ and $c=d\le n$ both numbers are $(2d+1)\,m$. This is then the size of the smallest exact state for almost every training set. For one input, one output and one example it is $3\min(m_1,m_2)$ for any two hidden widths.

```figure
id: numbers-that-a-deep-linear-network-needs
title: The smallest exact state of a linear network with two and with three layers
about: Linear networks with 2 inputs, 2 outputs and at least 2 typical examples, by the width of all hidden layers. The least number of numbers that determine the rest of the loss curve under gradient flow is 5 for each unit of width with three layers. With two layers it is 9 at every width of at least 3. The weights of the three-layer network grow with the square of the width.
x: width | 3 .. 16
y: numbers | 0 .. 200
series: smallest state, three layers | 5 * x
series: smallest state, two layers | 9 + 0 * x
series: weights, three layers | 4 * x + x * x | grey
```

> [!notation]
> - $c$ — the number of outputs.
> - $r$ — the smallest of the numbers of examples, inputs and outputs.
> - $m_\star$ — the width of the narrowest hidden layer.
> - $N$ — the number of numbers that the symmetries leave.
> - $g_l$ — by how much the hidden layer $l$ is wider than its two neighbours together.
> - $F_k$ — the derivative of order $k$ of the loss at the time zero, as a function of the start.
> - $\varepsilon$ — the scale of the first and the last layer in the limit.
> - $V$ — the first weight matrix divided by this scale.
> - $A$ — the last weight matrix divided by this scale.
> - $Z$ — the product of two neighbouring weight matrices.
> - $Q_l$ — a rotation or reflection of the units of the hidden layer $l$.
> - $\varpi_l$ — an infinitesimal rotation of these units, an antisymmetric matrix.
> - $G$ — the derivative of the loss in the product of two neighbouring matrices.

## Proof

$F_k$ is a polynomial in the weights and the data. If at one training set and one start the differentials of the $F_k$ in the weights span $N'$ dimensions, then one minor of size $N'$ is a polynomial that is not zero. So for almost every training set it is not zero at almost every start, and near such a start there is no exact summary with fewer than $N'$ numbers, by the first step of the proof of [[An exact prediction of the loss curve needs one number for each distinct curvature at a critical point]].

**Part 1: small outer layers.** Take $W^{(1)}=\varepsilon V$ and $W^{(L)}=\varepsilon A$ with a small $\varepsilon$. Choose the inner matrices such that their product $P=W^{(L-1)}\cdots W^{(2)}\in\mathbb{R}^{m_{L-1}\times m_1}$ has the rank $m_\star$ and $m_\star$ different positive singular values $\sigma_1,\ldots,\sigma_{m_\star}$. The matrix $S=\sum_iy_ix_i^\top\in\mathbb{R}^{c\times d}$ has the rank $r$ for a typical training set. Let $s_1,\ldots,s_r$ be its positive singular values.

The network has the size $\varepsilon^2$. So gradient flow gives, up to terms of the order $\varepsilon^2$,

$$\dot V=P^\top A^\top S,\qquad\dot A=SV^\top P^\top,\qquad\dot W^{(l)}=0\ \text{ for }1<l<L,\qquad\mathcal{L}=\tfrac12\sum_i\lVert y_i\rVert^2-\varepsilon^2\operatorname{tr}(S^\top APV),$$

where the error of the loss is of the order $\varepsilon^4$. All this is analytic in $\varepsilon^2$ and the start, so it holds for the derivatives in time and in the start as well. Let $\alpha_{ik}$ and $\beta_{ik}$ be the entries of $A$ and $V$ in the singular bases of $P$ and $S$: the index $i\le m_\star$ belongs to $\sigma_i$ and $k\le r$ to $s_k$. Then

$$\dot\alpha_{ik}=\sigma_is_k\,\beta_{ik},\qquad\dot\beta_{ik}=\sigma_is_k\,\alpha_{ik},\qquad\operatorname{tr}(S^\top APV)=\sum_{i,k}\sigma_is_k\,\alpha_{ik}\beta_{ik}.$$

The sums and differences $\alpha_{ik}\pm\beta_{ik}$ grow and fall as $\exp(\pm\sigma_is_kt)$. With $\gamma_{ik}^\pm=(\alpha_{ik}\pm\beta_{ik})^2$ at the time zero the trace is

$$\sum_{i,k}\frac{\sigma_is_k}4\Bigl(\gamma_{ik}^+\exp(2\sigma_is_kt)-\gamma_{ik}^-\exp(-2\sigma_is_kt)\Bigr).\tag{1}$$

Let all products $\sigma_is_k$ be different. The derivatives of (1) in the $2rm_\star$ numbers $\gamma_{ik}^\pm$ are multiples of different exponentials. The derivative in $\sigma_i$ contains the functions $t\exp(\pm2\sigma_is_kt)$, which belong to no other $\sigma$. So these $(2r+1)m_\star$ functions of $t$ are linearly independent, and so are the vectors of their Taylor coefficients at $t=0$. The numbers $\gamma_{ik}^\pm$ and $\sigma_i$ have independent differentials at typical weights. So for small $\varepsilon$ the differentials of the $F_k$ span at least $(2r+1)m_\star$ dimensions.

**Part 2: rotations and shifts.** *Rotations.* The change $W^{(l)}\mapsto Q_lW^{(l)}Q_{l-1}^\top$ with orthogonal matrices $Q_1,\ldots,Q_{L-1}$ and $Q_0=I$, $Q_L=I$ does not change the function, and it carries solutions of gradient flow to solutions. So the loss curve does not change. An infinitesimal rotation of all hidden layers is a list of antisymmetric matrices. It leaves typical weights unchanged only if the matrix of each layer $l$ is zero on the span of the columns of $W^{(l)}$ and the rows of $W^{(l+1)}$. This is clear if the neighbours do not turn. And they do not: let $m_{l+1}\ge m_l$, and let $\varpi_l$ be the antisymmetric matrices. If $W^{(l+1)}$ does not change, then $W^{(l+1)}\varpi_l=\varpi_{l+1}W^{(l+1)}$. So $W^{(l+1)\top}W^{(l+1)}\varpi_l=W^{(l+1)\top}\varpi_{l+1}W^{(l+1)}$ is antisymmetric, which means that $\varpi_l$ commutes with $W^{(l+1)\top}W^{(l+1)}$. This matrix has different positive eigenvalues, so $\varpi_l=0$. The same holds for $m_{l-1}\ge m_l$. So a layer can turn only if both neighbours are narrower, and those do not turn. The span has the dimension $\min(m_l,m_{l-1}+m_{l+1})$. This gives orbits of the dimension of the sum in part 2 without the terms $[g_l\ge0]$. The components of the first weight vectors that no input sees do not move, which is why $m_0=\min(n,d)$.

*Shifts.* Let $g_l\ge0$. Let $Z=W^{(l+1)}W^{(l)}$ and let $G$ be the derivative of the loss in $Z$. Up to rotations of the layer $l$ the two matrices are given by $Z$, $W^{(l)\top}W^{(l)}$ and $W^{(l+1)}W^{(l+1)\top}$, and near typical weights these three can be changed independently, because the layer is wide enough. Gradient flow gives

$$\dot Z=-\bigl(W^{(l+1)}W^{(l+1)\top}G+G\,W^{(l)\top}W^{(l)}\bigr),$$

$$\tfrac{\mathrm{d}}{\mathrm{d}t}W^{(l)\top}W^{(l)}=-(Z^\top G+G^\top Z),\qquad\tfrac{\mathrm{d}}{\mathrm{d}t}W^{(l+1)}W^{(l+1)\top}=-(GZ^\top+ZG^\top),$$

and the other layers see $Z$ only. Nothing changes in these equations if a multiple of the identity is added to $W^{(l)\top}W^{(l)}$ and subtracted from $W^{(l+1)}W^{(l+1)\top}$. So this change leaves the loss curve as it is. It changes the trace of $W^{(l)\top}W^{(l)}$, which no rotation does. Two layers with $g_l\ge0$ are never neighbours, because $m_l\ge m_{l-1}+m_{l+1}$ and $m_{l+1}\ge m_l+m_{l+2}$ contradict each other. So the shifts of different layers are independent. They commute with each other and with the rotations, up to rotations of the layer that is shifted.

Together the rotations and shifts move typical weights on surfaces along which the loss curve does not change, and $N$ is the number of the weights that the training set sees, less the dimension of these surfaces. Coordinates that number the surfaces near a typical start are an exact summary with $N$ numbers.

**Part 3.** For $L=3$, $m_1=m_2=m$ and $c=d\le n$ we have $g_1=g_2=-d<0$ and $N=2dm+m^2-m(m-1)=(2d+1)m$. This is the lower bound with $r=d$ and $m_\star=m$. For $c=d=n=1$ and $m_1\le m_2$ let $m_2>m_1$. Then $g_1<0$, $g_2=m_2-m_1-1\ge0$, and part 2 gives $3m_1$. $\square$

## Evidence

The ranks of the differentials were computed in exact arithmetic. For three layers of equal width they are $3m$ for one input and output up to $m=9$, and $5m$ for two inputs and two outputs up to $m=6$. The rank is the number $N$ of part 2 in all 621 shapes tried: three and four layers, up to five units in a hidden layer, at most two inputs and outputs and at most one more output than examples. So in these shapes the symmetries of part 2 are all that the loss curve does not see.

## Remarks

- **What it says.** That the equations of training close on a state of fixed size is special to two linear layers. It is not due to linearity. With a third layer the loss curve depends on the singular values of the matrices between the outer layers, and there are as many of them as units.
- **Which numbers they are.** For small outer layers the loss is the sum of exponentials (1). Each singular value of the inner product sets the speed of one group of modes, and the outer weights set their amplitudes.
- **It is about exact states.** With an allowed error the count can be much smaller, because a sum of many exponentials on a bounded time is close to one of few. [[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]] makes this precise for lazy training. For special starts there are smaller states as well: from [[Balanced initialization of a deep matrix factorization|balanced weights]] the end-to-end matrix is enough.
- **Is part 2 sharp?** The experiment says that it is, for $c\le n+1$. For more outputs, rotations of the outputs that keep all labels take away more. The proof gives the full count only in part 3. For $L\ge4$ and equal widths $m$ the number $N$ grows as $\frac{L-3}2m^2$, while the lower bound proved here grows as $m$.
- **Nonlinear networks.** For a [[Typical activation|typical activation]] there are no such symmetries, and [[The loss curve of a network with a typical activation determines its weights and its training set|all weights are needed]].
