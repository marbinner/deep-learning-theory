---
type: result
summary: "Under gradient flow a wide two-layer linear network has an exact state: its function and its tangent kernel. For typical data and at most one more output than inputs, no smaller state determines the loss curve."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: numbers-that-a-linear-network-needs
assumes: ["[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Training sets outside a null set]]", "[[Starts outside a null set]]"]
uses: ["[[Predictive summary of training]]", "[[Neuron covariance of a two-layer linear network]]", "[[Neural tangent kernel (definition)]]"]
models: ["[[Deep linear network]]"]
independent-of: [regime]
about: ["[[Closure of training on a small state]]", "[[Neural tangent kernel]]"]
review: draft
---

A [[deep linear network (definition)|linear network]] with two layers, $f(x)=Zx$ with $Z=W^{(2)}W^{(1)}\in\mathbb{R}^{c\times d}$, has the width $m\ge\max(c,d)$. It is trained by [[Gradient flow (definition)|gradient flow]] with the [[Squared loss|squared loss]] on a training set whose inputs span $\mathbb{R}^d$. Up to a constant that the training set fixes, the loss is

$$\mathcal{L}=\tfrac12\operatorname{tr}\bigl((Z-Z_\star)\,\Sigma\,(Z-Z_\star)^\top\bigr)\tag{1}$$

with the second moment $\Sigma$ of the training inputs (their covariance matrix if they are centred) and the least-squares solution $Z_\star$. Let $g=\max(c-d,0)$ and

$$N=r\,(c+d)-\frac{r(r-1)}2-\frac{g(g-1)}2,\qquad r=\min(m,\,c+d-1).$$

For $m\ge c+d-1$ and $c\le d+1$ this is $N=\frac{(c+d)(c+d+1)}2-1$ at every width.

**1. The smallest number.** For [[Training sets outside a null set|almost every training set]], every exact [[Predictive summary of training|predictive summary]] on any nonempty open set of starts has at least $N$ numbers. [[Starts outside a null set|Almost every start]] has a neighbourhood with an exact summary of $N$ numbers: the present loss and its first $N-1$ derivatives in time.

**2. What the state is.** The pair of the function $Z$ and the [[Neural tangent kernel (definition)|tangent kernel]]

$$\Theta(x,x')=x^\top W^{(1)\top}W^{(1)}x'\;I_c+x^\top x'\;W^{(2)}W^{(2)\top}\tag{2}$$

is a closed state of gradient flow, for every start, every width and every loss of $Z$ whose gradient is locally Lipschitz. It has $\frac{(c+d)(c+d+1)}2-1$ numbers. Now let the loss be (1) and $c\le d+1$. Then by part 1 the pair is the smallest exact state for almost every training set if $m\ge c+d-1$. And for almost every training set and any width $m\ge\max(c,d)$, almost every start has a neighbourhood in which the loss curve determines the pair: two starts in it whose training losses agree for a short time compute the same function and have the same tangent kernel at all times.

**3. Steps of finite size.** For [[Gradient descent (definition)|gradient descent]] and almost every pair of a learning rate $\eta>0$ and a training set, part 1 holds with $N+1$ in place of $N$ if $m\ge c+d$ and $cd\ge2$, and with $N$ otherwise. The summary is then the present loss and the losses after each of the next steps. The additional number is the difference of the squared norms of the two layers. It says how much of the kernel comes from each layer.

```figure
id: numbers-that-a-linear-network-needs
title: How many numbers the rest of training depends on
about: A two-layer linear network with 6 inputs and 4 outputs, by its width. The weights are 10 for each unit. The least number of numbers that determine the rest of the loss curve exactly, from the theorem, grows until the width 9 and is 54 at every larger width. The function alone has 24 numbers.
x: width | 6 .. 16
y: numbers | 0 .. 170
series: weights | 10 * x
series: smallest exact state | if(x < 9, 10 * x - x * (x - 1) / 2, 54)
series: function | 24 + 0 * x | grey
```

> [!notation]
> - $c$ — the number of outputs.
> - $Z$ — the matrix of the network, $Z=W^{(2)}W^{(1)}$.
> - $Z_\star$ — the least-squares solution.
> - $N$ — the least number of numbers for gradient flow.
> - $r$ — the smaller of the width and $c+d-1$.
> - $g$ — by how much the number of outputs exceeds the number of inputs.

## Proof

Let $P=W^{(2)}W^{(2)\top}$, $Q=W^{(1)\top}W^{(1)}$, and let $\Gamma$ be the [[neuron covariance of a two-layer linear network|neuron covariance]] with the blocks $P$, $Z$, $Z^\top$, $Q$. It is any positive semidefinite matrix of size $c+d$ and rank at most $m$. With $E=Z-Z_\star$, gradient flow gives

$$\dot Z=-(PE\Sigma+E\Sigma Q),\quad\dot P=-(E\Sigma Z^\top+Z\Sigma E^\top),\quad\dot Q=-(\Sigma E^\top Z+Z^\top E\Sigma).\tag{3}$$

**Part 2, the state.** The right sides of (3) do not change if $sI$ is added to $P$ and subtracted from $Q$. The kernel (2) does not change either, and it determines $(P,Q)$ up to such a shift: if $x^\top Q_1x'I+x^\top x'P_1=0$ for all $x,x'$, then $Q_1\otimes I+I\otimes P_1=0$, so $Q_1=-sI$ and $P_1=sI$ for some $s$. So (3) is an equation for $Z$ and the kernel. The same holds with $E\Sigma$ replaced by the gradient of any other loss. The pair has the coordinates $Z$, $P+Q_{11}I$ and $Q-Q_{11}I$, of which one is always zero, which are $cd+\frac{c(c+1)}2+\frac{d(d+1)}2-1$ numbers.

**At most $N$.** Let $F_k(\theta)$ be the derivative of order $k$ of the loss at the time zero for the start $\theta$. It is a polynomial in $\Sigma$, $Z_\star$ and $\theta$. It is a function of $\Gamma$. The matrices $\Gamma$ of rank $\min(m,c+d)$ are a manifold of the dimension $m(c+d)-\frac{m(m-1)}2$ for $m\le c+d$, and all weights outside a null set are mapped to it with full rank. Two things reduce the dimension. If $m\ge c+d$, the $F_k$ do not change under the shift by $s$, which takes one away. If $g\ge2$, there is a group of rotations of the outputs that keep all columns of $Z_\star$, of the dimension $\frac{g(g-1)}2$. They do not change (1) and commute with gradient flow. For almost all $\Gamma$ their orbits have this dimension, because $W^{(2)}$ has the rank $c$ for $m\ge c$ and then no rotation near the identity keeps it. The direction of the shift is not tangent to them, because a rotation keeps the trace of $P$. So at almost every $\theta$, and then by continuity at every $\theta$, the differentials of all $F_k$ span a space of at most $N$ dimensions.

**What remains to show.** *Claim: at one $(\Sigma,Z_\star,\theta)$ the differentials of the $F_k$ in $\theta$ span $N$ dimensions.* Then one minor of size $N$ is a polynomial that is not zero everywhere. So for all $(\Sigma,Z_\star)$ outside a null set it is a polynomial in $\theta$ that is not zero everywhere, and then it is not zero outside a closed null set of starts. A null set of $(\Sigma,Z_\star)$ comes from a null set of training sets, because the derivative of the map from the training set to $(\Sigma,Z_\star)$ has full rank wherever the inputs span $\mathbb{R}^d$: a change of the inputs moves $\Sigma$ in all directions, and at fixed inputs a change of the labels moves $Z_\star$ in all directions. By the first step of the proof of [[An exact prediction of the loss curve needs one number for each distinct curvature at a critical point]] there is no exact summary with fewer than $N$ numbers near such a start. This gives the lower bound of part 1. For the upper bound take $F_0,\ldots,F_{N-1}$ as the summary. Their differentials are independent at almost every start. For if on an open set $\mathrm{d}F_{k+1}=\sum_{j\le k}c_j\,\mathrm{d}F_j$ with functions $c_j$ of $\theta$, then the derivative along the flow gives $\mathrm{d}F_{k+2}=\sum_{j\le k}(\dot c_j\,\mathrm{d}F_j+c_j\,\mathrm{d}F_{j+1})$, and so on. So the rank grows by one with each order until it stops for good. Near such a start their level sets are manifolds whose tangent spaces are the common kernel of the differentials of all $F_k$, because the dimensions agree. So in a small box all $F_k$ are constant on the level sets, and by analyticity so is the loss curve. For $c\le d+1$ the same count shows that on the space of the pair $(Z,\Theta)$, or on that of $\Gamma$ if $m<c+d$, these $N$ functions are local coordinates. So the loss curve on a short interval determines the pair locally, which is the last statement of part 2.

### The claim: solutions near a minimum

Let $\theta_\infty$ be weights with $Z=Z_\star$, with blocks $P$ and $Q$, and $Q$ positive definite. Write $\langle Y_1,Y_2\rangle=\operatorname{tr}(Y_1\Sigma Y_2^\top)$. The map $\mathcal{K}(Y)=PY\Sigma+Y\Sigma Q$ is symmetric and positive definite for this product. Let $\mu_a$ be its $cd$ eigenvalues and $U_a$ orthonormal eigenvectors. We assume that the $\mu_a$ are linearly independent over the rational numbers at the point that we look at.

*Expansion.* For $\xi\in\mathbb{R}^{cd}$ let $E_1(t)=\sum_a\xi_a\mathrm{e}^{-\mu_at}U_a$ and $\Phi=\int_t^\infty E_1$. There are solutions of gradient flow on $[0,1]$ of the form $\theta_\infty+\delta\theta_1(t)+\delta^2\theta_2(t)+O(\delta^3)$ with

$$W^{(2)}_1=\Phi\Sigma W^{(1)\top}_\infty,\quad W^{(1)}_1=W^{(2)\top}_\infty\Phi\Sigma,\quad E=\delta E_1+\delta^2E_2+O(\delta^3),\quad\dot E_2=-\mathcal{K}(E_2)-(P_1E_1\Sigma+E_1\Sigma Q_1),$$

where $P_1=\Phi\Sigma Z_\star^\top+Z_\star\Sigma\Phi^\top$ and $Q_1=\Sigma\Phi^\top Z_\star+Z_\star^\top\Phi\Sigma$. Take for $E_2$ the solution that is a combination of the $\mathrm{e}^{-(\mu_a+\mu_q)t}$ alone, and for $\theta_2$ the integral from $t$ to $\infty$ of the second-order part of the gradient. Then the start at $t=0$ is an analytic function of $(\theta_\infty,\xi,\delta)$, and the errors $O(\delta^3)$ hold also for the first derivatives in $(\theta_\infty,\xi)$, because the remainder divided by $\delta^3$ solves an equation with bounded coefficients that starts at zero. So on $[0,1]$

$$\mathcal{L}=\delta^2\cdot\tfrac12\sum_a\xi_a^2\mathrm{e}^{-2\mu_at}+\delta^3\sum_{a,q,e}\frac{T_q(a,e)}{\mu_q^2-(\mu_a-\mu_e)^2}\,\xi_a\xi_q\xi_e\,\mathrm{e}^{-(\mu_a+\mu_q+\mu_e)t}+O(\delta^4),\tag{4}$$

$$T_q(a,e)=\bigl\langle U_a,\,(U_q\Sigma Z_\star^\top+Z_\star\Sigma U_q^\top)U_e\Sigma+U_e\Sigma(\Sigma U_q^\top Z_\star+Z_\star^\top U_q\Sigma)\bigr\rangle.$$

For the second sum note that $\langle E_1,E_2\rangle$ has the terms $\frac{T_q(a,e)}{\mu_q(\mu_q+\mu_e-\mu_a)}\xi_a\xi_q\xi_e\mathrm{e}^{-(\mu_a+\mu_q+\mu_e)t}$, that $T_q(a,e)=T_q(e,a)$, and take the mean over the exchange of $a$ and $e$.

*What the loss curve sees.* Vary $\theta_\infty$ among the weights with $W^{(2)}W^{(1)}=Z_\star$, and vary $\xi$. A prime denotes the derivative along such a direction. Let $C_{aqe}$ be the coefficient of $\xi_a\xi_q\xi_e\mathrm{e}^{-(\mu_a+\mu_q+\mu_e)t}$ in (4), collected over all orders of the three modes. The functions $\mathrm{e}^{-2\mu_at}$, $t\mathrm{e}^{-2\mu_at}$, $\mathrm{e}^{-(\mu_a+\mu_q+\mu_e)t}$ and $t\mathrm{e}^{-(\mu_a+\mu_q+\mu_e)t}$ are linearly independent on $[0,1]$. So combinations of the values of the loss at finitely many times pick out single coefficients. Take $\xi_a=1$ for all $a$. Up to terms that vanish with $\delta$, and after division by $\delta^2$, $\delta^2$ and $\delta^3$, their derivatives are $\xi_a'$, $-\mu_a'$, and $C_{aqe}'$ plus terms with $\xi'$. So for small $\delta$ the differential of the loss curve on $[0,1]$ has at least the rank

$$cd+\dim\mathcal{U}-\dim(\mathcal{U}\cap\mathcal{S}),\tag{5}$$

where $\mathcal{U}$ is the space of the directions $(P',Q')$ that occur, and $\mathcal{S}$ the space of all symmetric $(P',Q')$ for which $\mu_a'=0$ and $C_{aqe}'=0$ for all modes if $\xi'=0$. The loss curve is analytic in $t$ on $[0,1]$. So a direction in which all $F_k$ have the derivative zero does not change it there, and (5) is also a bound for the differentials of the $F_k$.

### The claim: a diagonal point

*The point.* Let $\Sigma=\operatorname{diag}(\gamma_j)$, $P=\operatorname{diag}(\alpha_i)$, $Q=\operatorname{diag}(\beta_j)$, and let $Z_\star$ have the entries $\zeta_i\ne0$ at $(i,i)$ for $i\le\min(c,d)$ and zeros elsewhere. The numbers $\alpha_i,\beta_j,\gamma_j>0$ are generic, which means outside a null set. If $m\ge c+d$, let the $\zeta_i$ be generic with $\zeta_i^2<\alpha_i\beta_i$. If $m<c+d$, let $\zeta_i^2=\alpha_i\beta_i$ for $c+d-m\le\min(c,d)$ of the indices and let the other $\zeta_i$ be generic as before. Then $\Gamma$ is positive semidefinite of rank $\min(m,c+d)$, so there are such weights. The modes are pairs $a=(i,j)$ with

$$\mu_{ij}=\gamma_j(\alpha_i+\beta_j),\qquad U_{ij}=\gamma_j^{-1/2}\,e_ie_j^\top .$$

The $\mu_{ij}$ are independent over the rational numbers for generic values, because a combination with integer coefficients $k_{ij}$ contains the monomial $\gamma_j\alpha_i$ with the coefficient $k_{ij}$.

*First order.* $\mu_{ij}'=\gamma_j(P'_{ii}+Q'_{jj})$. If all of them are zero, then $P'_{ii}=s$ and $Q'_{jj}=-s$ for one number $s$. The eigenvectors move by $U_{ij}'=\sum_{i'\ne i}\varrho_{ii'}U_{i'j}+\sum_{j'\ne j}\omega^i_{jj'}U_{ij'}$ with

$$\varrho_{ii'}=\frac{P'_{ii'}}{\alpha_i-\alpha_{i'}},\qquad\omega^i_{jj'}=\frac{\sqrt{\gamma_j\gamma_{j'}}\,Q'_{jj'}}{\mu_{ij}-\mu_{ij'}},$$

both antisymmetric in their two lower indices. If $\mu'=0$ and $\xi'=0$, the $C_{aqe}$ change only through the $U_a$. For general $Z_\star$ let $z_{ij}=\sqrt{\gamma_j}\,Z_{\star,ij}$. With $a=(i_a,j_a)$ and so on, and with $1[\cdot]$ for one if the statement is true and zero otherwise,

$$\begin{aligned}T_q(a,e)&=1[j_a=j_e]\,\gamma_{j_a}\bigl(1[i_a=i_q]\,z_{i_ej_q}+1[i_e=i_q]\,z_{i_aj_q}\bigr)\\&\quad+1[i_a=i_e]\,\gamma_{j_q}\bigl(1[j_e=j_q]\,z_{i_qj_a}+1[j_a=j_q]\,z_{i_qj_e}\bigr).\end{aligned}\tag{6}$$

*One mode three times.* For $a=(i,j)$, $\mu_a^2C_{aaa}=T_a(a,a)$. Replacing one of the three $U_a$ by $U_q$ in turn gives $4\gamma_jz_{i'j}$ for $q=(i',j)$ and $4\gamma_jz_{ij'}$ for $q=(i,j')$. So $\mu_a^2C_{aaa}'=4\gamma_j\bigl(\sum_{i'}\varrho_{ii'}z_{i'j}+\sum_{j'}\omega^i_{jj'}z_{ij'}\bigr)$. At our point $z_{ij}=0$ for $i\ne j$. Let $z_i=z_{ii}$. For $i\ne j$ the condition $C_{aaa}'=0$ is

$$1[j\le c]\,\varrho_{ij}\,z_j+1[i\le d]\,\omega^i_{ji}\,z_i=0.\tag{7}$$

1. *$i,j\le\min(c,d)$.* Let $k=\sqrt{\gamma_i\gamma_j}\,Q'_{ij}$. Then (7) for $(i,j)$ and for $(j,i)$ gives $\varrho_{ij}z_iz_j=-k\frac{z_i^2}{\mu_{ij}-\mu_{ii}}$ and $\varrho_{ji}z_iz_j=-k\frac{z_j^2}{\mu_{ji}-\mu_{jj}}$. The sum of the left sides is zero, so $k\,\bigl(z_i^2(\mu_{ji}-\mu_{jj})+z_j^2(\mu_{ij}-\mu_{ii})\bigr)=0$. The bracket is not zero for generic values. This is clear if one of $\zeta_i,\zeta_j$ is free. If $\zeta_i^2=\alpha_i\beta_i$ and $\zeta_j^2=\alpha_j\beta_j$, it is a polynomial with the monomial $\gamma_i^2\alpha_i\beta_i\alpha_j$. So $Q'_{ij}=0$ and $P'_{ij}=0$.
2. *$i\le c<j\le d$.* The first term of (7) is absent, so $Q'_{ij}=0$.
3. *$j\le d<i\le c$.* The second term is absent, so $P'_{ij}=0$.
4. *$c<j,k\le d$ and $j\ne k$.* Take the three modes $(1,j)$, $(1,k)$, $(1,1)$ and write $\mu_j$ for $\mu_{1j}$. By the first two cases the only changes that matter are $U_{1j}'=\omega_{jk}U_{1k}+\ldots$ and $U_{1k}'=\omega_{kj}U_{1j}+\ldots$ with $\omega=\omega^1$, and by (6)

$$C'=2z_1\,\omega_{jk}\,(\gamma_k-\gamma_j)\Bigl(\frac2{\mu_1^2-(\mu_j-\mu_k)^2}+\frac1{\mu_j^2-(\mu_k-\mu_1)^2}+\frac1{\mu_k^2-(\mu_j-\mu_1)^2}\Bigr).$$

The bracket is a rational function that is positive for $\mu_1=\mu_j=\mu_k$, so it is not zero for generic values. So $Q'_{jk}=0$.

What is left in $\mathcal{S}$ are the shift $(sI,-sI)$ and entries $P'_{ii'}$ with $i\ne i'$ and $i,i'>d$. The latter span $\frac{g(g-1)}2$ dimensions.

*Count.* If $m\ge c+d$, then $\Gamma$ has full rank and $\mathcal{U}$ contains all symmetric $(P',Q')$. So (5) is at least $cd+\frac{c(c+1)}2+\frac{d(d+1)}2-1-\frac{g(g-1)}2=N$. If $m<c+d$, then $cd+\dim\mathcal{U}$ is the dimension $m(c+d)-\frac{m(m-1)}2$ of the manifold of the $\Gamma$ of rank $m$, because $Q$ is positive definite and so $Z$ can move in all directions. A direction $\Gamma'$ is tangent to this manifold only if $v^\top\Gamma'v=0$ for all $v$ in the kernel of $\Gamma$. For an index with $\zeta_i^2=\alpha_i\beta_i$ the kernel has a vector $v$ with an entry of size $\sqrt{\beta_i}$ among the outputs and one of size $\sqrt{\alpha_i}$ among the inputs. An element of $\mathcal{S}$ gives $s(\beta_i-\alpha_i)$ there, so $s=0$. So $\mathcal{U}\cap\mathcal{S}$ has at most $\frac{g(g-1)}2$ dimensions, and (5) is at least $N$. This proves the claim. $\square$

### Part 3: gradient descent

For gradient descent the loss after $k$ steps is a polynomial in $\eta$, $\Sigma$, $Z_\star$ and the start, and it is a function of $\Gamma$ ([[Gradient descent on two linear layers closes on the neuron covariance at every step size]]). The rotations of the outputs are still a symmetry, the shift is not. This gives the upper bounds. For $c=d=1$ and $m\ge2$ the pair $Z$ and $P+Q$ closes, which are $N=2$ numbers. As before it is enough to find one point with the rank that is claimed. For $\eta\to0$ the losses after $t/\eta$ steps and their derivatives in the start converge to those of gradient flow. So for small $\eta$ the rank is at least $N$ where that of gradient flow is. That the losses after consecutive steps are enough for the summary follows as in part 1, with the composition with one step in place of the derivative along the flow. For almost every $\eta$ one step maps open sets to sets with inner points, because its Jacobian determinant is a polynomial in $\eta$ that is one at $\eta=0$.

Now let $m\ge c+d$, $cd\ge2$, and suppose that the rank were at most $N$ for all small $\eta$ at a point where gradient flow has the rank $N$. Work with $\Gamma$ up to the rotations. There the kernel for gradient flow is the line of the shift $J=(sI,-sI)$ with $s=1$. So for small $\eta$ there is a direction $J+D_\eta$ with $D_\eta\to0$, in a complement of the line, along which no loss changes. Let $\eta A(t)+o(\eta)$ be the change of the loss at the time $t$ along $J$. Since gradient flow has full rank on the complement, $D_\eta=O(\eta)$, and $-A$ is the derivative of the loss curve of gradient flow along a limit of $D_\eta/\eta$. *We show that $A$ is not such a derivative.*

Let $\eta P_J,\eta Q_J,\eta Z_J$ be the changes of $P$, $Q$, $Z$ along $J$ beyond the shift itself. The terms of second order in the step, $\eta^2E\Sigma Q\Sigma E^\top$ in $P$ and $\eta^2\Sigma E^\top PE\Sigma$ in $Q$, see the shift. For $\eta\to0$

$$\begin{aligned}\dot P_J&=-E\Sigma^2E^\top-(Z_J\Sigma Z^\top+Z\Sigma Z_J^\top),\qquad\dot Q_J=\Sigma E^\top E\Sigma-(\Sigma Z_J^\top Z+Z^\top Z_J\Sigma),\\\dot Z_J&=-(PZ_J\Sigma+Z_J\Sigma Q)-(P_JE\Sigma+E\Sigma Q_J),\end{aligned}$$

with zero starts, and $A=\langle E,Z_J\rangle$. Use the solutions near the diagonal point with $\xi_a=1$. Then $P_J$ and $Q_J$ are of the order $\delta^2$ and $Z_J$ of the order $\delta^3$, so $A=\delta^4(A_4+O(\delta))$. $A_4$ is a combination of exponentials, some of them times $t$. Let $a$ and $q$ be the modes $(1,1)$ and $(1,2)$ if $d\ge2$. The coefficient of $\mathrm{e}^{-2(\mu_a+\mu_q)t}$ comes from the parts $\int_t^\infty E_1\Sigma^2E_1^\top$ of $P_J$ and $-\int_t^\infty\Sigma E_1^\top E_1\Sigma$ of $Q_J$, and is

$$\frac{\gamma_1\gamma_2(\mu_a-\mu_q)}{4(\mu_a+\mu_q)}\Bigl(\frac1{\mu_q^2}-\frac1{\mu_a^2}\Bigr)=\frac{\gamma_1\gamma_2(\mu_a-\mu_q)^2}{4\mu_a^2\mu_q^2}>0.\tag{8}$$

For $d=1$ and $c\ge2$ take $(1,1)$ and $(2,1)$, and the same computation gives the negative of this with $\gamma_1^2$ in place of $\gamma_1\gamma_2$. On the other hand, the derivatives of the loss curve of gradient flow are the combinations of $N$ functions $\chi_i+O(\delta)$ with linearly independent $\chi_i$. These are the derivatives along suitable directions, divided by $\delta^2$ or $\delta^3$. By (4) each $\chi_i$ is a combination of functions $\mathrm{e}^{-2\mu_at}$, $t\mathrm{e}^{-2\mu_at}$ and $\mathrm{e}^{-(\mu_a+\mu_q+\mu_e)t}$. If $A$ were such a combination for all small $\delta$, then its coefficients divided by $\delta^4$ would be bounded, and $A_4$ would be a combination of the $\chi_i$. But $2(\mu_a+\mu_q)$ is none of these exponents, and it does not occur otherwise in $A_4$, by the independence over the rational numbers. So for small $\delta$ and then small $\eta$ the rank is at least $N+1$. $\square$

> [!notation]
> - $P$ — the block $W^{(2)}W^{(2)\top}$ of $\Gamma$.
> - $Q$ — the block $W^{(1)\top}W^{(1)}$.
> - $E$ — the distance $Z-Z_\star$ from the solution. $E_1$ and $E_2$ are its first two orders in $\delta$.
> - $s$ — the size of a shift between the blocks.
> - $F_k$ — the derivative of order $k$ of the loss at the time zero, as a function of the start.
> - $\theta_\infty$ — weights at a minimum. $\theta_1$ and $\theta_2$ are the first two orders of the distance from it.
> - $Y$ — a matrix of the shape of $Z$. $Y_1$ and $Y_2$ are two of them.
> - $\mathcal{K}$ — the linear map that sets the speed of the outputs near the minimum.
> - $\mu_a$ — its eigenvalues. For the diagonal point $\mu_{ij}$, and $\mu_j$ for $\mu_{1j}$.
> - $U_a$ — its eigenvectors, which are matrices.
> - $a$, $q$, $e$ — modes. $i_a$ and $j_a$ are the output and the input of the mode $a$ at the diagonal point, and $e_i$ is a unit vector.
> - $\xi_a$ — the size of the mode $a$ in the start.
> - $\Phi$ — the integral of $E_1$ over the later times.
> - $\delta$ — the distance of the start from the minimum.
> - $T_q(a,e)$ — how the mode $q$ changes the speed with which $e$ drives $a$.
> - $C_{aqe}$ — the coefficient of three modes in the loss.
> - $\mathcal{U}$ — the directions in which $(P,Q)$ can move among the minima.
> - $\mathcal{S}$ — the directions that the first two orders of the loss do not see.
> - $\gamma_j$ — the entries of $\Sigma$ at the diagonal point.
> - $\alpha_i$ — those of $P$.
> - $\beta_j$ — those of $Q$.
> - $\zeta_i$ — those of $Z_\star$ on the diagonal.
> - $z_{ij}$ — an entry of $Z_\star$ times $\sqrt{\gamma_j}$, and $z_i=z_{ii}$.
> - $\varrho_{ii'}$ — how the eigenvectors turn among the outputs.
> - $\omega^i_{jj'}$ — how the eigenvectors turn among the inputs.
> - $J$ — the direction of the shift. $P_J$, $Q_J$ and $Z_J$ are the changes along it beyond the shift itself, divided by $\eta$.
> - $D_\eta$ — the correction to it for steps of size $\eta$.
> - $A$ — the change of the loss along the shift, divided by $\eta$. $A_4$ is its leading order.
> - $\chi_i$ — the leading orders of the functions that span the changes of the loss curve.

## Evidence

The proof does not use a computer. As a check of the count, the experiment computes the rank of the derivatives of the loss curve in the weights at random data and weights, in exact arithmetic modulo a prime. For all 45 shapes with at most three inputs, three outputs and widths up to $c+d+1$ the rank is as predicted, for gradient flow and for gradient descent. 13 of them have a width below $\max(c,d)$, which the theorem does not cover. The same formula holds for them. For $m<g-1$, which needs at least four outputs, the orbits of the rotations have fewer than $\frac{g(g-1)}2$ dimensions, and the formula has to be changed accordingly.

## Remarks

- **What it says.** That gradient flow on two linear layers closes on the neuron covariance is known ([[Gradient flow on two linear layers closes on the neuron covariance at every width]]). The theorem says that for $m\ge c+d$ and $c\le d+1$ this state is one number too large, and that for almost every training set nothing smaller than the function and the kernel will do. The $cd$ numbers of the function are not enough, and all of the numbers of the kernel are needed. Under gradient flow, width beyond $c+d-1$ adds nothing: the future of every wider network depends on as many numbers as that of a network with $c+d-1$ units.
- **The loss curve tells almost everything.** Let $c\le d+1$. For almost every training set and near almost every start one curve, the training loss over a short time, determines the function, the kernel and so also the loss on any other data at every later time. For $c\ge d+2$ it does so up to a rotation of the outputs that keeps $Z_\star$. This is a statement about exact curves. In practice most of these numbers change the curve by amounts too small to see. [[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]] counts what matters up to an error in the lazy regime.
- **Special cases need fewer numbers.** The exceptional sets are of interest. From a balanced start the function alone closes ([[Gradient flow from a relaxed balanced start closes on the product of two linear layers]]). For whitened inputs, $\Sigma=I$, there are rotations of the inputs that keep the rows of $Z_\star$, and the count falls for $d\ge c+2$.
- **Many outputs.** For $c\ge d+2$ there are at least two independent output directions in which the least-squares solution is zero for every input. Rotations among them change nothing, so the pair of function and kernel is larger than needed by the $\frac{g(g-1)}2$ angles.
- **What was known.** The closed equation for $\Gamma$ is in [[braun2022exact]] for whitened inputs and special starts, together with the formula (2) for the kernel as a function of $\Gamma$, and in [[zhang2026global]] for every start, width and differentiable loss. That function and kernel together form a closed state was known for one output. For one input and one example [[lewkowycz2020large]] gives the two exact equations of gradient descent (Eqs. 6 and 7), which is the case $c=d=1$ of part 3. For several inputs its equations close on the pair to first order in the learning rate, and the term of second order contains the two layers separately.
- **The closest earlier lower bound** is in [[yang2026spectral]] (Theorems 6.1 and 6.2). It is about units that square their input, with output weights fixed at one and Gaussian inputs. There the loss sees the whole closed state $WW^\top$. One exact loss curve determines this state up to signs, and locally its $\frac{d(d+1)}2$ entries need as many values of the loss. Here the loss sees only the block $Z$ of $\Gamma$, and the question is which part of the other blocks it feels later. We did not find an answer to this in earlier work, nor the statement that gradient descent needs one number more. The method, the rank of the derivatives of an output along a flow, is that of nonlinear observability in control theory, which [[yang2026spectral]] uses too.
- **What it does not cover.** More than two layers, minibatches and momentum. For an analytic activation that is not affine there is typically no small exact state at all ([[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]]). The lower bound is for summaries that are continuous. For a deeper linear network the function and the kernel do not form a closed state in general. For $f=w_3w_2w_1x$ with one unit in each layer they give the product and the second elementary symmetric function of the $w_i^2$, but the speed of the latter contains the sum of the $w_i^2$.
