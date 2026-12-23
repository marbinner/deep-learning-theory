---
type: result
summary: "With suitable examples one smooth neuron with three or more weights follows any curve of its weights while it is trained by gradient flow. One with 5r+1 weights can follow all solutions of any differential equation in r variables."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: neuron-that-follows-a-flow
models: ["[[Learning a single neuron]]", "[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
independent-of: []
about: ["[[Loss landscape]]", "[[No free lunch theorems]]", "[[Learning a single neuron]]"]
review: draft
---

When a network is trained on a fixed training set by [[Gradient flow (definition)|gradient flow]], its loss falls. Is there any other law that holds for every training set? For the path of training there is none, and [[Learning a single neuron|a single neuron]] is enough to see it. With suitable examples its weights follow any curve that we choose. With a few more weights there are training sets for which the runs from many starts follow all solutions of any given differential equation, also of a chaotic one. In wide networks with an ordinary random start the predictions on a test set can follow any curves.

**The neuron.** It computes $f(x)=\varphi(w\cdot x)$ with the weights $w\in\mathbb{R}^d$. The inputs $x_i\in\mathbb{R}^d$ and the labels $y_i\in\mathbb{R}$ of the examples may be any vectors and numbers. The training follows

$$\dot w=-\nabla\mathcal{L}(w),\qquad \mathcal{L}(w)=\frac12\sum_i\bigl(\varphi(w\cdot x_i)-y_i\bigr)^2 .\tag{1}$$

The activation $\varphi$ is infinitely differentiable. We assume that its derivatives $\varphi^{(k)}(0)$ are not zero for all odd $k$ with finitely many exceptions, or for all even $k$ with finitely many exceptions. This holds for the hyperbolic tangent, the logistic function, the error function, the sine, the softplus function, GELU and SiLU. It does not hold for the ReLU and for polynomials.

A time $T>0$, an accuracy $\varepsilon>0$ and a finite set of examples are given. In statements 1 to 3 we add finitely many *further examples* to the given ones, and the neuron is trained on all of them together.

**1. Any landscape.** Let $Z\subset\mathbb{R}^d$ be compact and contain no two opposite points $w$ and $-w$, so also not the point zero. Let $V$ be a twice continuously differentiable function in a neighbourhood of $Z$. Then there are further examples for which $\mathcal{L}$ and $V$ differ on $Z$ by a constant and at most $\varepsilon$, and their first and second derivatives by at most $\varepsilon$.

**2. Any curve.** Let $d\ge3$. Let $\gamma_1,\ldots,\gamma_q:[0,T]\to\mathbb{R}^d$ be continuous curves. Their starts are not zero, and no two starts are equal or opposite. Then there are further examples such that for each $a$ the run from $\gamma_a(0)$ satisfies

$$\lvert w(t)-\gamma_a(t)\rvert\le\varepsilon\qquad\text{for }0\le t\le T .\tag{2}$$

So the predictions on $d$ linearly independent test inputs can follow any continuous curves in the range of $\varphi$, if $\varphi$ is strictly monotone. For $d=2$ this still holds for one test input $x^\star$ and one start that is not a multiple of it: for each continuous function $h$ with $h(0)=w(0)\cdot x^\star$ there are further examples for which $w(t)\cdot x^\star$ stays within $\varepsilon$ of $h(t)$. For $d=1$ the weight can only move in one direction.

**3. Any differential equation.** Let $F(s,t)$ be a smooth function of $s\in\mathbb{R}^r$ and $t\in\mathbb{R}$ with values in $\mathbb{R}^r$. Let $\mathcal{S}\subset\mathbb{R}^r$ be a compact set of starts from which the solutions of

$$\dot s=F(s,t)\tag{3}$$

exist for $0\le t\le T$. Let the neuron have $d=5r+1$ weights. Then there are a smooth function $E_0:\mathbb{R}^r\to\mathbb{R}^d$, whose first $r$ components are $s$ itself, and further examples with the following property. For every $s_0\in\mathcal{S}$ the first $r$ weights in the run from $E_0(s_0)$ differ from the solution of (3) with $s(0)=s_0$ by at most $\varepsilon$ for $0\le t\le T$, and so do their derivatives with respect to $s_0$.

So near starts separate as they do in (3). Another consequence is that training can compute any function of its start. Let $G$ be a continuous function on $\mathcal{S}$. There are a neuron with $5r+6$ weights, a map from $\mathcal{S}$ to its starts of the same kind and further examples, for which the first $r$ weights hardly change and the next one goes from zero to a number within $\varepsilon$ of $G(s_0)$ in the time $T$.

**4. Networks with one hidden layer.** Let $f(x)=\sum_{j=1}^ma_j\,\varphi(w_j\cdot x)$ with $d\ge3$ and $\varphi(0)=0$. All weights $a_j$ and $w_j$ are trained by gradient flow on the squared loss (1) of this $f$.

(a) Let all $a_j(0)$ and $w_j(0)$ be different from zero, and let no two $w_j(0)$ be equal or opposite. For any continuous curves $\gamma_1,\ldots,\gamma_m$ with $\gamma_j(0)=w_j(0)$ there is a training set for which $\lvert w_j(t)-\gamma_j(t)\rvert\le\varepsilon$ for all $j$ and all $t\in[0,T]$.

(b) Let the $a_j(0)$ be independent normal numbers with mean zero, and let the entries of the $w_j(0)$ be so too, with variances that do not depend on the width $m$. Let $\varphi'$ and $\varphi''$ be bounded. Let $x^\star_1,\ldots,x^\star_q$ be test inputs that are not zero, no two of them on one line through zero. Let $g_1,\ldots,g_q$ be continuous functions on $[0,T]$ with $g_a(0)=0$. Then with a probability that tends to one as $m\to\infty$ there is a training set for which the prediction on each test input $x^\star_a$ has changed at each time $t\in[0,T]$ by $g_a(t)$, up to an error of at most $\varepsilon$.

So every learning curve on a finite test set occurs in wide networks with a usual start. The test error can rise and fall as often as we like, or wait for any time before it falls.

```figure
id: neuron-that-follows-a-given-curve
title: The prediction of a trained neuron follows a function that was chosen before
about: The prediction on one test input during the training of a neuron with three weights and the hyperbolic tangent. The function was chosen first. The training set has 20 given examples with the labels of another neuron and 500 further ones, whose labels were computed for this function. The largest distance is 0.004. The largest label has the size 58 million. The other dots show the training on the 20 given examples alone.
x: time *t* | 0 .. 3
y: prediction on the test input | -1 .. 1
series: chosen function | 0.5 * sin(2 * x) + 0.3 * sin(5 * x)
series: neuron with the further examples | if(x < 0.1, 0, if(x < 0.2, 0.352, if(x < 0.4, 0.582, if(x < 0.5, 0.625, if(x < 0.7, 0.508, if(x < 0.8, 0.327, if(x < 1, 0.194, if(x < 1.1, 0.174, if(x < 1.3, 0.254, if(x < 1.4, 0.348, if(x < 1.6, 0.353, if(x < 1.7, 0.2, if(x < 1.9, -0.094, if(x < 2, -0.436, if(x < 2.2, -0.697, if(x < 2.3, -0.779, if(x < 2.5, -0.661, if(x < 2.6, -0.411, if(x < 2.8, -0.148, if(x < 2.9, 0.021, 0.056)))))))))))))))))))) | dots
series: given examples alone | if(x < 0.1, 0, if(x < 0.2, 0.478, if(x < 0.4, 0.56, if(x < 0.5, 0.6, if(x < 0.7, 0.626, if(x < 0.8, 0.644, if(x < 1, 0.659, if(x < 1.1, 0.67, if(x < 1.3, 0.68, if(x < 1.4, 0.688, if(x < 1.6, 0.695, if(x < 1.7, 0.701, if(x < 1.9, 0.706, if(x < 2, 0.711, if(x < 2.2, 0.715, if(x < 2.3, 0.719, if(x < 2.5, 0.722, if(x < 2.6, 0.726, if(x < 2.8, 0.728, if(x < 2.9, 0.731, 0.733)))))))))))))))))))) | dots
```

> [!notation]
> - $Z$ — a compact set of weights without opposite points.
> - $V$ — a function of the weights that the loss approximates.
> - $T$, $\varepsilon$ — the length of the run and the accuracy.
> - $q$ — the number of given curves.
> - $\gamma_a$ — a given curve in the space of the weights $w$.
> - $h$ — a given function of time for $d=2$.
> - $r$, $s$ — the number of variables of the differential equation, and their values.
> - $F$ — the right side of the differential equation.
> - $\mathcal{S}$ — the set of its starts.
> - $E_0$ — the map from its starts to those of the neuron.
> - $G$ — a function of the start.
> - $a_j$ — the weights to the output in a network with one hidden layer.
> - $g_a$ — the given change of the prediction on the test input $a$.

## Why it works

- **Every landscape is a sum of neurons.** The loss (1) contains the sum of the terms $-y_i\,\varphi(w\cdot x_i)$, in which the labels are free factors. With tiny inputs and huge labels of both signs such sums give every polynomial that has only high powers of the right parity. Away from zero these polynomials approximate every function. The squares $\varphi(w\cdot x_i)^2$ in the loss have no free factors, but for tiny inputs they are nearly constant.
- **A curve that does not meet itself is a downhill path.** We choose a landscape that falls along the curve. In three or more dimensions a small change removes all points where a curve meets itself.
- **A clock and circles.** The solutions of a differential equation may come back to an old point, and a downhill path cannot. So one weight serves as a clock. The gradient takes the steepest path, and which path is steepest depends on lengths. Four more weights for each variable $s_i$ run on two circles with the angles $Nt+s_i$ and $Nt-s_i$, where $N$ is large. Their radii depend on $F_i$. The surface of these points is bent such that the steepest path moves $s_i$ with the speed $F_i$.

## Proof

**Two solutions stay close.** Let $V$ be twice continuously differentiable near a compact set $Z$, and let a solution $\zeta(t)$ of $\dot w=-\nabla V(w)$ for $0\le t\le T$ have at least the distance $\Delta>0$ from the points outside of $Z$. Let $C$ be the largest norm of the second derivative of $V$ on $Z$. If $\lvert\nabla(\mathcal{L}-V)\rvert\le\nu$ on $Z$, then the solution of $\dot w=-\nabla\mathcal{L}(w)$ with the same start satisfies

$$\lvert w(t)-\zeta(t)\rvert\le\nu\,T\exp(CT),\tag{4}$$

as long as the right side is smaller than $\Delta$. This is Gronwall's inequality. It can be used because the straight line from $w(t)$ to $\zeta(t)$ stays in $Z$. If the second derivatives of $\mathcal{L}$ and $V$ differ by at most $\nu$ too, the derivatives of the solutions with respect to the start also come as close as we like for small $\nu$, because they solve the linear equation $\dot J=-\nabla^2\mathcal{L}(w(t))\,J$. All this is uniform for a compact set of starts.

**Statement 1.** We may assume that no examples are given. Otherwise we use the statement for $V-\mathcal{L}_0$, where $\mathcal{L}_0$ is the loss of the given examples.

*Polynomials.* Choose an even number $\kappa\ge2$ and a parity such that $\varphi^{(k)}(0)\ne0$ for all $k\ge\kappa$ with this parity. The function $U(w)=V(w)/\lvert w\rvert^{\kappa}$ is twice continuously differentiable near $Z$. We define it near $-Z$ by $U(-w)=U(w)$ if the parity is even and by $U(-w)=-U(w)$ if it is odd. This is possible because $Z$ and $-Z$ are disjoint and compact. By Weierstrass' theorem there is a polynomial $Q$ that is close to $U$ on $Z\cup(-Z)$ together with its first and second derivatives. The polynomial $\frac12(Q(w)\pm Q(-w))$ with the sign of the parity is at least as close to $U$, so we may assume that $Q$ has the parity itself. Then $P(w)=\lvert w\rvert^{\kappa}Q(w)$ is a polynomial that is close to $V$ on $Z$ together with these derivatives. All its monomials have degrees $k\ge\kappa$ of the chosen parity.

*Powers.* Every homogeneous polynomial of degree $k$ is a linear combination of powers $(u\cdot w)^k$ with vectors $u\in\mathbb{R}^d$. Otherwise a linear functional on these polynomials that is not zero would vanish on all these powers. Its value on $(u\cdot w)^k$ is a polynomial in $u$, whose coefficients are the values of the functional on the monomials, times positive numbers. So the functional would be zero on all monomials. Hence $P(w)=\sum_lc_l(u_l\cdot w)^{k_l}$, a finite sum.

*Neurons.* For one power $k$ choose numbers $\beta_1,\ldots,\beta_{k+1}$ with $\sum_j\beta_jj^i=0$ for $i=0,\ldots,k-1$ and $\sum_j\beta_jj^k=1$. They exist because the matrix with the entries $j^i$ is invertible. By Taylor's formula

$$\frac{k!}{\varphi^{(k)}(0)\,\delta^k}\sum_{j=1}^{k+1}\beta_j\,\varphi(j\delta z)=z^k+O(\delta)\tag{5}$$

for $\delta\to0$, together with the first and second derivatives with respect to $z$, uniformly for bounded $z$. We put $z=u_l\cdot w$ and $k=k_l$ and take for each $l$ and $j$ an example with the input $x=j\delta u_l$ and the label $y=-c_l\,k!\,\beta_j/(\varphi^{(k)}(0)\,\delta^k)$. Then

$$-\sum_iy_i\,\varphi(w\cdot x_i)=P(w)+O(\delta),\qquad \mathcal{L}(w)=\frac12\sum_iy_i^2-\sum_iy_i\,\varphi(w\cdot x_i)+\frac12\sum_i\varphi(w\cdot x_i)^2 .\tag{6}$$

The number of examples does not depend on $\delta$, and their inputs have lengths of at most $O(\delta)$. So the last sum in (6) is a constant plus $O(\delta)$ on $Z$, and its first and second derivatives are $O(\delta)$. A small $\delta$ proves statement 1. $\square$

For statement 4 we note what this construction gives before the squares are added:

(A) *For every $V$ as in statement 1 there are examples for which $-\sum_iy_i\,\varphi(w\cdot x_i)$ differs from $V$ on $Z$ by at most $\varepsilon$, also in the first and second derivatives, and for which $\sum_i\lvert x_i\rvert^2\le\varepsilon$.*

**Functions along curves.** Let $\gamma_1,\ldots,\gamma_q:[0,T]\to\mathbb{R}^d$ be smooth curves with velocities that are never zero, and let all points $\gamma_a(t)$ and $-\gamma_a(t)$, for all $a$ and $t$, be different from each other. Let $v_1,\ldots,v_q$ be smooth functions on $[0,T]$.

(B) *There are a compact set $Z$ without opposite points, which contains a neighbourhood of all curves, and a smooth function $V$ near $Z$ with*

$$V(\gamma_a(t))=v_a(t),\qquad \nabla V(\gamma_a(t))=\frac{v_a'(t)}{\lvert\gamma_a'(t)\rvert^2}\,\gamma_a'(t).\tag{7}$$

The curves and functions can be extended to a slightly longer interval such that all this remains true. Near the curve $a$ each point $w$ has one nearest point $\gamma_a(\sigma(w))$ on it, and $\sigma$ is smooth. From $(w-\gamma_a(\sigma(w)))\cdot\gamma_a'(\sigma(w))=0$ it follows by differentiation that $\nabla\sigma=\gamma_a'/\lvert\gamma_a'\rvert^2$ on the curve. We put $V=v_a\circ\sigma$ there. The compact sets formed by the curves and by their mirror images are disjoint, so narrow closed tubes around the curves form a suitable set $Z$.

If $v_a(t)=-\int_0^t\lvert\gamma_a'\rvert^2$, then $-\nabla V(\gamma_a(t))=\gamma_a'(t)$, and the curves are solutions of $\dot w=-\nabla V(w)$.

(C) *Let $d\ge3$, and let continuous curves $\gamma_a$ satisfy the conditions of statement 2. Then there are polynomial curves with the same starts, as close to them as we like, that satisfy the conditions of (B).*

By Weierstrass' theorem there are polynomial curves $\bar\gamma_a$ near $\gamma_a$ with $\bar\gamma_a(0)=\gamma_a(0)$. We take $\bar\gamma_a(t)+t\,u_a$ with small vectors $u_a\in\mathbb{R}^d$ and show that almost all choices of these vectors are good. A bad choice satisfies one of the following equations.

- The velocity is zero: $u_a=-\bar\gamma_a'(t)$.
- The curve $a$ meets itself at two times $t\ne t'$: $u_a=-(\bar\gamma_a(t)-\bar\gamma_a(t'))/(t-t')$.
- It meets its mirror image: $u_a=-(\bar\gamma_a(t)+\bar\gamma_a(t'))/(t+t')$. Here $t+t'>0$, because $\gamma_a(0)\ne0$.
- It meets another curve $b$ or its mirror image: $u_a=(\pm(\bar\gamma_b(t')+t'u_b)-\bar\gamma_a(t))/t$ if $t>0$. If $t=0$, then $t'>0$, because the starts are not equal or opposite, and the same equation holds with $a$ and $b$ exchanged.

For a fixed $u_b$ the right sides are smooth functions of at most two real numbers. Their values form a set of measure zero in $\mathbb{R}^d$, because $d\ge3$. So the bad choices have measure zero.

**Statement 2.** For $d\ge3$ we choose by (C) curves within $\varepsilon/2$ of the given ones and then $Z$ and $V$ by (B) with $-\nabla V(\gamma_a(t))=\gamma_a'(t)$. Statement 1 gives further examples for which $\nabla\mathcal{L}$ is as close to $\nabla V$ on $Z$ as we like, and (4) completes the proof. If $\varphi$ is strictly monotone, a prediction $\varphi(w\cdot x)$ follows a given curve if $w\cdot x$ does, and $d$ linearly independent test inputs allow any values of the products $w\cdot x$.

Let $d=2$, and let $u$ be the unit vector orthogonal to $x^\star$ with $w(0)\cdot u>0$. Take a polynomial $\bar h$ near $h$ with $\bar h(0)=h(0)$ and the curve

$$\gamma(t)=\frac{\bar h(t)}{\lvert x^\star\rvert^2}\,x^\star+(w(0)\cdot u+t)\,u .\tag{8}$$

It starts at $w(0)$, and $\gamma(t)\cdot x^\star=\bar h(t)$. The product $\gamma(t)\cdot u$ is positive and grows with $t$, so the conditions of (B) hold, and the proof is the same as before. For $d=1$ a solution of $\dot w=-\mathcal{L}'(w)$ cannot pass a point where $\mathcal{L}'$ is zero, so its velocity never changes its sign. $\square$

**Statement 3.** *The surface.* Let $N$ be a large number. We write $w=(s,\tau,\ldots)$ for a point in $\mathbb{R}^{5r+1}$ and define

$$E(s,\tau)=\Bigl(s,\;1+\tau,\;\bigl(\rho_i^+\cos(N\tau+s_i),\;\rho_i^+\sin(N\tau+s_i),\;\rho_i^-\cos(N\tau-s_i),\;\rho_i^-\sin(N\tau-s_i)\bigr)_{i=1}^r\Bigr),\quad \rho_i^\pm=1\mp\frac{3F_i(s,\tau)}{4N}.\tag{9}$$

Let $D\subset\mathbb{R}^r\times(-\frac12,T+\frac12)$ be a bounded open set that contains all points $(s(t),t)$ of the solutions of (3) that start in $\mathcal{S}$, and let $F$ and its derivatives be bounded on $D$. The points $E(s,\tau)$ with $(s,\tau)\in D$ form a surface of dimension $r+1$, which is the graph of a smooth function of $s$ and $\tau$. Near it we define $V$ by $V(E(s,\tau))=-\lambda\tau$ with $\lambda=1+2rN^2$, and we let $V$ be constant on the straight lines orthogonal to the surface. Then $\nabla V$ is tangent to the surface at each of its points, so a solution of $\dot w=-\nabla V(w)$ that starts on the surface stays on it, as long as $(s,\tau)$ stays in $D$.

*The equations on the surface.* Let $w=E(s,\tau)$ be such a solution. The products of $\dot w=-\nabla V$ with the derivatives of $E$ give

$$\frac{\partial E}{\partial s_j}\cdot\dot w=0,\qquad \frac{\partial E}{\partial\tau}\cdot\dot w=\lambda,\qquad \dot w=\sum_l\frac{\partial E}{\partial s_l}\dot s_l+\frac{\partial E}{\partial\tau}\dot\tau .\tag{10}$$

On a circle the derivative of $E$ has a part along the radius and one along the circle, and these are orthogonal. With respect to $\tau$ they are $\mp\frac3{4N}\partial_\tau F_i$ and $N\rho_i^\pm$. With respect to $s_j$ they are $\mp\frac3{4N}\partial_{s_j}F_i$ and $\pm\rho_i^\pm$ for $i=j$, zero for $i\ne j$. So

$$\begin{aligned}
\frac{\partial E}{\partial\tau}\cdot\frac{\partial E}{\partial\tau}&=1+N^2\sum_i\bigl((\rho_i^+)^2+(\rho_i^-)^2\bigr)+O(N^{-2})=\lambda+\tfrac98\lvert F\rvert^2+O(N^{-2}),\\
\frac{\partial E}{\partial s_j}\cdot\frac{\partial E}{\partial\tau}&=N\bigl((\rho_j^+)^2-(\rho_j^-)^2\bigr)+O(N^{-2})=-3F_j+O(N^{-2}),\\
\frac{\partial E}{\partial s_j}\cdot\frac{\partial E}{\partial s_l}&=\delta_{jl}\bigl(1+(\rho_j^+)^2+(\rho_j^-)^2\bigr)+O(N^{-2})=3\delta_{jl}+O(N^{-2}).
\end{aligned}\tag{11}$$

Here $\delta_{jl}$ is one for $j=l$ and zero otherwise. The error terms have derivatives with respect to $s$ and $\tau$ of the same order, uniformly on $D$. The first equations of (10) become $3\dot s-3F\dot\tau=O(N^{-2})(\lvert\dot s\rvert+\lvert\dot\tau\rvert)$, so

$$\dot s=\bigl(F(s,\tau)+O(N^{-2})\bigr)\dot\tau,\qquad \bigl(\lambda+O(1)\bigr)\dot\tau=\lambda,\qquad\text{hence }\ \dot\tau=1+O(N^{-2}).\tag{12}$$

The right sides of these equations for $\dot s$ and $\dot\tau$ converge to $F(s,\tau)$ and $1$ for $N\to\infty$, uniformly on $D$ together with their first derivatives. So their solutions with $\tau(0)=0$ and $s(0)=s_0\in\mathcal{S}$ exist on $[0,T]$ for large $N$, and they and their derivatives with respect to $s_0$ converge to those of (3) with $\tau=t$, uniformly for $s_0\in\mathcal{S}$.

*The end of the proof.* We fix a large $N$ and put $E_0(s)=E(s,0)$. The solutions $E(s(t),\tau(t))$ with $s_0\in\mathcal{S}$ form a compact subset of the surface. Let $Z$ be a compact neighbourhood of it in the space of the weights, so small that $V$ is defined near $Z$ and that the weight $1+\tau$ is positive on $Z$. Then $Z$ contains no opposite points. Statement 1 gives further examples for which $\mathcal{L}-V$ is as small as we like on $Z$, up to a constant and with two derivatives. By (4) and the remark after it the runs from $E_0(s_0)$ and their derivatives with respect to $s_0$ are as close as we like to these solutions.

*A function of the start.* Let $\bar G$ be a polynomial that differs from $G$ by at most $\varepsilon/2$ on $\mathcal{S}$. We use the statement for the $r+1$ variables $(s,s_{r+1})$ with $\dot s=0$ and $\dot s_{r+1}=\bar G(s)/T$, for starts with $s_{r+1}=0$. $\square$

**Statement 4 (a).** By (C) we may assume that the $\gamma_j$ satisfy the conditions of (B). Let $\alpha_j$ be the solution of

$$\alpha_j''=\frac{\lvert\gamma_j'\rvert^2}{\alpha_j},\qquad \alpha_j(0)=a_j(0),\qquad \alpha_j'(0)=0 .\tag{13}$$

If $a_j(0)>0$, it is convex as long as it is positive and starts with the slope zero, so $\alpha_j\ge a_j(0)$, and the solution exists on $[0,T]$. For $a_j(0)<0$ the same holds with the opposite sign. By (B) with $v_j=-\alpha_j'$ there is one function $V$ on a set $Z$ with

$$V(\gamma_j)=-\alpha_j',\qquad \nabla V(\gamma_j)=-\frac{\alpha_j''}{\lvert\gamma_j'\rvert^2}\gamma_j'=-\frac{\gamma_j'}{\alpha_j}\qquad\text{for all }j.\tag{14}$$

So $(\alpha_j,\gamma_j)_{j=1}^m$ is a solution of the gradient flow $\dot a_j=-V(w_j)$, $\dot w_j=-a_j\nabla V(w_j)$ of the function $\sum_ja_jV(w_j)$. We choose examples by (A). The loss is

$$\mathcal{L}=\frac12\sum_iy_i^2+\sum_ja_j\Bigl(-\sum_iy_i\,\varphi(w_j\cdot x_i)\Bigr)+\frac12\sum_if(x_i)^2 .\tag{15}$$

The second sum is close to $\sum_ja_jV(w_j)$, with its first derivatives, for $w_j\in Z$ and bounded $a_j$. Because of $\varphi(0)=0$, the output $f(x_i)$ and its first derivatives with respect to the weights are $O(\lvert x_i\rvert)$. So the gradient of the last sum is $O(\sum_i\lvert x_i\rvert^2)$, and this is small. Now (4) in the space of all weights shows that the weights $w_j$ and $a_j$ follow $\gamma_j$ and $\alpha_j$. $\square$

**Statement 4 (b).** We may assume that the $g_a$ are polynomials. Let $\psi_{ja}=a_j(0)\,\varphi'(w_j(0)\cdot x^\star_a)\,x^\star_a$ be the derivative of the prediction on $x^\star_a$ with respect to $w_j$ at the start, and let $A$ be the $q\times q$ matrix with the entries $\sum_j\psi_{ja}\cdot\psi_{jb}$. By the law of large numbers $A/m$ converges to a matrix $A_\infty$.

*This matrix is positive definite.* If not, there are numbers $\mu_a$, not all zero, with $\sum_a\mu_a\,\varphi'(w\cdot x^\star_a)\,x^\star_a=0$ for almost all and hence for all $w\in\mathbb{R}^d$. We put $w=zu$ with a number $z$ and a vector $u$ and take the derivative of the order $k-1$ at $z=0$. This gives $\sum_a\mu_a\,(u\cdot x^\star_a)^{k-1}x^\star_a=0$ for all large $k$ of one parity. There is a vector $u$ for which the numbers $\lvert u\cdot x^\star_a\rvert$ are all different and not zero, because no two test inputs are on one line through zero. We divide by the largest one among those with $\mu_a\ne0$, to the power $k-1$, and let $k$ grow within the parity. Only this term remains, so its $\mu_a$ is zero, which is a contradiction.

*The curves.* Let $\mu(t)=A^{-1}g(t)$ and

$$\gamma_j(t)=w_j(0)+\sum_a\mu_a(t)\,\psi_{ja}.\tag{16}$$

In first order in $\gamma_j-w_j(0)$ the predictions then change exactly by $\sum_b A_{ab}\,\mu_b=g_a$. We show that the rest is small. In the following $C$ stands for constants that do not depend on $m$, and all statements hold with a probability that tends to one. The numbers $\mu_a$ and their derivatives are at most $C/m$, so $\lvert\gamma_j-w_j(0)\rvert$ and $\lvert\gamma_j'\rvert$ are at most $C\lvert a_j(0)\rvert/m$. By (13) and $\lvert \alpha_j\rvert\ge\lvert a_j(0)\rvert$ the weights $\alpha_j$ change by at most $C\lvert a_j(0)\rvert/m^2$. Since $\varphi''$ is bounded and $\lvert\varphi(z)\rvert\le C\lvert z\rvert$, the predictions of the network with the weights $(\alpha_j,\gamma_j)$ change by $g_a$ up to

$$\frac C{m^2}\sum_{j=1}^m\Bigl(\lvert a_j(0)\rvert^3+\lvert a_j(0)\rvert\bigl(\lvert w_j(0)\rvert+\lvert a_j(0)\rvert\bigr)\Bigr)\le\frac Cm .\tag{17}$$

Almost surely the starts satisfy the conditions of (a). For a fixed large $m$ we change the $\gamma_j$ into $\gamma_j+tu_j$ with tiny $u_j$ as in (C). The $\alpha_j$ then change little too, because (13) depends continuously on $\gamma_j'$. The proof of (a) gives a training set for which all weights follow these curves as closely as we like, and with them the predictions. $\square$

> [!notation]
> - $\zeta$, $J$ — a solution for $V$, and the derivative of a solution with respect to its start.
> - $\Delta$, $C$, $\nu$ — a distance, a bound that may differ from place to place, and a small number.
> - $\mathcal{L}_0$ — the loss of the given examples.
> - $\kappa$ — the smallest degree of the polynomials, an even number.
> - $U$, $Q$, $P$ — the function $V$ divided by a power of the length, a polynomial near it, and the polynomial near $V$.
> - $u$, $c_l$ — vectors in the space of the weights, and factors of powers.
> - $\beta_j$, $\delta$ — the factors in the finite difference, and the scale of the inputs. $\delta_{jl}$ is one for $j=l$ and zero otherwise.
> - $z$ — a real number.
> - $v_a$ — a given function along the curve $a$.
> - $N$ — the number of turns of the circles in the time $2\pi$.
> - $\tau$ — the clock.
> - $E$, $\rho_i^\pm$ — the surface, and the radii of the two circles for the variable $i$.
> - $D$ — a set of pairs $(s,\tau)$.
> - $\alpha_j$ — the weights to the output that belong to the given curves.
> - $\psi_{ja}$, $A$ — the derivatives of the predictions at the start, and the matrix of their products.
> - $\mu_a$ — factors for the test inputs.

## Remarks

- **What it means.** Statements on the path of training are made in many papers: that the test error falls before it rises, that a network learns simple things first, that a curve has one sudden drop, that the weights stay near a line. By the theorem no such statement can hold for all training sets, not even for a neuron. It needs an assumption on the data, and one can ask of each such result where this assumption enters. The [[No free lunch theorems]] say something similar about what is learned. Here it is about the way there.
- **What remains true for all data.** The loss falls, at the rate $\lvert\nabla\mathcal{L}\rvert^2$. So a run never returns to a point that it has left, and the starts in statement 2 have to be different. The time $T$ is also needed. On a run that stays bounded for all times the velocity tends to zero, because the integral of its square is finite. So a neuron can follow a chaotic flow for any time that we choose in advance, but not forever.
- **What it does not mean.** The training sets are made for the purpose. The proof uses tiny inputs and huge labels of both signs that nearly cancel, and the labels grow quickly if $\varepsilon$ gets small. The experiment has labels up to 58 million. Nothing is said about usual data. The theorem shows what cannot be excluded without a look at the data, and not what happens.
- **Gradient descent.** For a fixed training set, [[Gradient descent (definition)|gradient descent]] with a small enough learning rate $\eta$ stays as close to the flow as we like up to the time $T$, because it is Euler's method. So all statements hold for it too, with $T/\eta$ steps. Weight decay, or any other smooth term that depends only on the weights, can be added to $\mathcal{L}_0$ in statements 1 to 3.
- **Starts nearby.** The runs depend continuously on their start. So the same training set works for all starts in a small ball around $\gamma_a(0)$, with an error of $2\varepsilon$, and hence with a positive probability for a random start.
- **The number of weights in statement 3.** We do not know the smallest one. The graph of a clock needs $r+1$ weights, and the circles add four for each variable. The general theorem on embeddings of surfaces with given lengths would need a number of weights that grows with $r^2$ ([[tao2017universality]], Remark 2.3).
- **What is not covered.** The ReLU does not satisfy the condition on $\varphi$. A logistic neuron with the [[Cross-entropy loss|cross-entropy]] in place of the squared loss has a convex loss ([[auer1995exponentially]]), so nothing like statement 1 holds for it.
- **Experiment.** The neuron of the figure has the weights $w_1$, a clock and a weight that stays near one, and its prediction on the test input $(1,0,0)$ is $\tanh w_1$. In a network with three hidden units all first weights follow given functions with an error of 0.002. For statement 3 a neuron with 16 weights and the activation $\sin z+\cos z$ follows the flow $\dot s_1=\sqrt3\sin s_3+\cos s_2$, $\dot s_2=\sqrt2\sin s_1+\sqrt3\cos s_3$, $\dot s_3=\sin s_2+\sqrt2\cos s_1$, which has chaotic solutions. Its 1078 examples are given by formulas and not by a fit. The runs from five starts stay within 0.008 of the solutions for the time 10. Two starts at a distance of $10^{-4}$ separate by the factor 102, in the flow by the factor 103.

## What is known

- **The landscape of a neuron.** [[auer1995exponentially]] construct training sets for which the squared loss of one neuron has exponentially many local minima. Statement 1 gives any landscape on sets without opposite points. Its main step, that sums of functions $\varphi(w\cdot x)$ approximate all functions with their derivatives, is a standard fact on neural networks (for the values see [[pinkus1999approximation]]), used here with the weights and the inputs exchanged.
- **Patterns in the loss of large networks.** For any data, the loss of a large enough network has a section with a given low dimension on which it looks like any given pattern ([[czarnecki2019deep]]). There the weights outside of the section are chosen, and the training can leave the section.
- **Training as computation.** [[welper2020universality]] extends a network by a specially built part such that its training carries out a given algorithm. [[abbe2020polytime]] build networks for which SGD learns whatever some efficient algorithm learns. In both the network is designed, and here the network is given and the data is designed.
- **Flows in potentials.** [[tao2017universality]] shows which flows can be found inside the motion $\ddot u=-\nabla V(u)$ of a particle, and that such a motion can carry out any computation. The proof of statement 3 uses the same idea, to find a surface with prescribed lengths and to extend a function from it. The clock removes the condition that is needed there.
- **What is new here**, as far as we could find: that the training set alone can make an ordinary neuron or an ordinary network with one hidden layer follow any curves or any differential equation, and the explicit surface (9). The search covered machine learning and dynamical systems, and it can have missed something.
