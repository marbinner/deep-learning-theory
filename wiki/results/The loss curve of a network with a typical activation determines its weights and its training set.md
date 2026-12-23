---
type: result
summary: "For a typical activation, at every depth, width and number of examples, an exact loss curve determines all weights that the data see, the labels and the inner products of the inputs. So no exact state is smaller than those weights."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: what-a-loss-curve-tells-about-the-data
assumes: ["[[Typical activation]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Training sets outside a null set]]", "[[Starts outside a null set]]"]
uses: ["[[Predictive summary of training]]", "[[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]]"]
models: []
independent-of: [regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

A [[Multilayer perceptron|fully connected network]] without biases, with one output, $L\ge2$ layers and hidden widths $m_1,\ldots,m_{L-1}$, is trained in all layers by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] $\mathcal{L}=\frac12\sum_i(f(x_i)-y_i)^2$ of $n$ examples in $\mathbb{R}^d$. Let $q=\min(n,d)$ and

$$N=m_1q+\sum_{l=2}^{L}m_lm_{l-1},\qquad M=N+n+qn-\frac{q(q-1)}2 .$$

For almost every training set $N$ is the number of weights that it sees: those of the layers above the first, and the components of the first weight vectors in the span of the inputs. $M$ counts these weights, the labels, and the independent inner products $x_i^\top x_j$ of the training inputs.

**1. One loss curve determines the run.** For a [[Typical activation|typical activation]], [[Training sets outside a null set|almost every training set]] and [[Starts outside a null set|almost every start]], the training set and the start have a neighbourhood in which the present loss and its first $M-1$ derivatives in time determine

$$W^{(1)}X^\top,\quad W^{(2)},\ldots,W^{(L)},\quad y,\quad XX^\top .$$

So a piece of the exact loss curve, however short, determines the training set and all weights that it sees, among all that are near, up to one common rotation of the inputs and the first weight vectors. Such a rotation never changes the curve.

**2. No smaller state, at any depth.** For a typical activation and almost every training set, every exact [[Predictive summary of training|predictive summary]] of gradient flow on any nonempty open set of starts has at least $N$ numbers. The $N$ weights that the training set sees are such a summary.

**3. Steps of finite size.** Let $\varphi_0$ in the definition of a typical activation be real-analytic. For almost every learning rate, parts 1 and 2 hold for [[Gradient descent (definition)|gradient descent]] with the losses after the next $M-1$ steps in place of the derivatives.

**4. A test for one activation.** For a given real-analytic activation and a given shape, parts 1 and 2 hold if the $M$ numbers in part 1 have independent differentials at one training set and one start.

> [!notation]
> - $q$ — the smaller of the number of examples and the input dimension.
> - $N$ — the number of weights that the training set sees.
> - $M$ — the number of these weights, labels and independent inner products of inputs together.
> - $u$ — a hidden unit on one training example: the layer $l$, the unit $j$ and the example $i$.
> - $z_u$ — the input of this unit on this example.
> - $h_i^{(l)}$ — the vector of the values of the units of the layer $l$ on the example $i$.
> - $r_i$ — the error on the example $i$, the output less the label. $r$ without an index is a degree.
> - $a_j$ — the output weight of the unit $j$.
> - $\delta_u$ — the derivative of the loss in the value of the unit and example $u$.
> - $F$ — the loss at a time, as a function of the start and the training set.
> - $v$ — a direction in the space of starts and training sets.
> - $\mathcal{S}$ — the space of the changes of the loss curve in all directions.
> - $\chi$ — a change of the activation.
> - $G_\chi$ — the change of the loss at fixed weights when the activation changes by $\chi$.
> - $\varepsilon$ — a small number.
> - $s$ — a time before $t$. $t_0$ is the length of the interval of time in the proof.
> - $J$ — an interval that contains the inputs of all units.
> - $\Lambda$ — a smooth function of two times.
> - $\varrho$ — a fixed smooth function that is zero outside an interval.
> - $\alpha$ — the relative change of the errors.
> - $\mathcal{Q}$ — a minor, as a polynomial in the weights, the data and the derivatives of the activation.
> - $U$ — the number of hidden units times the number of examples.
> - $\xi$ — the coefficients of the polynomial that is added to the activation.

## Proof

**Notation.** Let $u=(l,j,i)$ stand for the unit $j$ of the hidden layer $l$ on the example $i$. Let $z_u$ be its input and $\varphi(z_u)$ its value, $h_i^{(l)}\in\mathbb{R}^{m_l}$ the vector of the values of the layer $l$ on the example $i$, and $h_i^{(0)}=x_i$. Let $r_i=f(x_i)-y_i$ be the error on the example $i$ and $a_j$ the output weights, the entries of $W^{(L)}$. Let $\delta_u$ be the derivative of the loss in the value $\varphi(z_u)$, with its effect through the layers above. So $\delta_u=r_ia_j$ in the last hidden layer, and

$$\dot W^{(l)}_{j\cdot}=-\sum_i\delta_u\,\varphi'(z_u)\,h_i^{(l-1)}\qquad(u=(l,j,i)).\tag{1}$$

$F(t)$ is the loss at the time $t$, as a function of the start $\theta_0$ and the training set, and $F_k$ is its derivative of order $k$ at $t=0$. A *direction* $v$ is a direction in the space of all starts and training sets, and $\partial_v$ is the derivative of any quantity in this direction. For example $\partial_vz_u(t)$ says how the input of a unit at the time $t$ changes. A direction is *silent* if $\partial_vF(t)=0$ for all $t$ near zero. It is *trivial* if it does not change the quantities in part 1. Trivial directions are silent, because these quantities determine the loss curve: by (1) they have a closed equation. For typical points the quantities in part 1 have $M$ independent differentials.

The proof shows that for typical activations there are no other silent directions. The idea is to change the activation a little on a very short interval. Only one unit on one example meets the change, at one moment. The change of the loss curve would then start at this moment, but the condition for silent directions makes it analytic in time. So it has to vanish, and this gives one equation for each unit, each example and each moment.

### Step 1: a silent direction stays silent when the activation is changed on an interval

First let the activation be a polynomial. For a degree $r$ take the largest dimension, over all polynomials $\varphi$ of degree at most $r$, all starts and all training sets, of the space of the functions $t\mapsto\partial_vF(t)$, where $v$ runs over all directions. It does not decrease with $r$ and is at most $M$. So it is constant from some degree on. Take a point $(\theta_0,X,y,\varphi)$ at which this largest dimension over all degrees is reached. By step 4 we can also ask for the conditions (a) to (c) below. Let $\mathcal{S}$ be the space of the functions $\partial_vF$ at this point, on an interval $[0,t_0]$ on which the solution exists. It has a finite dimension, and its elements are analytic.

Let $v$ be silent, and let $\chi$ be a polynomial. Write $\partial_\chi$ for the derivative in $\varepsilon$ at zero when the activation is $\varphi+\varepsilon\chi$. Near our point the dimension is constant, also among polynomials of the degree of $\chi$. So there are silent directions $v_\varepsilon$ for the activations $\varphi+\varepsilon\chi$ that depend smoothly on $\varepsilon$, with $v_0=v$. The derivative of $\partial_{v_\varepsilon}F=0$ in $\varepsilon$ gives

$$\partial_v\partial_\chi F\in\mathcal{S}.\tag{2}$$

To compute $\partial_\chi F$ let $G_\chi(\theta)=\sum_u\delta_u\chi(z_u)$ be the change of the loss at fixed weights. The change of the weights solves a linear equation with the source $-\nabla G_\chi(\theta_s)$ at the time $s$. Let $F_{[\tau]}(\theta)$ be the loss that gradient flow reaches from $\theta$ after the time $\tau$. Then

$$\partial_\chi F(t)=G_\chi(\theta_t)-\int_0^t\nabla F_{[t-s]}(\theta_s)\cdot\nabla G_\chi(\theta_s)\,\mathrm{d}s.\tag{3}$$

The right side makes sense for each function $\chi$ with three continuous derivatives on a compact interval $J$ that contains a neighbourhood of all $z_u(s)$ with $s\le t_0$. Its derivative $\partial_v$ depends on $\chi$, $\chi'$ and $\chi''$ at these points only, and continuously. Polynomials are dense in the space of these functions, and $\mathcal{S}$ is closed because its dimension is finite. So (2) holds for all $\chi$ with three continuous derivatives.

Let the following hold at our point.

- (a) At $t=0$ the numbers $z_u$ are different for different $u$, and all $\dot z_u$, $\delta_u$, $r_i$ and $a_j$ are different from zero.

Make $t_0$ so small that each $z_u(s)$ is strictly monotone on $[0,t_0]$, that different $u$ have disjoint ranges, and that $\delta_u$ has no zero there. Fix $u$ and $0<s_1<s_2<t_0$, and let $\chi$ be zero outside the points $z_u(s)$ with $s_1<s<s_2$. By (3) the function $\partial_v\partial_\chi F$ is zero for $t<s_1$. By (2) it is analytic on $[0,t_0]$. Hence

$$\partial_v\partial_\chi F(t)=0\quad\text{for all }t\in[0,t_0].\tag{4}$$

### Step 2: a silent direction changes no unit at any time

For such a $\chi$ only the unit and example $u$ contribute to (3), and $\nabla G_\chi=\chi'(z_u)\,\delta_u\nabla z_u+\chi(z_u)\nabla\delta_u$. Write $\chi'(z_u(s))=\dot z_u(s)^{-1}\frac{\mathrm{d}}{\mathrm{d}s}\chi(z_u(s))$ and integrate by parts. At $s=t$ the factor of $\chi$ in the boundary term is $\delta_u\,\nabla\mathcal{L}\cdot\nabla z_u/\dot z_u=-\delta_u$, because $\dot z_u=-\nabla\mathcal{L}\cdot\nabla z_u$. At $s=0$ there is no boundary term. So

$$\partial_\chi F(t)=2\,\delta_u(t)\,\chi(z_u(t))+\int_0^t\Lambda(t,s)\,\chi(z_u(s))\,\mathrm{d}s\tag{5}$$

with a smooth function $\Lambda$ that does not depend on $\chi$ and depends smoothly on the start and the training set. By (4) and (5), for all $t\in[0,t_0]$,

$$2\,\delta_u\,\chi'(z_u)\,\partial_vz_u+2\,\chi(z_u)\,\partial_v\delta_u+\int_0^t\bigl(\chi'(z_u)\,\partial_vz_u\,\Lambda+\chi(z_u)\,\partial_v\Lambda\bigr)\mathrm{d}s=0,\tag{6}$$

where the terms before the integral are taken at the time $t$. Fix $t$ in $(0,t_0)$ and take $\chi(z)=\varepsilon\,\varrho\bigl((z-z_u(t))/\varepsilon\bigr)$ with a smooth function $\varrho$ of compact support and a small $\varepsilon$. The integral runs over a time of the order $\varepsilon$ in which $\chi'$ is bounded, so it is $O(\varepsilon)$. With $\varrho'(0)=1$ the limit $\varepsilon\to0$ gives $\delta_u\,\partial_vz_u=0$ at the time $t$. Hence $\partial_vz_u=0$ at all times in $[0,t_0]$, and the terms with $\chi'$ in (6) are zero. Now divide (6) by $\varepsilon$ and take $\varrho(0)=1$. The integral of the second term is $O(\varepsilon)$ after the division, and the limit is $\partial_v\delta_u=0$. So a silent direction satisfies

$$\partial_vz_u(t)=0\quad\text{and}\quad\partial_v\delta_u(t)=0\qquad\text{for all }u\text{ and all }t\in[0,t_0].\tag{7}$$

### Step 3: then it is trivial

By (7) the values $h_i^{(l)}(t)$ and the slopes $\varphi'(z_u(t))$ do not change either. We use two further conditions.

- (b) For $1\le l\le L-2$ the vectors $h_i^{(l)}(t)$, for all $i$ and all $t\in[0,t_0]$, span $\mathbb{R}^{m_l}$.
- (c) In the first layer the vectors $\bigl(\delta_u(t)\,\varphi'(z_u(t))\bigr)_{i\le n}$, $u=(1,j,i)$, for all $j$ and all $t\in[0,t_0]$, span $\mathbb{R}^n$.

*The last layer and the labels.* In the last hidden layer $\delta_u=r_ia_j$. So $\partial_vr_i/r_i=-\partial_va_j/a_j$ for all $i$ and $j$, and this is one number $\alpha$. Since $v$ is silent, $0=\partial_v\mathcal{L}=\sum_ir_i\,\partial_vr_i=\alpha\sum_ir_i^2$, so $\alpha=0$. Hence $\partial_va_j=0$ and $\partial_vr_i=0$. The outputs $f(x_i)=\sum_ja_j\varphi(z_u)$ do not change, so $\partial_vy_i=0$.

*The layers between.* For $2\le l\le L-1$ the right side of (1) does not change, so $\partial_vW^{(l)}$ does not depend on time. From $z_u=W^{(l)}_{j\cdot}h_i^{(l-1)}$ and (7) we get $\partial_vW^{(l)}_{j\cdot}\,h_i^{(l-1)}(t)=0$ for all $i$ and $t$. By (b) $\partial_vW^{(l)}=0$.

*The first layer and the inputs.* The numbers $z_u=W^{(1)}_{j\cdot}x_i$ do not change. By (1) $\dot z_u=-\sum_{i'}\delta_{u'}\varphi'(z_{u'})\,x_{i'}^\top x_i$ with $u'=(1,j,i')$. So $\sum_{i'}\delta_{u'}\varphi'(z_{u'})\,\partial_v(x_{i'}^\top x_i)=0$ for all $j$, $i$ and $t$, and by (c) $\partial_v(XX^\top)=0$.

So $v$ is trivial. At our point the space of silent directions is the space of trivial ones, and the functions $\partial_vF$ span $M$ dimensions.

### Step 4: the conditions (a), (b) and (c) are typical

For polynomials of a fixed degree each condition holds if one of finitely many analytic functions of $\theta_0$, $X$, $y$ and the coefficients of $\varphi$ is not zero: a difference, a product, or a determinant of derivatives in time at $t=0$. So each holds outside a null set if it holds at one point, and then also for all higher degrees. A polynomial with given derivatives up to a given order at finitely many different points exists. So we can choose the numbers $\varphi^{(k)}(z_u)$ freely, layer after layer, as long as the $z_u$ are different. Take typical weights and data. The $z_u$ of the first layer are different. Choose the values $\varphi(z_u)$ such that the inputs of the next layer are different from each other and from those before, and so on.

*(a)* With $\varphi'(z_u)=1$ for all $u$ the numbers $\delta_u$, $r_i$ and $a_j$ are not zero for typical weights and labels. For $\dot z_u\neq0$ with $u=(l,j,i)$ take the slope one at $u$ and in all layers above, and zero at all other units and examples of the layers up to $l$. By (1) $\dot z_u=-\delta_u\lVert h_i^{(l-1)}\rVert^2$, which is not zero.

*(b)* Let the slopes be one at $u=(l,j,1)$ for all $j$ and in the layers above, and zero at the other units and examples of the layers up to $l$. There, and in the layers above, let the derivatives of the orders $2$ to $m_l+1$ be zero. Then up to these orders the layers below $l$ do not move, and $\dot z_u=-\delta_u\varphi'(z_u)\lVert h_1^{(l-1)}\rVert^2$. For $k\ge2$ the derivative of $\varphi(z_u)$ of order $k$ in time contains $\varphi^{(k)}(z_u)$ twice, in $\varphi^{(k)}(z_u)\,\dot z_u^k$ and in $\varphi'(z_u)\,\frac{\mathrm{d}^k}{\mathrm{d}t^k}z_u$, with the same factor. So at $t=0$ it is $2\varphi^{(k)}(z_u)\,\dot z_u^k$ plus terms with derivatives of $\varphi$ of lower orders. Choose the numbers $\varphi^{(k)}(z_u)$, $j\le m_l$, for $k=2,\ldots,m_l+1$ in turn, such that the derivatives of $h_1^{(l)}$ of these orders are a basis of $\mathbb{R}^{m_l}$.

*(c)* Start from numbers for which (a) holds, and let $u=(1,1,i)$. The derivative of $\delta_u\varphi'(z_u)$ of order $k$ in time contains $\varphi^{(k+1)}$ at points of the first layer only in the term $\delta_u\,\varphi^{(k+1)}(z_u)\,\dot z_u^k$. Choose the numbers $\varphi^{(k+1)}(z_u)$, $i\le n$, for $k=1,\ldots,n$ in turn, such that the derivatives of the orders $1$ to $n$ are a basis of $\mathbb{R}^n$.

### Step 5: from polynomials to typical activations

$F_k$ is a polynomial in the weights, the data and the numbers $\varphi^{(k')}(z_u)$ with $k'\le k$. By steps 1 to 4 the differentials of all $F_k$ span $M$ dimensions at some point, and by the argument at the start of the proof of [[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]] the first $M$ of them do so at some point. So one minor of size $M$ is not zero there. It is a polynomial $\mathcal{Q}$ in the weights, the data and the numbers $\varphi^{(k)}(z_u)$ with $k\le M$, and this polynomial is not zero.

Let $U=n(m_1+\cdots+m_{L-1})$ be the number of the $u$, and $r_0=U(M+1)-1$. Let $\varphi=\varphi_0+\sum_{k\le r}\xi_kz^k$ with $r\ge r_0$. Count the terms of degree above $r_0$ to $\varphi_0$, so that $\xi$ has $U(M+1)$ entries. This is also the number of the $\varphi^{(k)}(z_u)$ with $k\le M$.

*For almost all weights, data and $\xi$ the $z_u$ are all different.* In the first layer they are, for typical weights and data. If they are different up to the layer $l$, then the values $\varphi(z_u)$ of this layer have a law with a density when $\xi$ has one. So for almost all $\xi$ the vectors $h_i^{(l)}$ are not zero and different from each other, and for almost all $W^{(l+1)}$ the numbers $W_{j\cdot}^{(l+1)}h_i^{(l)}$ are different from each other and from those before.

*For almost all weights, data and $\xi$ we have $\mathcal{Q}\neq0$.* Fix typical weights and data, for which $\mathcal{Q}$ is not the zero polynomial in the numbers $\varphi^{(k)}(z_u)$. On the open set of $\xi$ for which the $z_u$ are different, the map from $\xi$ to these numbers is one-to-one with a smooth inverse: from the numbers one computes the $z_u$ layer after layer, and then $\xi$ by interpolation. So the set of $\xi$ with $\mathcal{Q}=0$ is the preimage of a null set under such a map, and hence a null set.

### Step 6: the four parts

*Part 1.* Where $\mathcal{Q}\neq0$, the numbers $F_0,\ldots,F_{M-1}$ have $M$ independent differentials. They are functions of the quantities in part 1, which near a typical point form a manifold of dimension $M$. By the inverse function theorem $F_0,\ldots,F_{M-1}$ are local coordinates on it. If $XX^\top$ and $W^{(1)}X^\top$ are the same for two training sets and starts that are close, then a rotation carries the inputs and the seen parts of the first weight vectors into each other.

*Part 2.* For almost every training set and almost every start, $N$ of the $F_k$ are local coordinates for the $N$ weights, because the $M$ differentials are independent. A continuous map that determines them has at least $N$ components, by the invariance of domain.

*Part 3.* The loss after $k$ steps is a real-analytic function of the learning rate $\eta$, the weights, the data and $\xi$. For $\eta\to0$ the difference of order $k$ of the first losses, divided by $\eta^k$, tends to $F_k$, together with its differentials. So the minor for gradient descent is not zero for small $\eta$ at a point with $\mathcal{Q}\neq0$, and hence it is not zero for almost all $\eta$, weights, data and $\xi$.

*Part 4.* For a real-analytic activation the minor is a real-analytic function of the weights and the data, so it is zero on a null set only, if it is not zero at one point.

## Evidence

In exact arithmetic the rank is $M$ in each of 495 cases with the hyperbolic tangent, the logistic function and the exponential function: one to three hidden layers with up to three units, one to three inputs and up to six examples. In 417 of them there are fewer examples than weights. By part 4 each case is a proof for its shape, up to errors in the program. So for these activations parts 1 and 2 hold without the word "typical" in all shapes tried.

## Remarks

- **What it says.** A loss curve has one number at each time, but an exact one contains the whole run: every weight and the training set, whatever the number of weights and of examples. A theory that predicts the exact loss curve of such a network from fewer numbers than it has weights is impossible for typical data and starts, at every depth. [[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]] shows this for two layers and every analytic activation that is not affine.
- **It is not a practical way to read out data.** Most of the information is in very small changes of the curve. In the experiment, a network with four hidden units on five examples has 26 numbers in part 1. Only 8 independent changes of size one move its loss curve by more than $10^{-2}$ in the root mean square over the time $40$, 14 by more than $10^{-4}$ and 18 by more than $10^{-6}$. [[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]] has bounds of this kind for lazy training.
- **Exceptions.** For a polynomial of a fixed degree the loss depends on the training set only through finitely many moments, so with enough examples the curve cannot determine the training set. For the square with one input and two hidden units the count stops at 7 numbers. This is why the degree in [[Typical activation]] has to grow with the number of examples. Two-layer linear networks have [[The smallest exact state of a wide two-layer linear network is its function together with its tangent kernel|a much smaller exact state]]. An open question is whether part 1 holds for every real-analytic activation that is not a polynomial.
- **Other architectures.** Steps 1 and 2 do not use how the units are connected. So for a typical activation, and wherever (a) holds, the following is true of every network that applies one activation to its units: a change of the start or the data that leaves the loss curve as it is leaves the input of every unit on every example, and the derivative of the loss in its value, as they are at all times. What this means for the weights is then a question of linear algebra.
- **Several outputs.** The proof is for one output. In the experiment the curve of a network with two outputs determines the same quantities up to a rotation of the outputs, in each of 486 cases.
- **Near, not everywhere.** The theorem compares training sets and starts that are close to each other. Far away there are others with the same curve, for example after the units or the examples change places.
- **Earlier work.** For units with the centred square, fixed output weights, Gaussian inputs and a teacher whose eigenvalues are linearly independent over the rational numbers, [[yang2026spectral]] proves that one exact loss curve determines the state of the network up to signs if it is positive definite at the start (Theorem 6.1). The training set does not enter there, because the loss is an average over all inputs.
