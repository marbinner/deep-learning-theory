---
type: result
summary: "Under gradient flow on a convex loss, the loss of a homogeneous network of order two or more stays above a curve from one scalar equation. It knows only the network's order, its strongest coupling to the labels and its norm at the start."
rigor: proved
kind: theorem
provenance: original
author: "Unpublished manuscript \"Seven laws of learning dynamics\"; proofs written out by Claude Opus 5.6"
date: "2026-12-25"
experiment: loss-curve-lower-bound
assumes: ["[[Homogeneous network]]", "[[Locally Lipschitz network output with a chain rule]]", "[[A convex loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[Weight decay (definition)]]"]
about: ["[[Saddle-to-saddle dynamics]]", "[[Learning dynamics of deep linear networks]]", "[[Homogeneous networks]]", "[[Weight decay]]"]
independent-of: [data, target, initialization, regime]
review: draft
---

**Setting.** The network $f(x;\theta)$, with one or several outputs, is [[Homogeneous network|homogeneous]] of order $L\ge2$ in all its parameters, and [[Locally Lipschitz network output with a chain rule|locally Lipschitz with a chain rule]]. ReLU networks without biases are of this kind. The loss $\ell(\hat y,y)$ is [[A convex loss|convex]] and differentiable in the prediction $\hat y$, and $\mathcal{L}(\theta)=\mathbb{E}\,\ell(f(x;\theta),y)$ is its mean over a finite training set. The parameters follow [[Gradient flow (definition)|gradient flow]] with [[Weight decay (definition)|weight decay]] of strength $\lambda\ge0$ from any start $\theta_0$.

**One constant of the network.** Let $g_0(y)=-\nabla_{\hat y}\ell(0,y)$ be the pull of the loss on the output zero. The coupling of a function $h$ to the labels is $\mathbb{E}\langle g_0(y),h\rangle$. Let

$$\gamma =\sup\bigl\{\mathbb{E}\langle g_0(y),f(x;\theta)\rangle:\ \lVert\theta\rVert^2=L\bigr\}$$

be the strongest coupling that the network has with weights of mean squared norm one per layer, or zero if this is negative.

**Two functions of the loss.** Among all functions $h$ on the training set whose coupling is at most $\rho\ge0$, let $\ell_\star(\rho)$ be the least loss and $\Psi(\rho)$ the largest pull outwards,

$$\ell_\star(\rho)=\inf_h\mathbb{E}\,\ell(h,y),\qquad\Psi(\rho)=\sup_h\mathbb{E}\langle-\nabla_{\hat y}\ell(h,y),h\rangle .$$

**Theorem.** Let $\nu_t$ be a solution of

$$\dot\nu=2\Psi\bigl(\gamma\,\nu^{L/2}\bigr)-2\lambda \nu,\qquad \nu_0\ge\lVert\theta_0\rVert^2/L,\tag{1}$$

for a locally Lipschitz $\Psi$, or with any locally Lipschitz upper bound of $\Psi$ in its place. Then at all times at which $\theta_t$ and $\nu_t$ exist

$$\lVert\theta_t\rVert^2\le L\,\nu_t\qquad\text{and}\qquad\mathcal{L}(\theta_t)\ \ge\ \ell_\star\bigl(\gamma\,\nu_t^{L/2}\bigr).\tag{2}$$

If $\Psi$ is bounded, as for the two losses below, $\nu_t$ exists at all times. For these losses the two functions are explicit.

1. *Half the squared loss*, $\ell=\frac12\lVert\hat y-y\rVert^2$, with $Y=\mathbb{E}\lVert y\rVert^2>0$:

$$\ell_\star(\rho)=\frac{\max(Y-\rho,0)^2}{2Y},$$

$$\Psi(\rho)=\begin{cases}\rho\,(1-\rho/Y),&\rho\le Y/2,\\Y/4,&\rho\ge Y/2.\end{cases}$$

2. *Cross-entropy with $C\ge2$ classes*, where the prediction is the vector of the $C$ logits and each label is one class. With $A=\frac{C}{C-1}\,\rho$ and the solution $A_\star$ of $(A_\star-1)\,\mathrm{e}^{A_\star}=C-1$:

$$\ell_\star(\rho)=\log\bigl(1+(C-1)\mathrm{e}^{-A}\bigr),$$

$$\Psi(\rho)=\begin{cases}\dfrac{(C-1)A}{C-1+\mathrm{e}^A},&A\le A_\star,\\A_\star-1,&A\ge A_\star.\end{cases}$$

**The curve is attained.** Take half the squared loss, one example with $xy>0$, the network $f=w_L\cdots w_1x$ with $L$ equal positive weights, and $\nu_0=\lVert\theta_0\rVert^2/L$. Then both parts of (2) are equalities for as long as $\gamma\,\nu_t^{L/2}\le Y/2$. When this ends, three quarters of the loss of the output zero are gone. The same holds for cross-entropy with one example and $x>0$, if $w_L$ is a vector along $g_0(y)$ whose norm is the common value of the other weights, until $A=A_\star$.

```figure
id: loss-curve-lower-bound
title: No homogeneous network of order two learns faster than this
about: The bound of the theorem for half the squared loss, order two and no weight decay, divided by the loss of the output zero, over time in units of one over the constant γ. The control is the largest coupling at the start as a share of the mean squared label. The grey curve is the product of two equal weights, which follows the bound until a quarter of the loss is left.
x: time in units of 1/*γ* | 0 .. 8
y: loss over that of the output zero | 0 .. 1
control: s | coupling at the start | 0.1, 0.01, 0.001 | 0.01
let: r = 1 / s - 1
let: h = ln(r) / 2
let: p = if(x < h, 1 / (1 + r * exp(-2 * x)), min(1, 0.5 + (x - h) / 2))
series: lower bound | (1 - p)^2
series: two equal weights | (1 - 1 / (1 + r * exp(-2 * x)))^2 | grey
```

**Two consequences.** Always $\Psi(\rho)\le\rho$, so (1) may be replaced by $\dot\nu=2\gamma\nu^{L/2}-2\lambda \nu$.

- *A wait.* Let $L>2$, $\lambda=0$ and $\nu_0=\lVert\theta_0\rVert^2/L$. The loss cannot fall by $\delta>0$ below that of the output zero before the time

$$\frac{1}{(L-2)\,\gamma}\Bigl(\nu_0^{-(L-2)/2}-\bigl(\gamma/\delta\bigr)^{(L-2)/L}\Bigr).$$

- *No growth.* If $\gamma\,\nu_0^{(L-2)/2}\le\lambda$, the norm never grows, and the loss never falls by more than $\gamma\,\nu_0^{L/2}$ below that of the output zero. From a small start this is next to nothing. If the inequality is strict, $\theta_t\to0$, and the loss returns to that of the output zero.

> [!notation]
> - $\hat y$ — a prediction, the first argument of the loss.
> - $g_0$ — the pull of the loss on the output zero: the negative gradient there.
> - $h$ — a function that gives each training example a prediction.
> - $\gamma$ — the strongest coupling of the network to the labels at mean squared layer norm one.
> - $\rho$ — a bound on the coupling.
> - $\ell_\star(\rho)$ — the least loss of a function whose coupling is at most $\rho$.
> - $\Psi(\rho)$ — the largest mean inner product of such a function with the pull of the loss on it.
> - $\nu_t$ — the bound on the mean squared norm per layer at time $t$.
> - $Y$ — the mean squared norm of the labels.
> - $C$ — the number of classes.
> - $A$ — the coupling in units in which it is the lead of the right class over the others. $A_\star$ is the lead at which the pull is largest.
> - $\delta$ — a fall of the loss.

## Proof

**The bound.** Let $s_t=\lVert\theta_t\rVert^2/L$. A convex differentiable loss is continuously differentiable. So by the calculus of Clarke's subdifferential, every element of the subdifferential of $\mathcal{L}$ is a mean over the examples of elements of the subdifferentials of the outputs, with the entries of $\nabla_{\hat y}\ell$ as coefficients. By Euler's identity for homogeneous functions, the inner product of $\theta$ with any element of the subdifferential of an output is $L$ times that output. Hence

$$\dot s_t=2\,\mathbb{E}\langle-\nabla_{\hat y}\ell(f,y),f\rangle-2\lambda s_t\tag{3}$$

at almost every time, with $f=f(\cdot;\theta_t)$. By homogeneity the coupling of $f$ is at most $\gamma\,s_t^{L/2}$. So the loss is at least $\ell_\star(\gamma s_t^{L/2})$, and the right side of (3) is at most $2\Psi(\gamma s_t^{L/2})-2\lambda s_t$. The comparison theorem for scalar differential inequalities with a locally Lipschitz right side gives $s_t\le\nu_t$. As $\ell_\star$ does not increase, (2) follows.

**The consequences.** The gradient of a convex function is monotone, so $\langle\nabla_{\hat y}\ell(h,y)-\nabla_{\hat y}\ell(0,y),h\rangle\ge0$, and $\Psi(\rho)\le\rho$. The solution of $\dot\nu=2\gamma\nu^{L/2}$ needs the time $\frac1{(L-2)\gamma}(\nu_0^{-(L-2)/2}-\nu^{-(L-2)/2})$ to grow from $\nu_0$ to $\nu$. By convexity the loss of $h$ is at least that of zero less the coupling, so a fall by $\delta$ needs $\gamma s_t^{L/2}\ge\delta$. If $\gamma\nu_0^{(L-2)/2}\le\lambda$, then $\dot s_t\le2s_t(\gamma s_t^{(L-2)/2}-\lambda)\le0$ from the start on. If the inequality is strict, the bracket stays below a fixed negative number, so $s_t\to0$.

**Half the squared loss.** Here $g_0=y$. For $u=\mathbb{E}\langle y,h\rangle\le\rho$, the Cauchy–Schwarz inequality gives $\mathbb{E}\lVert h\rVert^2\ge u^2/Y$. So the loss of $h$ is at least $\frac12(Y-2u+u^2/Y)$, and $\mathbb{E}\langle y-h,h\rangle\le u-u^2/Y$. Both are equalities for $h=(u/Y)\,y$. The least of the first and the largest of the second over $u\le\rho$ are the formulas.

**Cross-entropy.** For an example of class $y$ let $\Delta_c=h_y-h_c$ be the leads over the other classes $c$, and $a$ their mean. Then $\langle g_0(y),h\rangle=h_y-\frac1C\bigl(h_y+\sum_{c}h_{c}\bigr)=\frac{C-1}Ca$. So the constraint on $h$ is $\mathbb{E}\,a\le A$.

*Least loss.* The loss of the example is $\log(1+\sum_c\mathrm{e}^{-\Delta_c})\ge\log(1+(C-1)\mathrm{e}^{-a})$, because the exponential function is convex. The right side is convex and decreasing in $a$, so its mean is at least its value at $A$. Equal leads $A$ attain it.

*Largest pull.* The pull of the example is $\langle-\nabla\ell,h\rangle=\frac{\sum_c\Delta_c\mathrm{e}^{-\Delta_c}}{1+\sum_c\mathrm{e}^{-\Delta_c}}$. For a number $v$ it is at most $v$ exactly if $\sum_c(\Delta_c-v)\,\mathrm{e}^{-\Delta_c}\le v$. The function $\chi_v(\xi)=(\xi-v)\,\mathrm{e}^{-\xi}$ is concave up to $\xi=v+2$, increases up to $v+1$ and decreases afterwards. So for $\xi_0\le v+1$ it lies below its tangent at $\xi_0$ everywhere: up to $v+2$ by concavity, and later because it falls and the tangent does not.

Let $\psi(a)=\frac{(C-1)a}{C-1+\mathrm{e}^a}$ be the pull for equal leads. Its derivative has the sign of $C-1-(a-1)\mathrm{e}^a$. So it increases up to $A_\star$, where its value is $A_\star-1$, and $a\le\psi(a)+1$ holds exactly for $a\le A_\star$. For $a\le A_\star$ take $v=\psi(a)$ and the tangent at $\xi_0=a$. Summed over $c$ it gives $\sum_c\chi_v(\Delta_c)\le(C-1)\,\chi_v(a)=v$, so the pull is at most $\psi(a)$. For $a>A_\star$ take $v=A_\star-1$ and $\xi_0=A_\star$, where the tangent is flat. The pull is then at most $A_\star-1$. In both cases it is at most $\bar\psi(a)=\psi(\min(a,A_\star))$.

It remains to average over the examples. We claim that for $A\ge0$ the function $\bar\psi$ lies below the line that touches it at $\min(A,A_\star)$. The second derivative of $\psi$ has the sign of $(a-2)\mathrm{e}^a-(C-1)(a+2)$. This is not positive on $[0,A_\star]$, since there $(a-1)\mathrm{e}^a\le C-1$. So $\bar\psi$ is concave on $[0,\infty)$, and the claim holds for $a\ge0$. For $a<0$ the line has a value of at least zero at $a=0$ and a slope of at most $\psi'(0)=\frac{C-1}C$, so it is at least $\frac{C-1}Ca\ge\psi(a)$. The slope of the line is not negative, so the mean pull is at most the value of the line at $\mathbb{E}\,a\le A$, which is at most $\bar\psi(A)$. Equal leads $\min(A,A_\star)$ attain it.

**Equality.** Let $f=w_L\cdots w_1x$ with $L$ equal weights $w>0$, one example with $xy>0$, and $\lambda\ge0$. The weights stay equal, $\gamma=xy$, $Y=y^2$ and $s_t=w^2$. The coupling is $yf=\gamma s_t^{L/2}$. Up to $yf=Y/2$ we have $\mathbb{E}\langle y-f,f\rangle=\Psi(yf)$, so (3) is (1). The loss $\frac12(y-f)^2$ is $\ell_\star(yf)$. For cross-entropy the leads stay equal. The pull $-\nabla_{\hat y}\ell$ is then a positive multiple of $g_0(y)$, so $w_L$ keeps its direction and all norms stay equal. The coupling is again $\gamma s_t^{L/2}$, and equal leads attain $\ell_\star$, and $\Psi$ up to $A_\star$. $\blacksquare$

> [!notation]
> - $s_t$ — the squared norm of the parameters over $L$, at time $t$.
> - $u$ — the coupling of $h$.
> - $c$ — a class other than the right one.
> - $\Delta_c$ — the lead of the right class over the class $c$ in the logits.
> - $a$ — the mean of these leads.
> - $v$ — a candidate for the largest pull.
> - $\chi_v$ — a function of one lead that decides whether $v$ bounds the pull.
> - $\xi$ — a lead. $\xi_0$ is that at which a tangent touches.
> - $\psi$ — the pull for equal leads, and $\bar\psi$ the same with its largest value kept beyond $A_\star$.

## Remarks

- **What the constant is.** For a deep linear network, $\gamma$ is the largest singular value of $\mathbb{E}[g_0(y)x^\top]$, at any width. For a ReLU perceptron without biases $\gamma\le\mathbb{E}\,\lVert g_0(y)\rVert\,\lVert x\rVert$, because the output is at most $\lVert x\rVert$ times the product of the layer norms, and that product is at most one if their squares have the mean one. The theorem stays true with any upper bound in the place of $\gamma$.
- **What it does not say.** It is a bound on the speed, and most networks are slower. It does not say when a network learns. It is not a bound for gradient descent with large steps or for adaptive optimizers. A network with biases beyond its first layer is in general not homogeneous, and normalization breaks the homogeneity or lowers the order. Such networks are not covered.
- **The size at the start.** Halving the scale of a small start multiplies the wait by about $2^{L-2}$. For $L=2$ the wait for a fall by $\delta$ is $\frac1{2\gamma}\log\frac{\delta}{\gamma\nu_0}$.
- **Weight decay.** The strength from which on the norm cannot grow has the scale of the critical strength in [[Weight decay stretches the escape from a small start by an explicit factor and prevents it above a critical strength]]. That theorem gives the exact threshold in the limit of a small start. The condition here is only sufficient for no growth, but it holds for a start of any size and for ReLU networks.
- **Where it comes from.** The theorem is Law 5 of *Seven laws of learning dynamics*, an unpublished manuscript that was given to this wiki on 25 December 2026. It comes with proofs in Lean 4, which were not compiled here. The proof above was written for this page.
- **What was known.** The parts are known near the origin. [[bantzis2025saddle]] define the constant $\gamma$ for deep ReLU networks, as the optimal escape speed (Definition 2.1), and give the wait along an escape direction (Proposition 2.2). [[jacot2022saddle]] show for deep linear networks that among the gradient flow paths that come out of the origin itself none leaves a small ball around it faster than one of width one (Sections 5.1 and 5.4), and [[kunin2025alternating]] derive the wait for one neuron of a two-layer network with a frozen error (Appendix B.2, Eq. (17)). [[golikov2024generalization]] bounds the weight norms of leaky ReLU networks of any slope, the ReLU included, by a scalar equation in which the error keeps its size at the start (Lemma 7.1, with the solution in Theorem 5.2, for the squared loss, whitened inputs and one output, and under an assumption on the error). From three layers on this bound is infinite after a finite time. The paper notes that the fall of the loss would make it better, and leaves that open (Appendix A.2). For half the squared loss and without weight decay, (1) is up to $\rho=Y/2$ the equation of [[saxe2013exact]] for the strength of one mode of a deep linear network (Eq. (15)), with a multiple of $\rho$ as the strength. New in the manuscript, as far as we could find, is that one equation bounds the loss itself from below, for every start, every homogeneous network of order two or more and every differentiable convex loss, with weight decay. The late phase is a different matter: for separable data and losses with an exponential tail, [[The training loss and the parameter norm of a homogeneous network follow tight rates]].
