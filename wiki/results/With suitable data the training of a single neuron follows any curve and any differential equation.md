---
type: result
summary: "For a chosen time and up to a small error, a tanh neuron follows any curve of its three or more weights if its training set is made for it. With 5r+1 weights it follows any differential equation in r variables, even with only two labels."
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

When a network is trained on a fixed training set by [[Gradient flow (definition)|gradient flow]], its loss falls. Does the path of its weights obey any other law for every training set? Up to a time that is fixed in advance and up to a small error it does not, and [[Learning a single neuron|a single neuron]] with three weights is enough to see it. With suitable examples its weights follow any curve that we choose. With more weights a neuron can solve any differential equation, also a chaotic one: the starting point is put into the weights at the start, and the equation is put into the training set. For the hyperbolic tangent and most other smooth activations the labels $-1$ and $1$ are enough for all differential equations and for all curves on one side of zero, at the price of a much longer training.

**The neuron.** It computes $f(x)=\varphi(w\cdot x)$ with the weights $w\in\mathbb{R}^d$ and has no bias. The inputs $x_i\in\mathbb{R}^d$ and the labels $y_i\in\mathbb{R}$ of the examples may be any vectors and numbers. The training follows

$$\dot w=-\nabla\mathcal{L}(w),\qquad \mathcal{L}(w)=\frac12\sum_i\bigl(\varphi(w\cdot x_i)-y_i\bigr)^2 .\tag{1}$$

The activation $\varphi$ is infinitely differentiable. We assume that its derivatives $\varphi^{(k)}(0)$ are not zero for all odd $k$ with finitely many exceptions, or for all even $k$ with finitely many exceptions. This holds for the hyperbolic tangent, the logistic function, the error function, the sine, the softplus function, GELU and SiLU. It does not hold for the ReLU and for polynomials.

A time $T>0$, an accuracy $\varepsilon>0$ and a finite set of examples are given. In statements 1 to 3 we add finitely many *further examples* to the given ones, and the neuron is trained on all of them together.

**1. Any landscape.** Let $Z\subset\mathbb{R}^d$ be compact and contain no two opposite points $w$ and $-w$, so also not the point zero. Let $V$ be a twice continuously differentiable function in a neighbourhood of $Z$. Then there are further examples for which the loss $\mathcal{L}$ is on $Z$ within $\varepsilon$ of $V$ plus a constant, and its first and second derivatives are within $\varepsilon$ of those of $V$. The constant can be very large. It has no effect on the training.

**2. Any curve.** Let $d\ge3$. Let $\gamma_1,\ldots,\gamma_q:[0,T]\to\mathbb{R}^d$ be continuous curves. Their starts are not zero, and no two starts are equal or opposite. Then there are further examples such that for each $l$ the run from $\gamma_l(0)$ satisfies

$$\lvert w(t)-\gamma_l(t)\rvert\le\varepsilon\qquad\text{for }0\le t\le T .\tag{2}$$

So for a given start $w(0)\ne0$ and a strictly monotone $\varphi$, the predictions on $d$ linearly independent test inputs can follow, up to a small error, any continuous curves in the range of $\varphi$ that begin at the predictions of the untrained neuron. For $d=2$ this still holds for one test input $x^\star\ne0$ and one start $w(0)\ne0$: for each continuous function $h$ with $h(0)=w(0)\cdot x^\star$ there are further examples for which $w(t)\cdot x^\star$ stays within $\varepsilon$ of $h(t)$. For $d=1$ the weight can only move in one direction.

**3. Any differential equation.** Let $F(s,t)$ be a smooth function of $s\in\mathbb{R}^r$ and $t\in\mathbb{R}$ with values in $\mathbb{R}^r$. Let $\mathcal{S}\subset\mathbb{R}^r$ be a compact set of starts from which the solutions of

$$\dot s=F(s,t)\tag{3}$$

exist for $0\le t\le T$. Let the neuron have $d=5r+1$ weights and the start

$$E_0(s)=\bigl(s,\;1,\;(\cos s_i,\;\sin s_i,\;\cos s_i,\;-\sin s_i)_{i=1}^r\bigr).\tag{4}$$

Then there are further examples with the following property. For every $s_0\in\mathcal{S}$ the first $r$ weights in the run from $E_0(s_0)$ differ from the solution of (3) with $s(0)=s_0$ by at most $\varepsilon$ for $0\le t\le T$, and so do their derivatives with respect to $s_0$.

The map $E_0$ is the same for all differential equations. Only the training set depends on $F$. Near starts separate as they do in (3).

The training can also compute any continuous function $G:\mathcal{S}\to\mathbb{R}$ of its start. We use the statement for $r+1$ variables, so for a neuron with $5r+6$ weights that starts from $E_0(s_0,0)$ with $s_0\in\mathcal{S}$. This start does not depend on $G$. There are further examples for which the weight number $r+1$ is within $\varepsilon$ of $G(s_0)$ at the time $T$, for all $s_0\in\mathcal{S}$. For $r=1$ this is a neuron with 11 weights. The set $\mathcal{S}$ can be a finite set of numbers that stand for texts or bit strings, so the training of this neuron can compute any function with finitely many inputs. The function is then stored in the training set.

**4. Two labels.** The proof of statement 1 uses huge labels. For many activations they are not needed. Let $\varphi(z)$ have a finite limit for $z\to\infty$ or for $z\to-\infty$, and let $z\,\varphi'(z)$ tend to zero there. Let $\bar y$ be the mean of $\varphi(0)$ and this limit, and let $y_-<\bar y<y_+$ be two numbers. In the list above this covers all activations except the sine, and for these one can take $y_-=-1$ and $y_+=1$, because $\lvert\bar y\rvert\le\frac34$. Let $V$ and $Z$ be as in statement 1, and let there be a vector $u$ with $w\cdot u>0$ for all $w\in Z$. We call this an open half-space.

Then there are a number $c>0$ and a probability distribution of examples $(x,y)$ with bounded inputs $x$ and labels $y\in\{y_-,y_+\}$ for which the expected loss

$$\mathcal{L}(w)=\tfrac12\,\mathbb{E}\bigl(\varphi(w\cdot x)-y\bigr)^2\tag{5}$$

is equal to $c\,V$ up to a constant and a small error: on $Z$ the function $\mathcal{L}/c$ is within $\varepsilon$ of $V$ plus a constant, and its first and second derivatives are within $\varepsilon$ of those of $V$. The number $c$ and the bound for the inputs depend on $V$, $Z$ and $\varepsilon$. One can choose the distribution such that $y$ is a function of $x$. The same holds for the mean loss of $n$ independent examples from this distribution, with a probability that tends to one for $n\to\infty$.

So with such data the neuron follows the differential equations of statement 3, and the curves of statement 2 if they all lie in one open half-space. No other examples are given here, and the training takes longer: the weights reach at the time $t/c$ the point that they reach at the time $t$ in these statements. The run may be gradient flow on the expected loss, or on the mean loss of a large sample. It may also be one-pass [[Stochastic gradient descent (definition)|SGD]], which uses a new example from the distribution in each step: with the learning rate $\eta$ its weights after $t/(c\eta)$ steps are within $\varepsilon$ of $\gamma_l(t)$ for all $t\in[0,T]$, with a probability that tends to one for $\eta\to0$. The price is the long training time, because $c$ is small.

**5. Networks with one hidden layer.** Let $f(x)=\sum_{j=1}^ma_j\,\varphi(w_j\cdot x)$ with $d\ge3$ and $\varphi(0)=0$. All weights $a_j$ and $w_j$ are trained by gradient flow on the squared loss (1) of this $f$. Let all $a_j(0)$ and $w_j(0)$ be different from zero, and let no two $w_j(0)$ be equal or opposite. For any continuous curves $\gamma_1,\ldots,\gamma_m$ with $\gamma_j(0)=w_j(0)$ there is a training set for which $\lvert w_j(t)-\gamma_j(t)\rvert\le\varepsilon$ for all $j$ and all $t\in[0,T]$. The weights $a_j$ are not prescribed. They keep their signs, and their absolute values do not fall below those at the start by more than $\varepsilon$.

```figure
id: neuron-that-follows-a-given-curve
title: One neuron, the same inputs, and two rules for the labels
about: The prediction on one test input during the training of a neuron with three weights and the hyperbolic tangent. Two functions of time were chosen first. For each one a rule was made that says with which probability the label of an input is 1 and not 0. There are 2928 inputs, and the probability differs from one half for 552 of them. The neuron is trained by gradient flow on the expected loss, so with the probabilities in place of random labels. The time is divided by 130 million. The inputs, the start and this factor are the same for both runs. The largest distance between a run and its function is 0.004.
x: time *t* | 0 .. 3
y: prediction on the test input | -1 .. 1
series: first function | 0.6 * sin(3 * x) | grey
series: second function | 0.9 * (1 / (1 + exp(12 - 6 * x)) - 1 / (1 + exp(12))) / (1 - 1 / (1 + exp(12))) | grey
series: neuron with the first labels | if(x < 0.075, 0, if(x < 0.225, 0.261, if(x < 0.375, 0.47, if(x < 0.525, 0.585, if(x < 0.675, 0.585, if(x < 0.825, 0.467, if(x < 0.975, 0.257, if(x < 1.12, -0.005, if(x < 1.27, -0.266, if(x < 1.42, -0.473, if(x < 1.57, -0.587, if(x < 1.72, -0.583, if(x < 1.87, -0.465, if(x < 2.02, -0.253, if(x < 2.18, 0.01, if(x < 2.33, 0.268, if(x < 2.48, 0.476, if(x < 2.62, 0.586, if(x < 2.77, 0.579, if(x < 2.93, 0.459, 0.244)))))))))))))))))))) | dots
series: neuron with the second labels | if(x < 0.075, 0, if(x < 0.225, 0, if(x < 0.375, -0.001, if(x < 0.525, 0, if(x < 0.675, 0.001, if(x < 0.825, 0.003, if(x < 0.975, 0.004, if(x < 1.12, 0.005, if(x < 1.27, 0.008, if(x < 1.42, 0.017, if(x < 1.57, 0.042, if(x < 1.72, 0.1, if(x < 1.87, 0.21, if(x < 2.02, 0.383, if(x < 2.18, 0.581, if(x < 2.33, 0.736, if(x < 2.48, 0.825, if(x < 2.62, 0.868, if(x < 2.77, 0.887, if(x < 2.93, 0.895, 0.898)))))))))))))))))))) | dots
```

> [!notation]
> - $Z$ — a compact set of weights without opposite points.
> - $V$ — a function of the weights that the loss approximates.
> - $T$, $\varepsilon$ — the length of the run and the accuracy.
> - $q$ — the number of given curves.
> - $\gamma_l$ — a given curve in the space of the weights $w$.
> - $h$ — a given function of time for $d=2$.
> - $r$, $s$ — the number of variables of the differential equation, and their values.
> - $F$ — the right side of the differential equation.
> - $\mathcal{S}$ — the set of its starts.
> - $E_0$ — the map from its starts to those of the neuron.
> - $G$ — a function of the start.
> - $\bar y$, $y_-$, $y_+$ — the mean of $\varphi(0)$ and the limit of $\varphi$, and the two labels.
> - $c$ — the size of the loss in statement 4.
> - $a_j$ — the weights to the output in a network with one hidden layer.

## Why it works

- **Every landscape is a sum of neurons.** The loss (1) contains the sum of the terms $-y_i\,\varphi(w\cdot x_i)$, in which the labels are free factors. With tiny inputs and huge labels of both signs such sums give every polynomial that has only high even powers, or only high odd powers, depending on $\varphi$. On a set without opposite points these polynomials approximate every function. The squares $\varphi(w\cdot x_i)^2$ in the loss have no free factors, but for tiny inputs they are nearly constant.
- **A flat landscape from bounded labels.** Take inputs whose lengths lie between a very small and a very large number, such that the logarithm of the length is uniformly distributed. If all weights are multiplied by a number, this only shifts the logarithms. So the loss can change only through the shortest and the longest inputs. The output is $\varphi(0)$ for the shortest and the limit of $\varphi$ for the longest, and both give the same loss if the labels have the mean $\bar y$, the middle of the two. So the loss does not depend on the weights. On this flat ground a small change of the label probabilities makes any landscape. It is shallow, and the training is slow, but its paths are the wanted ones.
- **A curve that does not meet itself is a downhill path.** We choose a landscape that falls along the curve. In three or more dimensions a small change removes all points where a curve meets itself or its mirror image.
- **A clock and circles.** The solutions of a differential equation may come back to an old point, and a downhill path cannot. So one weight serves as a clock. Four more weights for each variable $s_i$ run on two circles with the angles $N\tau+s_i$ and $N\tau-s_i$, where $\tau$ is the clock and $N$ is large. The function falls only with the clock, and the gradient flow takes the direction in which the clock gains most for the length of the way. So among all motions on the surface of these points for which the clock has the speed one, it is the slowest. For one variable the squared speed is $1+\dot s^2+(\rho^+)^2(N+\dot s)^2+(\rho^-)^2(N-\dot s)^2$ up to small terms, where $\rho^\pm$ are the radii of the circles. With $\rho^\pm=1\mp\frac{3F}{4N}$ this is $3(\dot s-F)^2$ plus terms without $\dot s$. So the slowest motion has $\dot s=F$.

## Proof

**Two solutions stay close.** Let $V$ be twice continuously differentiable near a compact set $Z$, and let a solution $\zeta(t)$ of $\dot w=-\nabla V(w)$ for $0\le t\le T$ have at least the distance $\Delta>0$ from the points outside of $Z$. Let $C$ be the largest norm of the second derivative of $V$ on $Z$. If $\lvert\nabla(\mathcal{L}-V)\rvert\le\nu$ on $Z$, then the solution of $\dot w=-\nabla\mathcal{L}(w)$ with the same start satisfies

$$\lvert w(t)-\zeta(t)\rvert\le\nu\,T\exp(CT),\tag{6}$$

as long as the right side is smaller than $\Delta$. This is Gronwall's inequality. It can be used because the straight line from $w(t)$ to $\zeta(t)$ stays in $Z$. If the second derivatives of $\mathcal{L}$ and $V$ differ by at most $\nu$ too, the derivatives of the solutions with respect to the start also come as close as we like for small $\nu$, because they solve the linear equation $\dot J=-\nabla^2\mathcal{L}(w(t))\,J$. All this is uniform for a compact set of starts.

**Statement 1.** We may assume that no examples are given. Otherwise we use the statement for $V-\mathcal{L}_0$, where $\mathcal{L}_0$ is the loss of the given examples.

*Polynomials.* Choose an even number $\kappa\ge2$ and a parity such that $\varphi^{(k)}(0)\ne0$ for all $k\ge\kappa$ with this parity. The function $U(w)=V(w)/\lvert w\rvert^{\kappa}$ is twice continuously differentiable near $Z$. We define it near $-Z$ by $U(-w)=U(w)$ if the parity is even and by $U(-w)=-U(w)$ if it is odd. This is possible because $Z$ and $-Z$ are disjoint and compact. By the version of Weierstrass' theorem with derivatives there is a polynomial $Q$ that is close to $U$ on $Z\cup(-Z)$ together with its first and second derivatives. (Multiply $U$ by a smooth function that is one near $Z\cup(-Z)$ and zero farther away, and convolve it with polynomials that approximate a narrow kernel.) The polynomial $\frac12(Q(w)\pm Q(-w))$ with the sign of the parity is at least as close to $U$, so we may assume that $Q$ has the parity itself. Then $P(w)=\lvert w\rvert^{\kappa}Q(w)$ is a polynomial that is close to $V$ on $Z$ together with these derivatives. All its monomials have degrees $k\ge\kappa$ of the chosen parity.

*Powers.* Let $\Gamma\subset\mathbb{R}^d$ be an open cone, which means an open set that contains with each $u$ also all $zu$ with $z>0$. For statement 1 it is $\mathbb{R}^d$. Every homogeneous polynomial of degree $k$ is a linear combination of powers $(u\cdot w)^k$ with vectors $u\in\Gamma$. Otherwise a linear functional on these polynomials that is not zero would vanish on all these powers. Its value on $(u\cdot w)^k$ is a polynomial in $u$, whose coefficients are the values of the functional on the monomials, times positive numbers. It vanishes on an open set, so all its coefficients are zero, and the functional is zero on all monomials. Hence $P(w)=\sum_l\mu_l\,(u_l\cdot w)^{k_l}$, a finite sum with $u_l\in\Gamma$.

*Neurons.* For one power $k$ choose numbers $\beta_1,\ldots,\beta_{k+1}$ with $\sum_j\beta_jj^i=0$ for $i=0,\ldots,k-1$ and $\sum_j\beta_jj^k=1$. They exist because the matrix with the entries $j^i$ is invertible. By Taylor's formula

$$\frac{k!}{\varphi^{(k)}(0)\,\delta^k}\sum_{j=1}^{k+1}\beta_j\,\varphi(j\delta z)=z^k+O(\delta)\tag{7}$$

for $\delta\to0$, together with the first and second derivatives with respect to $z$, uniformly for bounded $z$. We put $z=u_l\cdot w$ and $k=k_l$ and take for each $l$ and $j$ an example with the input $x=j\delta u_l$ and the label $y=-\mu_l\,k!\,\beta_j/(\varphi^{(k)}(0)\,\delta^k)$. Then

$$-\sum_iy_i\,\varphi(w\cdot x_i)=P(w)+O(\delta),\qquad \mathcal{L}(w)=\frac12\sum_iy_i^2-\sum_iy_i\,\varphi(w\cdot x_i)+\frac12\sum_i\varphi(w\cdot x_i)^2 .\tag{8}$$

The number of examples does not depend on $\delta$, and their inputs have lengths of at most $O(\delta)$. So the last sum in (8) is a constant plus $O(\delta)$ on $Z$, and its first and second derivatives are $O(\delta)$. A small $\delta$ proves statement 1. $\square$

For statements 4 and 5 we note what this construction gives before the squares are added:

(A) *Let $V$ and $Z$ be as in statement 1, and let $\Gamma$ be an open cone. There are examples with inputs in $\Gamma$ for which $-\sum_iy_i\,\varphi(w\cdot x_i)$ differs from $V$ on $Z$ by at most $\varepsilon$, also in the first and second derivatives, and for which $\sum_i\lvert x_i\rvert^2\le\varepsilon$.*

**Functions along curves.** Let $\gamma_1,\ldots,\gamma_q:[0,T]\to\mathbb{R}^d$ be smooth curves with velocities that are never zero, and let all points $\gamma_l(t)$ and $-\gamma_l(t)$, for all $l$ and $t$, be different from each other. Let $v_1,\ldots,v_q$ be smooth functions on $[0,T]$.

(B) *There are a compact set $Z$ without opposite points, which contains a neighbourhood of all curves, and a smooth function $V$ near $Z$ with*

$$V(\gamma_l(t))=v_l(t),\qquad \nabla V(\gamma_l(t))=\frac{v_l'(t)}{\lvert\gamma_l'(t)\rvert^2}\,\gamma_l'(t).\tag{9}$$

The curves and functions can be extended to a slightly longer interval such that all this remains true. Each point $w$ near the original curve $l$ has one nearest point $\gamma_l(\sigma(w))$ on the extended curve. It is not an end point, and $\sigma$ is smooth. From $(w-\gamma_l(\sigma(w)))\cdot\gamma_l'(\sigma(w))=0$ it follows by differentiation that $\nabla\sigma=\gamma_l'/\lvert\gamma_l'\rvert^2$ on the curve. We put $V=v_l\circ\sigma$ there. The compact sets formed by the curves and by their mirror images are disjoint, so narrow closed tubes around the curves form a suitable set $Z$.

If $v_l(t)=-\int_0^t\lvert\gamma_l'\rvert^2$, then $-\nabla V(\gamma_l(t))=\gamma_l'(t)$, and the curves are solutions of $\dot w=-\nabla V(w)$.

(C) *Let $d\ge3$, and let continuous curves $\gamma_l$ satisfy the conditions of statement 2. Then there are polynomial curves with the same starts, as close to them as we like, that satisfy the conditions of (B).*

By Weierstrass' theorem there are polynomial curves $\bar\gamma_l$ near $\gamma_l$ with $\bar\gamma_l(0)=\gamma_l(0)$. We take $\bar\gamma_l(t)+t\,u_l$ with small vectors $u_l\in\mathbb{R}^d$ and show that almost all choices of these vectors are good. A bad choice satisfies one of the following equations.

- The velocity is zero: $u_l=-\bar\gamma_l'(t)$.
- The curve $l$ meets itself at two times $t\ne t'$: $u_l=-(\bar\gamma_l(t)-\bar\gamma_l(t'))/(t-t')$.
- It meets its mirror image: $u_l=-(\bar\gamma_l(t)+\bar\gamma_l(t'))/(t+t')$. Here $t+t'>0$, because $\gamma_l(0)\ne0$.
- It meets another curve $l'$ or its mirror image: $u_l=(\pm(\bar\gamma_{l'}(t')+t'u_{l'})-\bar\gamma_l(t))/t$ if $t>0$. If $t=0$, then $t'>0$, because the starts are not equal or opposite, and the same equation holds with $l$ and $l'$ exchanged.

For a fixed $u_{l'}$ the right sides are smooth functions of at most two real numbers. Their values form a set of measure zero in $\mathbb{R}^d$, because $d\ge3$. So the bad choices have measure zero.

**Statement 2.** For $d\ge3$ we choose by (C) curves within $\varepsilon/2$ of the given ones and then $Z$ and $V$ by (B) with $-\nabla V(\gamma_l(t))=\gamma_l'(t)$. Statement 1 gives further examples for which $\nabla\mathcal{L}$ is as close to $\nabla V$ on $Z$ as we like, and (6) completes the proof. If $\varphi$ is strictly monotone, a prediction $\varphi(w\cdot x)$ follows a given curve if $w\cdot x$ does, and $d$ linearly independent test inputs allow any values of the products $w\cdot x$.

Let $d=2$, and let $u$ be a unit vector orthogonal to $x^\star$ with $w(0)\cdot u\ge0$. Take a polynomial $\bar h$ near $h$ with $\bar h(0)=h(0)$ and the curve

$$\gamma(t)=\frac{\bar h(t)}{\lvert x^\star\rvert^2}\,x^\star+(w(0)\cdot u+t)\,u .\tag{10}$$

It starts at $w(0)$, and $\gamma(t)\cdot x^\star=\bar h(t)$. The product $\gamma(t)\cdot u$ grows with $t$ and is not negative. So two points of the curve are never equal, and two could be opposite only for $t=t'=0$, which $w(0)\ne0$ excludes. The conditions of (B) hold, and the proof is the same as before. For $d=1$ a solution of $\dot w=-\mathcal{L}'(w)$ cannot pass a point where $\mathcal{L}'$ is zero, so its velocity never changes its sign. $\square$

**Statement 3.** *A right side that starts at zero.* Let $\chi(t)=1-\exp(-(\omega t)^2)$ with a large number $\omega$. Since the integral of $1-\chi$ over all $t\ge0$ is less than $1/\omega$, the solutions of $\dot s=\chi(t)F(s,t)$ and their derivatives with respect to the start converge to those of (3) for $\omega\to\infty$, uniformly for $s_0\in\mathcal{S}$, by Gronwall's inequality. So we may take $\chi F$ with a large $\omega$ in place of $F$ and assume that $F(s,0)=0$ for all $s$.

*The surface.* Let $N$ be a large number. We write $w=(s,\tau,\ldots)$ for a point in $\mathbb{R}^{5r+1}$ and define

$$E(s,\tau)=\Bigl(s,\;1+\tau,\;\bigl(\rho_i^+\cos(N\tau+s_i),\;\rho_i^+\sin(N\tau+s_i),\;\rho_i^-\cos(N\tau-s_i),\;\rho_i^-\sin(N\tau-s_i)\bigr)_{i=1}^r\Bigr),\quad \rho_i^\pm=1\mp\frac{3F_i(s,\tau)}{4N}.\tag{11}$$

For $\tau=0$ the radii are one, so $E(s,0)=E_0(s)$ from (4). Let $D\subset\mathbb{R}^r\times(-\frac12,T+\frac12)$ be a bounded open set that contains all points $(s(t),t)$ of the solutions of (3) that start in $\mathcal{S}$, and let $F$ and its derivatives be bounded on $D$. The points $E(s,\tau)$ with $(s,\tau)\in D$ form a surface of dimension $r+1$, which is the graph of a smooth function of $s$ and $\tau$. Near it we define $V$ by $V(E(s,\tau))=-\Lambda\tau$ with $\Lambda=1+2rN^2$, and we let $V$ be constant on the straight lines orthogonal to the surface. Then $\nabla V$ is tangent to the surface at each of its points, so a solution of $\dot w=-\nabla V(w)$ that starts on the surface stays on it, as long as $(s,\tau)$ stays in $D$.

*The equations on the surface.* Let $w=E(s,\tau)$ be such a solution. The products of $\dot w=-\nabla V$ with the derivatives of $E$ give

$$\frac{\partial E}{\partial s_j}\cdot\dot w=0,\qquad \frac{\partial E}{\partial\tau}\cdot\dot w=\Lambda,\qquad \dot w=\sum_l\frac{\partial E}{\partial s_l}\dot s_l+\frac{\partial E}{\partial\tau}\dot\tau .\tag{12}$$

On a circle the derivative of $E$ has a part along the radius and one along the circle, and these are orthogonal. With respect to $\tau$ they are $\mp\frac3{4N}\partial_\tau F_i$ and $N\rho_i^\pm$. With respect to $s_j$ the part along the radius is $\mp\frac3{4N}\partial_{s_j}F_i$, and the part along the circle is $\pm\rho_i^\pm$ for $i=j$ and zero for $i\ne j$. So

$$\begin{aligned}
\frac{\partial E}{\partial\tau}\cdot\frac{\partial E}{\partial\tau}&=1+N^2\sum_i\bigl((\rho_i^+)^2+(\rho_i^-)^2\bigr)+O(N^{-2})=\Lambda+\tfrac98\lvert F\rvert^2+O(N^{-2}),\\
\frac{\partial E}{\partial s_j}\cdot\frac{\partial E}{\partial\tau}&=N\bigl((\rho_j^+)^2-(\rho_j^-)^2\bigr)+O(N^{-2})=-3F_j+O(N^{-2}),\\
\frac{\partial E}{\partial s_j}\cdot\frac{\partial E}{\partial s_l}&=\mathbf 1_{j=l}\bigl(1+(\rho_j^+)^2+(\rho_j^-)^2\bigr)+O(N^{-2})=3\cdot\mathbf 1_{j=l}+O(N^{-2}).
\end{aligned}\tag{13}$$

Here $\mathbf 1_{j=l}$ is one for $j=l$ and zero otherwise. The error terms are $\frac9{8N^2}$ times products of $F$ and its first derivatives, so their derivatives with respect to $s$ and $\tau$ have the same order, uniformly on $D$. The first equations of (12) become $3\dot s-3F\dot\tau=O(N^{-2})(\lvert\dot s\rvert+\lvert\dot\tau\rvert)$, so

$$\dot s=\bigl(F(s,\tau)+O(N^{-2})\bigr)\dot\tau,\qquad \bigl(\Lambda+O(1)\bigr)\dot\tau=\Lambda,\qquad\text{hence }\ \dot\tau=1+O(N^{-2}).\tag{14}$$

The right sides of these equations for $\dot s$ and $\dot\tau$ converge to $F(s,\tau)$ and $1$ for $N\to\infty$, uniformly on $D$ together with their first derivatives. So their solutions with $\tau(0)=0$ and $s(0)=s_0\in\mathcal{S}$ exist on $[0,T]$ for large $N$, and they and their derivatives with respect to $s_0$ converge to those of (3) with $\tau=t$, uniformly for $s_0\in\mathcal{S}$.

*The end of the proof.* We fix a large $N$. The solutions $E(s(t),\tau(t))$ with $s_0\in\mathcal{S}$ form a compact subset of the surface. Let $Z$ be a compact neighbourhood of it in the space of the weights, so small that $V$ is defined near $Z$ and that the weight $1+\tau$ is positive on $Z$. Then $Z$ contains no opposite points. Statement 1 gives further examples for which $\mathcal{L}-V$ is as small as we like on $Z$, up to a constant and with two derivatives. By (6) and the remark after it the runs from $E_0(s_0)$ and their derivatives with respect to $s_0$ are as close as we like to these solutions.

*A function of the start.* Let $\bar G$ be a polynomial that differs from $G$ by at most $\varepsilon/2$ on $\mathcal{S}$. We use the statement for the $r+1$ variables $(s,s_{r+1})$ with $\dot s=0$ and $\dot s_{r+1}=\bar G(s)/T$, for starts with $s_{r+1}=0$ and with the accuracy $\varepsilon/2$. $\square$

**Statement 4.** Let the limit $\varphi_\infty$ be the one for $z\to\infty$. Otherwise we use the function $\varphi(-z)$ and change the sign of all inputs. There is a vector whose products with all $w\in Z$ are positive. Let $\Gamma$ be a narrow open cone around it, such that $w\cdot u/\lvert u\rvert$ has a positive lower bound for all $w\in Z$ and $u\in\Gamma$.

*Flat data.* Let $\Phi(z)=\frac12\varphi(z)^2-\bar y\,\varphi(z)$. Because of $\bar y=\frac12(\varphi(0)+\varphi_\infty)$ we have $\Phi(0)=-\frac12\varphi(0)\varphi_\infty$, and $\Phi(z)$ tends to the same number for $z\to\infty$. For $0<\xi_0<\xi_1$ and $z>0$

$$\frac{\mathrm d}{\mathrm dz}\int_{\xi_0}^{\xi_1}\Phi(\xi z)\,\frac{\mathrm d\xi}\xi=\int_{\xi_0}^{\xi_1}\Phi'(\xi z)\,\mathrm d\xi=\frac{\Phi(\xi_1z)-\Phi(\xi_0z)}z .\tag{15}$$

This tends to zero for $\xi_0\to0$ and $\xi_1\to\infty$, uniformly for $z$ in a compact subset of $(0,\infty)$. Its derivative does so too, because $z\,\Phi'(z)=(\varphi(z)-\bar y)\,z\varphi'(z)$ tends to zero for $z\to0$ and for $z\to\infty$. We use the measure on the inputs $x$ that has the density $\lvert x\rvert^{-d}$ on the set $\Xi=\{x\in\Gamma:\xi_0<\lvert x\rvert<\xi_1\}$. In polar coordinates $x=\xi u$ with $\lvert u\rvert=1$ it is $\frac{\mathrm d\xi}\xi\,\mathrm du$. So by (15) the integral of $\Phi(w\cdot x)$ over this measure is a constant plus a function that tends to zero on $Z$ with its first and second derivatives, for $\xi_0\to0$ and $\xi_1\to\infty$.

*The change of the labels.* By (A) there are finitely many examples with inputs $x_i\in\Gamma$ for which $-\sum_iy_i\,\varphi(w\cdot x_i)$ is close to $V$. We replace each point $x_i$ by the uniform distribution on a small ball around it in $\Gamma$. This changes the sum and its derivatives as little as we like. So there is a bounded function $\Psi$ on $\Gamma$, which is zero for very short and very long $x$, with

$$-\int_\Gamma\Psi(x)\,\varphi(w\cdot x)\,\frac{\mathrm dx}{\lvert x\rvert^d}\ \text{ close to }\ V(w)\tag{16}$$

on $Z$, also in the first and second derivatives. We choose a number $M$ so large that $\bar y+\Psi(x)/M$ always lies between $y_-$ and $y_+$. Then we choose $\xi_0$ and $\xi_1$ such that $\Psi$ is zero outside of $\Xi$ and that the function in the last paragraph is at most $\varepsilon/(4M)$, also in the derivatives. Let $\Upsilon$ be the integral of $\lvert x\rvert^{-d}$ over $\Xi$. The input $x$ gets the density $\lvert x\rvert^{-d}/\Upsilon$ on $\Xi$, and for a given $x$ the label is $y_+$ or $y_-$ with the probabilities for which its mean is $\bar y+\Psi(x)/M$. The expected loss is

$$\tfrac12\,\mathbb{E}\bigl(\varphi(w\cdot x)-y\bigr)^2=\tfrac12\,\mathbb{E}\,y^2+\frac1{\Upsilon}\int_{\Xi}\Bigl(\Phi(w\cdot x)-\frac{\Psi(x)}M\,\varphi(w\cdot x)\Bigr)\frac{\mathrm dx}{\lvert x\rvert^d}.\tag{17}$$

This is $c$ times a function close to $V$, plus a constant, with $c=1/(M\Upsilon)$.

*Labels that are a function of the input.* We cut $\Xi$ into small cells and choose in each cell a part on which $y=y_+$, with $y=y_-$ on the rest, such that $y$ has the mean value of $\bar y+\Psi(x)/M$ over the cell. For cells of decreasing size the part of (17) that contains the labels converges, uniformly on $Z$ and with its derivatives.

*Samples.* The inputs are bounded, so the loss of one example has derivatives with respect to $w\in Z$ of each order that are bounded by a number that does not depend on the example. By the law of large numbers its mean over $n$ examples converges to (17), uniformly on $Z$ together with the first and second derivatives.

*Runs.* By (6) for the function $\mathcal{L}/c$, gradient flow on $\mathcal{L}$ reaches at the time $t/c$ a point near the solution for $V$ at the time $t$. For $d\ge3$ the curves of (C) stay in the open half-space if they are close enough to the given ones. For $d=2$ the curve (10) always lies in one: if $w(0)\cdot u>0$, the products with $u$ are positive. If $w(0)\cdot u=0$, then $h(0)\ne0$, and the products with $u$ plus a small positive multiple of $h(0)\,x^\star$ are positive on the whole curve. In statement 3 all sets are in the half-space where the weight $1+\tau$ is positive. For one-pass SGD let the difference between the gradient of the example in a step and the gradient of $\mathcal{L}$, times $\eta$, be summed up over the steps before the weights leave $Z$. This sum is a martingale. There are at most $T/(c\eta)$ steps, and each term is at most $C\eta$ with a number $C$ that does not depend on $\eta$. So by Doob's inequality the expected square of its largest value is at most $4C^2\eta T/c$, which tends to zero for $\eta\to0$. The rest is Euler's method for the gradient flow, and Gronwall's inequality completes the proof for one start. If SGD uses the same examples for all starts, its map from the start to the weights after at most $T/(c\eta)$ steps has a Lipschitz constant of at most $\exp(C'T/c)$ with a number $C'$ that does not depend on $\eta$. So the result for finitely many starts that are close to each other gives it for all $s_0\in\mathcal{S}$ in statement 3 together. For SGD we do not claim anything on the derivatives with respect to the start. $\square$

**Statement 5.** (D) *Let smooth curves $\gamma_1,\ldots,\gamma_m$ satisfy the conditions of (B), and let $\alpha_1,\ldots,\alpha_m$ be smooth functions on $[0,T]$ that are never zero, with*

$$\alpha_j\,\alpha_j''=\lvert\gamma_j'\rvert^2 .\tag{18}$$

*Then there is a training set for which the run of the network from $a_j(0)=\alpha_j(0)$ and $w_j(0)=\gamma_j(0)$ stays within $\varepsilon$ of $\alpha_j$ and $\gamma_j$ for $0\le t\le T$.*

By (B) with $v_j=-\alpha_j'$ there is one function $V$ on a set $Z$ with

$$V(\gamma_j)=-\alpha_j',\qquad \nabla V(\gamma_j)=-\frac{\alpha_j''}{\lvert\gamma_j'\rvert^2}\gamma_j'=-\frac{\gamma_j'}{\alpha_j}\qquad\text{for all }j.\tag{19}$$

So $(\alpha_j,\gamma_j)_{j=1}^m$ is a solution of the gradient flow $\dot a_j=-V(w_j)$, $\dot w_j=-a_j\nabla V(w_j)$ of the function $\sum_ja_jV(w_j)$ of all weights. Here a constant that is added to $V$ would matter. We choose examples by (A), which gives $V$ without a constant. The loss is

$$\mathcal{L}=\frac12\sum_iy_i^2+\sum_ja_j\Bigl(-\sum_iy_i\,\varphi(w_j\cdot x_i)\Bigr)+\frac12\sum_if(x_i)^2 .\tag{20}$$

The second sum is close to $\sum_ja_jV(w_j)$, with its first derivatives, for $w_j\in Z$ and bounded $a_j$. Because of $\varphi(0)=0$, the output $f(x_i)$ and its first derivatives with respect to the weights are $O(\lvert x_i\rvert)$. So the gradient of the last sum is $O(\sum_i\lvert x_i\rvert^2)$, and this is small. Now (6) in the space of all weights, for the set of all $(a_j,w_j)_j$ with $w_j\in Z$ and bounded $a_j$, proves (D).

By (C) we may assume that the given curves are smooth and satisfy the conditions of (B). Let $\alpha_j$ be the solution of (18) with $\alpha_j(0)=a_j(0)$ and $\alpha_j'(0)=0$. If $a_j(0)>0$, it is convex as long as it is positive and starts with the slope zero, so $\alpha_j\ge a_j(0)$, and the solution exists on $[0,T]$. For $a_j(0)<0$ the same holds with the opposite sign. So (D) proves the statement. $\square$

> [!notation]
> - $\zeta$, $J$ — a solution for $V$, and the derivative of a solution with respect to its start.
> - $\Delta$, $C$, $\nu$ — a positive number, a bound that may differ from place to place, and a small number.
> - $\mathcal{L}_0$ — the loss of the given examples.
> - $\kappa$ — the smallest degree of the polynomials, an even number.
> - $U$, $Q$, $P$ — the function $V$ divided by a power of the length, a polynomial near it, and the polynomial near $V$.
> - $\Gamma$, $\Xi$ — an open cone of inputs, and its part with lengths between $\xi_0$ and $\xi_1$.
> - $u$, $\mu_l$ — vectors, and factors of powers.
> - $\beta_j$, $\delta$ — the factors in the finite difference, and the scale of the inputs.
> - $z$ — a real number.
> - $v_l$ — a given function along the curve $l$.
> - $\chi$, $\omega$ — a function that rises quickly from zero to one, and its speed.
> - $N$ — the number of turns of the circles in the time $2\pi$.
> - $\tau$ — the clock.
> - $E$, $\rho_i^\pm$ — the surface, and the radii of the two circles for the variable $i$.
> - $\Lambda$ — the slope of $V$ along the clock.
> - $D$ — a set of pairs $(s,\tau)$.
> - $\varphi_\infty$ — the limit of the activation.
> - $\Phi$ — the part of the loss that belongs to labels with the mean $\bar y$.
> - $\xi$ — the length of an input.
> - $\Psi$, $M$, $\Upsilon$ — the change of the mean label, the number that makes it small, and the integral of the density.
> - $\alpha_j$ — the weights to the output that belong to the given curves.

## Remarks

- **What it means.** Statements on the path of training are made in many papers: that the test error falls before it rises ([[Early stopping]]), that a network learns simple functions first ([[Simplicity bias]]), that it generalizes suddenly after a long wait ([[Grokking]]). By the theorem no such statement can hold for all training sets of one neuron, or of the networks in statement 5, not even with two labels for the neuron. It needs an assumption on the data, and one can ask of each such result where this assumption enters. This does not contradict results in which the training set is fixed first and the width then tends to infinity ([[chizat2019lazy]]).
- **What it does not mean.** The training sets are made for the purpose, and usual data is not like this. In statements 1 to 3 the labels are huge and cannot be fitted. The loss stays near half of the sum of their squares, and only a tiny part of it falls. In statement 4 the labels are nearly random, and the wanted landscape is a very small part of the loss. So the training takes long, the label probabilities have to be very exact, and a sample has to be large enough to show them. The theorem shows what cannot be excluded without a look at the data. It does not say how common such data is. In this it differs from the [[No free lunch theorems]], which are about averages over all problems.
- **What remains true for all data.** The loss falls, at the rate $\lvert\nabla\mathcal{L}\rvert^2$. So a run never returns to a point that it has left. The start determines the run, so two curves in statement 2 cannot have the same start. For some activations the starts cannot be opposite either. For the cosine $\mathcal{L}(-w)=\mathcal{L}(w)$, so the run from $-w$ is the mirror image of the run from $w$. The time $T$ is also needed. The loss is not negative, so $\int_0^\infty\lvert\dot w\rvert^2\,\mathrm dt\le\mathcal{L}(w(0))$, and the distance that the weights move in a unit of time tends to zero. So a neuron can follow a chaotic flow for any time that we choose in advance, but not forever.
- **The half-space in statement 4.** Without this condition statement 4 is false. Take the hyperbolic tangent, a unit vector $u$ and two runs that start at $pu$ and at $-qu$ with $0<p\le q\le2p$. *For every training set with labels in $[-1,1]$ the lengths of the two weight vectors cannot both grow at the start.* To see this, let $v=x\cdot u$, $a=\tanh pv$ and $b=\tanh qv$. The slopes of the loss of the example $(x,y)$ in the two outward directions have the sum $v\,[(a-y)(1-a^2)+(b+y)(1-b^2)]$. It is linear in $y$ and does not change if $(x,y)$ becomes $(-x,-y)$, so it is enough to take $v>0$ and $y=\pm1$. For $y=-1$ the bracket is $(1+a)^2(1-a)-(1-b)^2(1+b)$, which is at least $(1+a)^2(1-a)-(1-a)^2(1+a)\ge0$, because $b\ge a\ge0$ and $(1-b)^2(1+b)$ falls with $b$. For $y=1$ it is $(1+b)^2(1-b)-(1-a)^2(1+a)$. Here $b\le\tanh2pv=\frac{2a}{1+a^2}$ gives $1-b\ge\frac{(1-a)^2}{1+a^2}$, and $(1+b)^2\ge(1+a)^2$. So the bracket is at least $(1-a)^2(1+a)\bigl(\frac{1+a}{1+a^2}-1\bigr)\ge0$. We do not know which curves on both sides of zero can be followed with two labels.
- **Linear regression cannot do this.** For $f(x)=w\cdot x$ the distance between two runs never grows. Each prediction is a constant plus at most $d$ exponentials $\exp(-\lambda_it)$, so it takes no value more than $d$ times unless it is constant. The first function in the figure takes the value $0.3$ four times, and a neuron with three weights follows it. With enough weights, a number that depends on the curve and the accuracy, linear regression can also bring the prediction on one test input $x^\star\ne0$ near any continuous curve with the right start. If no entry of $x^\star$ is zero, inputs along the axes give the prediction $w(0)\cdot x^\star+\sum_ib_i\,(\exp(-\lambda_it)-1)$ with free numbers $\lambda_i>0$ and $b_i$, and such sums approximate all these curves on $[0,T]$. The differential equations need the nonlinear neuron.
- **Gradient descent.** For a fixed training set, [[Gradient descent (definition)|gradient descent]] with a small enough learning rate $\eta$ stays as close to the flow as we like up to the time $T$, because it is Euler's method. So all statements hold for it too. Weight decay, or any other smooth term that depends only on the weights, can be added to $\mathcal{L}_0$ in statements 1 to 3.
- **Starts nearby.** The runs depend continuously on their start. So the same training set works for all starts in a small ball around $\gamma_l(0)$, with an error of $2\varepsilon$, and hence with a positive probability for a random start.
- **The number of weights in statement 3.** We do not know the smallest one. The $r$ variables and the clock take $r+1$ weights, and the circles add four for each variable. The general theorem on embeddings of surfaces with given lengths, in the version that [[tao2017universality]] uses in Remark 2.3, gives a number of weights that grows with $r^2$.
- **What is not covered.** The ReLU does not satisfy the condition on $\varphi$. A neuron with a bias is not covered either: the bias is a weight whose input is always one, and the proof needs free inputs. For the sine statement 1 is then false, because as a function of the bias the loss contains only the frequencies 0, 1 and 2. A logistic neuron with the [[Cross-entropy loss|cross-entropy]] in place of the squared loss has a convex loss ([[auer1995exponentially]]), so nothing like statement 1 holds for it. We do not know whether two labels are enough for networks (statement 5).
- **Experiment.** The neuron of the figure has the weights $w_1$, a clock and a weight that stays near one, and its prediction on the test input $(1,0,0)$ is $\tanh w_1$. The inputs have 24 directions and lengths in equal ratios from $10^{-13}$ to $580$. The probabilities for the 552 inputs with lengths between $0.05$ and $40$ were found by least squares. The other inputs only keep the ground flat. The runs use the probabilities themselves as labels, which gives the expected loss (5) up to a constant. No labels were drawn. The flow takes the time $3/c=4\cdot10^8$. Gradient descent with 3000 steps gives the same picture. In this example the probabilities have to be exact to about seven digits. Random errors of the size $10^{-7}$ raise the largest distance from the curve to about $0.015$, and errors of the size $10^{-6}$ to $0.16$ (medians of ten runs). A sample with the labels 0 and 1 shows the probabilities with an error of $10^{-7}$ if it has about $7\cdot10^{16}$ examples. In a network with three hidden units, trained with the loss (1) divided by a million and with labels up to $1.9\cdot10^{11}$, all first weights follow given functions with an error of 0.0023.
- **Experiment with a chaotic flow.** A neuron with 16 weights and the activation $\sin z+\cos z$ follows the flow $\dot s_1=\sqrt3\sin s_3+\cos s_2$, $\dot s_2=\sqrt2\sin s_1+\sqrt3\cos s_3$, $\dot s_3=\sin s_2+\sqrt2\cos s_1$, which has chaotic solutions. Its 1078 examples are given by formulas. The wanted function is written as a sum of waves, and two examples with opposite inputs make each wave. Their squares then add up to a constant, so all labels can be scaled into $[-1,1]$, and the training then takes $2.2\cdot10^7$ times as long. The start is (4), so it does not depend on the flow, but here the clock weight is $\tau$ in place of $1+\tau$, and the examples are made without the factor $\chi$ of the proof. In the time 10 of the flow the runs from 12 starts, 11 of them random, stay within 0.026 of the solutions, and half of them within 0.014. The first start is a place where solutions separate fast. There the distance of two starts grows by the factor 103, for the neuron and for the flow. For half of the starts this factor is at most 8.

## What is known

- **The landscape of a neuron.** [[auer1995exponentially]] construct training sets for which the squared loss of one neuron has exponentially many local minima. Statement 1 gives any landscape on sets without opposite points. Its main step is the approximation theorem for networks with one hidden layer, with the weights and the inputs exchanged. With a bias this theorem is known also for the derivatives and for small weights ([[pinkus1999approximation]], Theorem 4.1 and Corollary 3.5), and the proof here has the same steps. Without a bias it can fail on sets that contain opposite points, for example for the sine, because all sums are then odd functions ([[leshno1993]]). This is the reason for the condition on $Z$.
- **Patterns in the loss of large networks.** For any data, the loss of a large enough network has a section with a given low dimension on which it looks like any given pattern ([[czarnecki2019deep]]). There the weights outside of the section are chosen, and the training can leave the section.
- **Learning in games.** [[andrade2021learning]] show that the replicator dynamics, a learning rule for the players of a matrix game, approximates every smooth differential equation up to a given time and error if the payoff matrix is chosen for it. In a sequel they show that it can simulate every Turing machine ([[andrade2022regret]]). This is close to statement 3 in spirit. The rule there is not the gradient flow of one loss, so its solutions may return to old points, and no clock is needed.
- **Differential equations as gradient flows.** Each differential equation with a function that falls along its solutions is the gradient flow of this function for suitable lengths ([[barta2012every]]). With a clock every equation has such a function. Together with Nash's embedding theorem this gives a surface like (11) in some dimension. [[tao2017universality]] uses this kind of argument to find flows inside the motion $\ddot u=-\nabla V(u)$ of a particle. As far as we could find, the explicit surface with $5r+1$ coordinates, a start that does not depend on the equation, and the training set that makes the landscape are new.
- **Training as computation.** [[chatziafratis2018computational]] show that a sequence of examples can be chosen for which a given simple model, for example one ReLU unit with the squared loss, carries out any computation with polynomial space, when gradient descent takes the examples one by one in this order, again and again. So it was known that the data can make the training of one neuron compute. There the order of the examples is the program, and the learning rate is not small. Here the order plays no role. The examples define one loss, its gradient flow follows the equation, and the examples can be drawn at random. For linear regression such a computation is impossible there too. [[welper2020universality]] extends a network by a specially built part such that its training carries out a given algorithm, and [[abbe2020polytime]] build networks for which SGD learns whatever some efficient algorithm learns. In these two the network is designed.
- **Data made for a path.** [[cazenavette2022dataset]] optimize the pixels of a small synthetic training set such that the weights of a network follow the path of training on the real data. They have no theorem on which paths are possible. In sequential machine teaching the teacher chooses a new example for each step and leads the weights of a linear model to a target ([[lessard2018optimal]]). Here one training set is fixed for the whole run. [[chen2021multiple]] prescribe where the risk of linear regression rises and falls as a function of the number of features, by a choice of the data.
- **What is new here**, as far as we could find: that gradient flow on the squared loss of a given neuron, or of the hidden weights of a given network, follows any curves for a suitable training set, that it solves any differential equation from a fixed set of starts, and that two labels are enough for the differential equations and for curves in a half-space. The search covered machine learning, dynamical systems and the theory of computation, and it can have missed something.
