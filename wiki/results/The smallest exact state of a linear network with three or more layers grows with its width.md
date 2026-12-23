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

numbers. So the smallest exact state grows at least in proportion to the narrowest hidden layer. For two layers $\frac{(c+d)(c+d+1)}2-1$ numbers are enough [[The smallest exact state of a wide two-layer linear network is its function together with its tangent kernel|at every width]].

**2. What the symmetries leave.** Let $m_0=\min(n,d)$ and $m_L=c$. The rotations of $m$ coordinates move a typical set of $k$ vectors on a surface of the dimension

$$\omega(m,k)=\frac{m(m-1)}2-\frac{g(g-1)}2,\qquad g=\max(m-k,0).$$

Let $e_l=1$ if $m_l\ge m_{l-1}+m_{l+1}$ and $e_l=0$ otherwise, and $\kappa=\max(c-m_0,0)$. [[Starts outside a null set|Almost every start]] has a neighbourhood with an exact summary of

$$N=\sum_{l=1}^{L}m_lm_{l-1}-\sum_{l=1}^{L-1}\bigl(\omega(m_l,m_{l-1}+m_{l+1})+e_l\bigr)-\omega(\kappa,m_{L-1})$$

numbers.

**3. Three layers.** For $L=3$ and $c=\min(n,d)$ this is exact at all widths: for almost every training set and near almost every start the smallest exact state has exactly $N$ numbers. For two equal hidden widths $m$ this is $(2c+1)\,m$. For one input, one output and any number of examples it is $3\min(m_1,m_2)$.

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
> - $\omega(m,k)$ — the dimension of the surfaces on which the rotations of $m$ coordinates move $k$ typical vectors.
> - $g$ — by how much $m$ exceeds $k$.
> - $e_l$ — one if the hidden layer $l$ is at least as wide as its two neighbours together, and zero otherwise.
> - $\kappa$ — by how much the number of outputs exceeds $m_0$.
> - $N$ — the number of numbers that the symmetries leave.
> - $F_k$ — the derivative of order $k$ of the loss at the time zero, as a function of the start.
> - $C$ — the matrix $\sum_iy_ix_i^\top$ of the training set.
> - $s_k$ — its positive singular values.
> - $a_i$ — the singular values of the product of the inner matrices. $\alpha_i$ and $\beta_i$ are vectors of weights that belong to them.
> - $\Pi$ — the product of the inner matrices.
> - $\varepsilon$ — the scale of the first and the last layer in a limit.
> - $V$ — the first weight matrix divided by this scale.
> - $A$ — the last weight matrix, or its first columns, divided by this scale. $A_0$ are the other columns.
> - $Q_l$ — a rotation or reflection of the units of the hidden layer $l$.
> - $\varpi_l$ — an infinitesimal rotation of these units, an antisymmetric matrix.
> - $Z$ — the product of two neighbouring weight matrices.
> - $G$ — the derivative of the loss in this product.
> - $q$ — the number of outputs in part 3 of the proof, which is $\min(n,d)$ there.
> - $\varrho$ — a small number, the size of the quadratic part of the loss in part 3.
> - $v$ — all entries of $A$, $B$ and $V$ together in part 3.
> - $\mathcal{M}$ — the matrix of their linear flow at the order zero.
> - $\mu_{ik}$ — the rates of the modes in part 3. $p_{ik}$ and $p_{ik}'$ are their sizes at the start.
> - $\mathcal{R}_i$ — the matrix whose eigenvalues are the squares of these rates.
> - $\mathcal{T}_i$ — the matrix $C^{-2}$ in the basis of its eigenvectors.

## Proof

$F_k$ is a polynomial in the weights and the data. If at one training set and one start the differentials of the $F_k$ in the weights span $N'$ dimensions, then one minor of size $N'$ is a polynomial that is not zero. So for almost every training set it is not zero at almost every start, and near such a start there is no exact summary with fewer than $N'$ numbers, by the first step of the proof of [[An exact prediction of the loss curve needs one number for each distinct curvature at a critical point]].

**Part 1: small outer layers.** Take $W^{(1)}=\varepsilon V$ and $W^{(L)}=\varepsilon A$ with a small $\varepsilon$. Let $W^{(2)}$ be the rectangular diagonal matrix with $m_\star$ different positive entries $a_1,\ldots,a_{m_\star}$, and let the other inner matrices be rectangular identity matrices. All inner widths are at least $m_\star$. So the product of the inner matrices is diagonal with the entries $a_i$, and changing $W^{(2)}$ changes these only. The matrix $C=\sum_iy_ix_i^\top\in\mathbb{R}^{c\times d}$ has the rank $r$ for a typical training set. Let $s_1,\ldots,s_r$ be its positive singular values.

The network has the size $\varepsilon^2$. So gradient flow gives, up to terms of the order $\varepsilon^2$, with the product $W^{(L-1)}\cdots W^{(2)}=:\Pi$ of the inner matrices

$$\dot V=\Pi^\top A^\top C,\qquad\dot A=CV^\top\Pi^\top,\qquad\dot W^{(l)}=0\ \text{ for }1<l<L,\qquad\mathcal{L}=\tfrac12\sum_i\lVert y_i\rVert^2-\varepsilon^2\operatorname{tr}(C^\top A\Pi V),$$

where the error of the loss is of the order $\varepsilon^4$. After division by $\varepsilon^2$ the $F_k$ without the constant are polynomials in $\varepsilon^2$ and the start. So their differentials for small $\varepsilon$ span at least as many dimensions as those of the limit. Let $\alpha_{ik}$ and $\beta_{ik}$ be the entries of $A$ and $V$ in the singular bases of $\Pi$ and $C$: the index $i\le m_\star$ belongs to $a_i$ and $k\le r$ to $s_k$. Then

$$\dot\alpha_{ik}=a_is_k\,\beta_{ik},\qquad\dot\beta_{ik}=a_is_k\,\alpha_{ik},\qquad\operatorname{tr}(C^\top A\Pi V)=\sum_{i,k}a_is_k\,\alpha_{ik}\beta_{ik}.$$

The sums and differences $\alpha_{ik}\pm\beta_{ik}$ grow and fall as $\exp(\pm a_is_kt)$. With $\gamma_{ik}^\pm=(\alpha_{ik}\pm\beta_{ik})^2$ at the time zero the trace is

$$\sum_{i,k}\frac{a_is_k}4\Bigl(\gamma_{ik}^+\exp(2a_is_kt)-\gamma_{ik}^-\exp(-2a_is_kt)\Bigr).\tag{1}$$

Let all products $a_is_k$ be different and all $\gamma_{ik}^\pm$ positive. The derivatives of (1) in the $2rm_\star$ numbers $\gamma_{ik}^\pm$ are multiples of different exponentials. The derivative in $a_i$ contains the functions $t\exp(\pm2a_is_kt)$, which belong to no other $a$. So these $(2r+1)m_\star$ functions of $t$ are linearly independent, and so are the vectors of their Taylor coefficients at $t=0$. The numbers $\gamma_{ik}^\pm$ and $a_i$ have independent differentials. So for small $\varepsilon$ the differentials of the $F_k$ span at least $(2r+1)m_\star$ dimensions.

**Part 2: rotations and shifts.** *Rotations of hidden layers.* The change $W^{(l)}\mapsto Q_lW^{(l)}Q_{l-1}^\top$ with orthogonal matrices $Q_1,\ldots,Q_{L-1}$ and $Q_0=I$, $Q_L=I$ does not change the function, and it carries solutions of gradient flow to solutions. So the loss curve does not change. *Rotations of outputs.* Up to a constant the loss depends on the labels through $C$ only: it is $-\operatorname{tr}(C^\top Z_1)+\frac12\sum_i\lVert Z_1x_i\rVert^2$ with the matrix $Z_1$ of the network. So a rotation $Q_L$ of the outputs that keeps the columns of $C$ does not change it either. For $c>m_0$ these are the rotations of $\kappa$ coordinates.

*Their orbits.* Let antisymmetric matrices $\varpi_l$ be an infinitesimal rotation of this kind that keeps typical weights, with $\varpi_0=0$ and $\varpi_LC=0$. Then $\varpi_lW^{(l)}=W^{(l)}\varpi_{l-1}$. So $W^{(l)\top}W^{(l)}\varpi_{l-1}=W^{(l)\top}\varpi_lW^{(l)}$ is antisymmetric, which means that $\varpi_{l-1}$ commutes with $W^{(l)\top}W^{(l)}$. The positive eigenvalues of this matrix are different. So $\varpi_{l-1}$ is zero on their eigenvectors, which gives $W^{(l)}\varpi_{l-1}=0$ and then $\varpi_lW^{(l)}=0$. So $\varpi_l$ is zero on the columns of $W^{(l)}$ and the rows of $W^{(l+1)}$, and no condition connects two layers. Hence the orbits have the dimension $\sum_{l<L}\omega(m_l,m_{l-1}+m_{l+1})+\omega(\kappa,m_{L-1})$. The components of the first weight vectors that no input sees do not move, which is why $m_0=\min(n,d)$.

*Shifts.* Let $e_l=1$. Let $Z=W^{(l+1)}W^{(l)}$ and let $G$ be the derivative of the loss in $Z$. Gradient flow gives

$$\dot Z=-\bigl(W^{(l+1)}W^{(l+1)\top}G+G\,W^{(l)\top}W^{(l)}\bigr),$$

$$\tfrac{\mathrm{d}}{\mathrm{d}t}W^{(l)\top}W^{(l)}=-(Z^\top G+G^\top Z),\qquad\tfrac{\mathrm{d}}{\mathrm{d}t}W^{(l+1)}W^{(l+1)\top}=-(GZ^\top+ZG^\top),$$

and the other layers see $Z$ only. Nothing changes in these equations if a small multiple of the identity is added to $W^{(l)\top}W^{(l)}$ and subtracted from $W^{(l+1)}W^{(l+1)\top}$. The three matrices $Z$, $W^{(l)\top}W^{(l)}$ and $W^{(l+1)}W^{(l+1)\top}$ are the blocks of the matrix of the inner products of $m_{l-1}+m_{l+1}$ vectors in $\mathbb{R}^{m_l}$. For $e_l=1$ this matrix is positive definite at typical weights. So the changed one belongs to weights as well, and it determines them up to rotations of the layer $l$. For $e_l=0$ this is not so in general. The change leaves the loss curve as it is and commutes with the rotations of the neighbours. It changes the trace of $W^{(l)\top}W^{(l)}$, which no rotation does. Two layers with $e_l=1$ are never neighbours, because $m_l\ge m_{l-1}+m_{l+1}$ and $m_{l+1}\ge m_l+m_{l+2}$ contradict each other. So no weight matrix is changed twice, and the shifts are independent.

Together the rotations and shifts move typical weights on surfaces along which the loss curve does not change, and $N$ is the number of the weights that the training set sees, less the dimension of these surfaces. Coordinates that number the surfaces near a typical start are an exact summary with $N$ numbers.

**Part 3.** The loss without its constant, $-\operatorname{tr}(C^\top Z_1)+\frac12\sum_i\lVert Z_1x_i\rVert^2$, stays the same if the order of the layers is reversed and all matrices are transposed, provided that $\sum_ix_ix_i^\top$ is a multiple of the identity on the span of the inputs. So for the lower bound we may take $m_1\le m_2$. Let $q=c=\min(n,d)$ and $k_0=m_2-m_1$. We work in the span of the inputs and need one training set and one start at which the differentials of the $F_k$ span $N$ dimensions. Take $\sum_ix_ix_i^\top=\frac\varrho{\varepsilon^2}I$ and $C$ diagonal with different positive entries $s_1,\ldots,s_q$. Take

$$W^{(1)}=\varepsilon V,\qquad W^{(2)}=\begin{pmatrix}\operatorname{diag}(a_1,\ldots,a_{m_1})\\\varepsilon B\end{pmatrix},\qquad W^{(3)}=\begin{pmatrix}\varepsilon A&A_0\end{pmatrix}$$

with $B=0$ at the start, $A\in\mathbb{R}^{q\times m_1}$ and $A_0\in\mathbb{R}^{q\times k_0}$. The network is $\varepsilon^2$ times $Y_1=(A\operatorname{diag}(a)+A_0B)V$, and the loss without its constant is $-\varepsilon^2(T_1-\varrho T_2)$ with

$$T_1=\operatorname{tr}(CY_1),\qquad T_2=\tfrac12\lVert Y_1\rVert^2 .$$

Up to the order $\varepsilon^2$ the matrices $A$, $B$ and $V$ follow the gradient of $T_1-\varrho T_2$, and the $a_i$ and $A_0$ do not move. As in part 1 it is enough to count for $\varepsilon=0$ and a small $\varrho$.

*Order zero in $\varrho$.* Let $\alpha_i$ be the columns of $A$, $\beta_i\in\mathbb{R}^q$ the rows of $V$, and $b_i$ the columns of $B$. Then $\dot\beta_i=C(a_i\alpha_i+A_0b_i)$, $\dot\alpha_i=a_iC\beta_i$ and $\dot b_i=A_0^\top C\beta_i$. So

$$\ddot\beta_i=\mathcal{R}_i\beta_i,\qquad\mathcal{R}_i=C(a_i^2I+A_0A_0^\top)C,\qquad T_1=\sum_i\dot\beta_i\cdot\beta_i,\qquad Y_1=\sum_iC^{-1}\dot\beta_i\beta_i^\top .$$

Let $\mu_{ik}^2$ with $\mu_{ik}>0$ be the eigenvalues of $\mathcal{R}_i$ and $O_i$ the orthogonal matrix of its eigenvectors. In this basis the entries of $\beta_i$ are $p_{ik}\exp(\mu_{ik}t)+p_{ik}'\exp(-\mu_{ik}t)$. The numbers $a_i$, $A_0$, $p_{ik}$ and $p_{ik}'$ are coordinates for the starts that we consider. Let all $p_{ik}$ and $p_{ik}'$ be different from zero. For $A_0=0$ we have $\mu_{ik}=s_ka_i$. So for typical $s$, $a$ and $A_0$ the $\mu_{ik}$ are linearly independent over the rational numbers. Now

$$T_1=\sum_{i,k}\mu_{ik}\bigl(p_{ik}^2\exp(2\mu_{ik}t)-p_{ik}'^2\exp(-2\mu_{ik}t)\bigr).$$

A direction leaves this function of time as it is exactly if it leaves all $p_{ik}$, $p_{ik}'$ and $\mu_{ik}$ as they are. The changes of $T_1$ in all directions are combinations of $\exp(\pm2\mu_{ik}t)$ and $t\exp(\pm2\mu_{ik}t)$.

*Order one in $\varrho$.* Write the linear flow of order zero as $\dot v=\mathcal{M}v$ with a symmetric matrix $\mathcal{M}$. The part of order one of $(T_1-\varrho T_2)(v_t)$ is

$$-T_2(v_t)-\int_0^t(\mathcal{M}v_t)\cdot\exp(\mathcal{M}(t-t'))\,\nabla T_2(v_{t'})\,\mathrm{d}t'.$$

$T_2$ is a form of degree four in the modes, the coordinates of $v$ for the eigenvectors of $\mathcal{M}$. So a product of four modes with the rates $\mu_1,\ldots,\mu_4$ and the factor $w$ in $T_2$ changes the loss curve by the exponential with the rate $\mu_1+\cdots+\mu_4$ and the factor

$$-w\Bigl(1+\sum_{j=1}^4\frac{\mu_j}{\mu_1+\cdots+\mu_4-2\mu_j}\Bigr).\tag{2}$$

All other new exponentials have the rates $\pm2\mu_{ik}$. Consider the rates $3\mu_{ik}+\mu_{ik'}$ with $k'\ne k$. By rational independence they come only from the part $\frac12\lVert\beta_i\rVert^2\lVert C^{-1}\dot\beta_i\rVert^2$ of $T_2$. With $\mathcal{T}_i=O_i^\top C^{-2}O_i$ the factor there is

$$-\mu_{ik}\,\mu_{ik'}\,p_{ik}^3\,p_{ik'}\,(\mathcal{T}_i)_{kk'}\cdot\frac{12\,\mu_{ik}^2}{(\mu_{ik}+\mu_{ik'})(3\mu_{ik}-\mu_{ik'})},$$

and for the rates $4\mu_{ik}$ it is $-\frac32\mu_{ik}^2p_{ik}^4(\mathcal{T}_i)_{kk}$. None of these rates occurs in the changes of $T_1$. So if a direction does not change $T_1$, and its effect at the order one is a change of $T_1$ in some other direction, then it does not change $\mathcal{T}_i$ for any $i$. The matrix $\mathcal{T}_i$ has the different eigenvalues $s_k^{-2}$, and an infinitesimal rotation $O_i\varpi$ of $O_i$ that keeps it commutes with it. So $\varpi$ is symmetric and antisymmetric, and hence zero. So the direction does not change $\mathcal{R}_i$, which means that it changes $A_0A_0^\top$ by $-2a_i\dot a_iI$, the same multiple of the identity for all $i$.

*The count.* For small $\varrho$ the differentials of the $F_k$ span at least as many dimensions as there are coordinates, $m_1+qk_0+2qm_1$, less the dimension of the directions that are left. These are the changes of $A_0$ that keep $A_0A_0^\top$, of the dimension $\omega(k_0,q)$, and one more if the identity is a change of $A_0A_0^\top$. For typical $A_0$ this is so exactly if $k_0\ge q$, that is, if $e_2=1$. On the other side $\kappa=0$ and $e_1=0$, and with $m_2=m_1+k_0$

$$N=2qm_1+qk_0+m_1m_2-\tfrac{m_1(m_1-1)}2-\omega(m_2,m_1+q)-e_2=2qm_1+qk_0+m_1-\omega(k_0,q)-e_2 .$$

So the two numbers agree. For equal widths, $k_0=0$, this is $(2q+1)m$. For $q=1$ it is $3m_1$. $\square$

## Evidence

The ranks of the differentials were computed in exact arithmetic. For three layers of equal width they are $3m$ for one input and output up to $m=9$, and $5m$ for two inputs and two outputs up to $m=6$. The rank is the number $N$ of part 2 in all 1221 shapes tried: three and four layers, up to five units in a hidden layer, up to two inputs, four outputs and three examples. A rank modulo a prime can only be too small. So up to errors in the program $N$ is exact for each of these shapes, and the symmetries of part 2 are all that the loss curve does not see there.

## Remarks

- **What it says.** That the equations of training close on a state of fixed size for typical starts is special to two linear layers. It is not due to linearity alone. With a third layer the loss curve depends on the singular values of the matrices between the outer layers, and there are as many of them as units. One wide layer between two narrow ones does not make the state large: $N$ no longer changes with $m_l$ once $m_l\ge m_{l-1}+m_{l+1}-1$.
- **It is about exact states.** With an allowed error the count can be much smaller, because a sum of many exponentials on a bounded time is close to one of few. [[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]] makes this precise for lazy training.
- **Is part 2 always sharp?** The proof gives this only in part 3, and the experiment suggests it for all shapes. For $L\ge4$ and equal widths $m$ the number $N$ grows as $\frac{L-3}2m^2$, while the lower bound proved here grows as $m$.
- **Nonlinear networks.** For a [[Typical activation|typical activation]] there are no hidden rotations, and [[For a typical activation the loss curve determines the network, its weights and its training set|the curve determines all weights that the training set sees]].
- **Earlier work.** The state of fixed size for two layers is known: [[zhang2026global]] shows that training closes there on the inner products of the weights at every width (Proposition 2.1), and [[tao2026when]] notes the shift of part 2 for two layers (Section 7). Rotations of hidden layers commute with gradient flow at every depth ([[wendin2025gradient]], Proposition 8). From [[Balanced initialization of a deep matrix factorization|balanced weights]], which are a null set, the end-to-end matrix is a closed state at every depth and width ([[arora2018optimization]], Theorem 1). For infinite width [[bordelon2022self]] have ordinary differential equations for two linear layers and equations with two times for more. The limit of three layers in [[chizat2022infinite]] is a flow without memory, but with infinitely many coordinates (Theorem 2.2). In the searches made for this page no earlier proof turned up that there is no state of a fixed size.
