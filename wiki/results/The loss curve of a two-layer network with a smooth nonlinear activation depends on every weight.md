---
type: result
summary: "Unless the activation is affine, no exact state of a trained two-layer network is smaller than the network: for typical data the loss curve depends on every weight that the training set sees, at every width."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: numbers-that-a-nonlinear-network-needs
assumes: ["[[Real-analytic activation that is not affine]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Training sets outside a null set]]", "[[Starts outside a null set]]"]
uses: ["[[Predictive summary of training]]", "[[Two-layer network (definition)]]", "[[The smallest exact state of a wide two-layer linear network is its function together with its tangent kernel]]"]
models: ["[[Two-layer network]]"]
independent-of: [regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

A [[Two-layer network (definition)|two-layer network]] with one output and without bias,

$$f(x)=\sum_{j=1}^ma_j\,\varphi(w_j^\top x),$$

is trained in both layers on $n$ examples in $\mathbb{R}^d$ with the [[Squared loss|squared loss]] $\mathcal{L}=\frac12\sum_i(f(x_i)-y_i)^2$. The activation is a [[Real-analytic activation that is not affine]]. Let

$$q=\min(n,d),\qquad N=m\,(q+1).$$

$N$ is the number of weights that the training set sees: the $a_j$, and the components of the $w_j$ in the span of the inputs. The other components never move under [[Gradient flow (definition)|gradient flow]] or [[Gradient descent (definition)|gradient descent]] and do not change the loss. So these $N$ weights are an exact closed state. The theorem says that there is no smaller one.

**1. No smaller state.** For [[Training sets outside a null set|almost every training set]], every exact [[Predictive summary of training|predictive summary]] of gradient flow on any nonempty open set of starts has at least $N$ numbers.

**2. The loss curve determines the weights.** For almost every training set, [[Starts outside a null set|almost every start]] has a neighbourhood in which the present loss and its first $N-1$ derivatives in time determine all $N$ weights that the training set sees.

**3. Steps of finite size.** For almost every pair of a training set and a learning rate, parts 1 and 2 hold for gradient descent, with the losses after the next $N-1$ steps in place of the derivatives.

**4. Affine activations are the exception.** For $\varphi(z)=z$ the number is $\frac{q(q+3)}2$ at every width $m\ge q$, and for every affine activation there is a closed state whose size does not depend on the width.

With a bias in every hidden unit the statements 1 to 3 hold with $\min(n,d+1)$ in place of $q$.

```figure
id: numbers-that-a-nonlinear-network-needs
title: The smallest exact state of a trained network
about: A two-layer network with 4 inputs and one output on at least 4 examples, by its width. With a smooth activation that is not affine the least number of numbers that determine the rest of the loss curve is the number of weights, 5 for each unit. For a linear network it is 14 at every width of at least 4.
x: width | 4 .. 24
y: numbers | 0 .. 125
series: smooth nonlinear activation | 5 * x
series: linear activation | 14 + 0 * x
```

> [!notation]
> - $a_j$ — the output weight of the unit $j$.
> - $q$ — the smaller of the number of examples and the input dimension.
> - $N$ — the number of weights that the training set sees.

## Proof

Let $F_k$ be the derivative of order $k$ of the loss at the time zero, as a function of the start. It is a real-analytic function of the inputs, the labels and the weights.

**What has to be shown.** *Claim: at one training set and one start the differentials of the $F_k$ in the weights span $N$ dimensions.* Then one minor of size $N$ is a real-analytic function that is not zero everywhere. So for almost every training set it is not zero outside a closed null set of starts. By the first step of the proof of [[An exact prediction of the loss curve needs one number for each distinct curvature at a critical point]] there is no exact summary with fewer than $N$ numbers near such a start. This is part 1. For part 2 note that if on an open set $\mathrm{d}F_{k+1}=\sum_{j\le k}\gamma_j\,\mathrm{d}F_j$ with functions $\gamma_j$ of the start, then the derivative along the flow gives $\mathrm{d}F_{k+2}=\sum_{j\le k}(\dot\gamma_j\,\mathrm{d}F_j+\gamma_j\,\mathrm{d}F_{j+1})$, and so on. So the rank grows by one with each order until it stops for good, and $F_0,\ldots,F_{N-1}$ have independent differentials at almost every start. By the inverse function theorem they are local coordinates for the $N$ weights.

### Step 1: large labels make the neurons independent

Choose the training set $x_i=e_i$ for $i\le q$ and $y_i=Mc_i$ with a large number $M$, with $c_i>0$ for $i\le q$ and $c_i=0$ for $i>q$, where the inputs are arbitrary. Up to a constant $\mathcal{L}=-MG+\frac12\sum_if(x_i)^2$ with $G=\sum_ic_if(x_i)$. So the derivative along gradient flow is $M\nabla G\cdot\nabla$ plus a part that does not depend on $M$, and

$$F_k=-M^{k+1}\,(\nabla G\cdot\nabla)^kG+O(M^k),$$

up to a constant for $k=0$, and the same holds for the differentials. So it is enough to show that the functions $(\nabla G\cdot\nabla)^kG$ have differentials that span $N$ dimensions at some start. Now $G=\sum_jg(a_j,w_{j1},\ldots,w_{jq})$ with

$$g(a,z)=a\sum_{i=1}^qc_i\,\varphi(z_i),\qquad\dot a=\sum_ic_i\,\varphi(z_i),\qquad\dot z_i=a\,c_i\,\varphi'(z_i),\tag{1}$$

and along the gradient of $G$ every neuron $u=(a,z)$ moves by the equation (1) on its own. All neurons have the same equation.

With biases take $q\le d+1$ inputs for which the vectors $(x_i,1)\in\mathbb{R}^{d+1}$ are orthogonal and have the same length. They exist: turn the standard basis so that the vector of ones points along the last axis, and stretch it by $\sqrt{d+1}$. This gives (1) up to a factor that can be absorbed in $a$ and in the unit of time.

*Notation.* Let $J$ be an interval on which $\varphi'$ has no zero, as large as possible. Let $\mathcal{U}=\mathbb{R}\times J^q$. For $u\in\mathcal{U}$ let $\Phi_\tau u$ be the solution of (1) from $u$, and $\Gamma_u(\tau)=g(\Phi_\tau u)$. Let $\mathcal{A}$ be the derivative along (1), so $\mathcal{A}^kg(u)$ is the derivative of order $k$ of $\Gamma_u$ at $\tau=0$. For $v\in\mathbb{R}^{q+1}$ let $\partial_v$ be the derivative in the start $u$ in the direction $v$, and $V_u$ the space of the functions $\partial_v\Gamma_u$ of $\tau$ near zero. We have to find $u_1,\ldots,u_m$ such that $\sum_j\partial_{v_j}\Gamma_{u_j}=0$ only if all $v_j$ are zero.

### Step 2: many neurons from one

**Lemma 1.** *Suppose that for every polynomial $P\ne0$ there is a $u\in\mathcal{U}$ at which the functions $P(\mathcal{A})\mathcal{A}^kg$, $k\ge0$, have differentials that span $q+1$ dimensions. Then for every $m$ there are such $u_1,\ldots,u_m$.*

The supposition for $P$ fails at $u$ exactly if there is a $v\ne0$ with $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\,\partial_v\Gamma_u=0$, because $\partial_v[\mathcal{A}^kP(\mathcal{A})g]$ is the derivative of order $k$ of this function at $\tau=0$.

*Proof.* By induction. $m=1$ is the supposition for $P=1$. Let $u_1,\ldots,u_{m-1}$ be found, and let $\mathcal{W}$ be the sum of the spaces $V_{u_j}$. It has $(m-1)(q+1)$ dimensions. Suppose that no $u$ can be added. The set $\mathcal{U}_1$ of the $u$ for which $V_u$ has $q+1$ dimensions is open and dense. So $V_u\cap\mathcal{W}\ne\{0\}$ for all $u\in\mathcal{U}_1$.

Fix $u\in\mathcal{U}_1$. Let $\mathcal{S}_\varsigma$ be the shift, $\mathcal{S}_\varsigma\Gamma(\tau)=\Gamma(\tau+\varsigma)$. Since $\Gamma_{\Phi_\varsigma u}=\mathcal{S}_\varsigma\Gamma_u$ and $\Phi_\varsigma$ has an invertible derivative, $V_{\Phi_\varsigma u}=\mathcal{S}_\varsigma V_u$. So for all small $\varsigma$ there is a $\psi_\varsigma\in V_u$, not zero, with $\mathcal{S}_\varsigma\psi_\varsigma\in\mathcal{W}$. The condition is a linear system for the coefficients of $\psi_\varsigma$ and of $\mathcal{S}_\varsigma\psi_\varsigma$ in fixed bases, with coefficients that are analytic in $\varsigma$. So on some interval of $\varsigma$ we can choose $\psi_\varsigma$ analytic in $\varsigma$. All derivatives of $\mathcal{S}_\varsigma\psi_\varsigma$ in $\varsigma$ are in $\mathcal{W}$, which has finite dimension. So on a smaller interval there is a number $h\ge1$ with $\partial_\varsigma^h(\mathcal{S}_\varsigma\psi_\varsigma)=\sum_{k<h}\gamma_k(\varsigma)\,\partial_\varsigma^k(\mathcal{S}_\varsigma\psi_\varsigma)$. Because $\partial_\varsigma^k\mathcal{S}_\varsigma=\mathcal{S}_\varsigma(\partial_\tau+\partial_\varsigma)^k$, this is

$$(\partial_\tau+\partial_\varsigma)^h\,\psi_\varsigma=\sum_{k<h}\gamma_k(\varsigma)\,(\partial_\tau+\partial_\varsigma)^k\,\psi_\varsigma .\tag{2}$$

Let $V'\subset V_u$ be the span of all $\psi_\varsigma$, and choose a basis $\psi_{\varsigma_1},\ldots$ of $V'$ among them. The derivatives of $\psi_\varsigma$ in $\varsigma$ are in $V'$. So (2) at $\varsigma_1,\ldots$ says that the derivative of order $h$ in $\tau$ of each basis function is a combination, with constant coefficients, of derivatives of lower order of the basis functions. This is a linear differential equation with constant coefficients. So all functions in $V'$ are *exponential polynomials*, which are sums of terms $\tau^k\exp(\alpha\tau)$ with complex $\alpha$.

So for every $u\in\mathcal{U}_1$ there is a small $\varsigma$ for which $\mathcal{S}_\varsigma\psi_\varsigma$ is a nonzero exponential polynomial in $\mathcal{W}$. The exponential polynomials in $\mathcal{W}$ have finite dimension. So there is one polynomial $P\ne0$ with $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\psi=0$ for all of them. This operator commutes with shifts, so $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\psi_\varsigma=0$, and $\psi_\varsigma=\partial_v\Gamma_u$ with some $v\ne0$. This contradicts the supposition for $P$ at every $u\in\mathcal{U}_1$, and so at every $u$, since the minors are analytic. $\square$

### Step 3: one neuron

*Straight coordinates.* Let $\rho$ be a solution of $\rho'=\varphi'(\rho)$ with values in $J$ on an interval $\mathcal{I}$ that is as large as possible. It is a one-to-one map from $\mathcal{I}$ to $J$. With $z_i=\rho(\beta_i)$ and $Q=\varphi\circ\rho$, (1) becomes

$$\dot a=\sum_ic_i\,Q(\beta_i),\qquad\dot\beta_i=c_i\,a,\qquad g=a\sum_ic_i\,Q(\beta_i),\qquad Q'=(\rho')^2>0.\tag{3}$$

**Lemma 2.** *$J$ can be chosen such that $Q$ is not a polynomial.* First let $\varphi'$ have a zero $z_\circ$, and let $J$ end there. A solution needs infinite time to reach $z_\circ$. So $\mathcal{I}$ is unbounded on this side, and $Q$ tends to $\varphi(z_\circ)$ there. It is not constant, so it is not a polynomial. Now let $\varphi'$ have no zero, and let $Q$ be a polynomial. Then $J=\mathbb{R}$, and $\rho'$ is bounded on bounded sets, so $\mathcal{I}=\mathbb{R}$. $Q'=(\rho')^2$ is a positive polynomial of an even degree $r-1$. If $r=1$, then $\rho'=\varphi'(\rho)$ is constant and $\varphi$ is affine. If $r\ge3$, then $\lvert\rho(\beta)\rvert$ grows like $\lvert\beta\rvert^{(r+1)/2}$ and $\lvert Q\rvert$ like $\lvert\beta\rvert^r$ on both sides, so $\lvert\varphi(z)\rvert$ grows like $\lvert z\rvert^{2r/(r+1)}$ on both sides. This is excluded. $\square$

**Lemma 3.** *Let $Q$ be neither a polynomial nor the sum of a polynomial and a simple pole $\frac{\alpha}{\beta-\beta_\star}$ with real $\beta_\star$. Then there are $c_1>\ldots>c_q>0$ for which the supposition of Lemma 1 holds.*

*Proof.* $\mathcal{A}^kg$ is a polynomial in $a$ of degree $k+1$ with the leading coefficient $A_k(\beta)=\sum_ic_i^{k+1}Q^{(k)}(\beta_i)$, by induction from (3). So if $P$ has the degree $r$ and the leading coefficient one, $P(\mathcal{A})\mathcal{A}^kg$ has the degree $k+r+1$ and the leading coefficient $A_{k+r}$. Suppose that the supposition fails for $P$. Then all minors of size $q+1$ of the differentials in $(a,\beta)$ are zero everywhere, and so are their leading coefficients in $a$. These are the minors of the matrix with the rows $\bigl((k+1)A_k,\,c_1^{k+1}Q^{(k+1)}(\beta_1),\ldots,c_q^{k+1}Q^{(k+1)}(\beta_q)\bigr)$, $k\ge r$. So at every $\beta$ there is a vector $v\ne0$ with

$$v_0\,(k+1)A_k+\sum_iv_i\,c_i^{k+1}Q^{(k+1)}(\beta_i)=0\qquad\text{for all }k\ge r.$$

Take all $\beta_i$ equal to one number $\beta$ at which no derivative of $Q$ is zero. It exists, because $Q$ is not a polynomial. With $\varrho_k=Q^{(k)}(\beta)/k!$ the equation is $v_0\,\varrho_k\sum_ic_i^{k+1}+\varrho_{k+1}\sum_iv_ic_i^{k+1}=0$. If $v_0=0$, then $v=0$ by Vandermonde. So let $v_0=-1$:

$$\frac{\varrho_k}{\varrho_{k+1}}=\frac{\sum_iv_i\,c_i^{k+1}}{\sum_ic_i^{k+1}}\qquad\text{for all }k\ge r.\tag{4}$$

The right side is $v_1+O((c_2/c_1)^k)$. So $\lvert v_1\rvert$ is the radius of convergence of the Taylor series of $Q$ at $\beta$, and it is finite and not zero. And $\varrho_k=\alpha_1v_1^{-k}\bigl(1+O((c_2/c_1)^k)\bigr)$ with $\alpha_1\ne0$. So the only singularity of $Q$ in the disc around $\beta$ with the radius $\lvert v_1\rvert c_1/c_2$ is a simple pole at the real point $\beta+v_1$. If the supposition failed for some $P$ for every choice of the $c_i$, this would hold for $c_2/c_1$ as small as we like, so $Q=\frac\alpha{\beta-\beta_\star}+Q_1$ with an entire function $Q_1$. (For $q=1$ the right side of (4) is $v_1$, and $Q_1$ is a polynomial at once.) The Taylor coefficients of $Q_1$ decay faster than every exponential. So by (4), for any fixed $c$, the difference of the right side and $v_1$, which is $\sum_{i\ge2}(v_i-v_1)c_i^{k+1}/\sum_ic_i^{k+1}$, decays faster than every exponential. This is only possible if all $v_i$ are equal to $v_1$. Then $\varrho_k/\varrho_{k+1}=v_1$ for all $k\ge r$, and $Q_1$ is a polynomial. This case is excluded. $\square$

### Step 4: activations of exponential type

What is left is the case $Q=\frac\alpha{\beta-\beta_\star}+\text{polynomial}$ with $\alpha\ne0$. The exponential function is an example, with $Q(\beta)=-\frac1\beta$.

**Lemma 4.** *In this case the supposition of Lemma 1 holds for all $c_1>\ldots>c_q>0$.*

*Proof.* Let $\beta_1$ be the end of $\mathcal{I}$ on the side of $\beta_\star$. If it were not $\beta_\star$, then $\rho'=\pm\sqrt{Q'}$ would be bounded near it and $\rho$ would tend to a point $z_1$. If $\varphi'(z_1)\ne0$, the solution could be continued in $J$. If $\varphi'(z_1)=0$, it would reach a point at rest in finite time. Both are impossible. So $\mathcal{I}$ ends at $\beta_\star$. We may assume that $\beta_\star=0$ and that $\mathcal{I}$ is on the left of it. (Otherwise replace $a$, $\beta$, $Q(\beta)$ by $-a$, $-\beta$, $-Q(-\beta)$, which does not change (3).) Since $Q'>0$, $Q(\beta)=-\frac\kappa\beta$ plus a polynomial, with $\kappa>0$.

*The motion.* Let $s(\tau)=\int_0^\tau a$, so $\beta_i(\tau)=\beta_i+c_is(\tau)$. Let $E=\frac12a^2$ and $\Pi'=Q$. By (3)

$$\dot E=\Gamma_u,\qquad E=h(s):=E(0)+\sum_i\bigl(\Pi(\beta_i+c_is)-\Pi(\beta_i)\bigr).$$

Let the numbers $-\beta_i/c_i$ be all different, and let $s_\star$ be the smallest. $h$ tends to $\infty$ for $s\to s_\star$, since $\Pi(\beta)=-\kappa\log\lvert\beta\rvert$ plus a polynomial. Let $a>0$ be so large that $h>0$ on $[0,s_\star)$. These $u$ form an open set. The motion reaches $s_\star$ in the finite time $\tau_\star=\int_0^{s_\star}(2h)^{-1/2}\,\mathrm{d}s$. We show that at these $u$ there is no $P\ne0$ and no $v\ne0$ with $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\,\partial_v\Gamma_u=0$. Suppose that there is. Then $\partial_v\Gamma_u$ is an exponential polynomial, and $\omega(\tau)=\partial_vE(\tau)$, whose derivative it is, is analytic on the whole real line.

*Near the singular time.* Let $\nu=s_\star-s$. Then $h=\kappa\log\frac1\nu+\Omega_1(\nu)$ with a function $\Omega_1$ that is analytic near zero. Let $\chi=\exp(-E/\kappa)$. The equation $E=h$ is $\nu\exp(-\Omega_1(\nu)/\kappa)=\chi$. So $\nu$ is an analytic function of $\chi$ near zero, and

$$\dot E=\sqrt{2E}\;\Bigl(\frac\kappa\nu-\Omega_1'(\nu)\Bigr)=\sqrt{2E}\,\sum_{k\ge-1}\varpi_k\chi^k,\qquad\varpi_{-1}>0,\qquad\nu=\frac{\kappa}{\varpi_{-1}}\,\chi\,(1+O(\chi)),\tag{5}$$

with coefficients $\varpi_k$ that depend on $u$. Let $\varpi_k'=\partial_v\varpi_k$. The derivative of (5) in the direction $v$ is

$$\dot\omega=\Lambda\,\omega+\sqrt{2E}\,\sum_{k\ge-1}\varpi_k'\chi^k,\qquad\Lambda=\frac{\sqrt{2E}\,\varpi_{-1}}{\kappa\chi}\Bigl(1+\frac\kappa{2E}+O(\chi)\Bigr),\tag{6}$$

where $\Lambda$ is the derivative of the right side of (5) in $E$. Let $\vartheta=\tau_\star-\tau$. From $\vartheta=\int_0^\nu(2h)^{-1/2}\,\mathrm{d}\nu'$ we get $\nu=\vartheta\sqrt{2E}\,(1+O(\frac1E))$, so $\Lambda=\frac1\vartheta(1+O(\frac1E))$, and $E$ grows like $\kappa\log\frac1\vartheta$.

1. *All $\varpi_k'$ are zero.* The function $\dot E$ solves $\dot\omega=\Lambda\omega$ too. So $\omega$ is a multiple of $\dot E$ near $\tau_\star$. But $\dot E$ is unbounded and $\omega$ is not. So $\omega=0$ near $\tau_\star$, and everywhere.
2. *$\varpi_{-1}'\ne0$.* $\omega$ and $\dot\omega$ are bounded, so (6) gives $\omega=\alpha_2\bigl(1-\frac\kappa{2E}+O(E^{-2})\bigr)+O(\vartheta)$ with $\alpha_2=-\kappa\varpi_{-1}'/\varpi_{-1}\ne0$. So $\omega-\omega(\tau_\star)$ is of the order $\frac1E$, which is that of $1/\log\frac1\vartheta$. For an analytic function it is $O(\vartheta)$. This is a contradiction.
3. *$\varpi_{-1}'=0$, and $k\ge0$ is the smallest index with $\varpi_k'\ne0$.* Then $\omega\to0$ by (6), and $\omega$ is not zero everywhere. So $\omega=\alpha_3\vartheta^j(1+O(\vartheta))$ with $j\ge1$ and $\alpha_3\ne0$, and $\dot\omega-\Lambda\omega=-(j+1)\alpha_3\vartheta^{j-1}(1+o(1))$. By (6) this is $\sqrt{2E}\,\varpi_k'\chi^k(1+O(\chi))$, which is of the order $E^{(k+1)/2}\,\vartheta^k$. The ratio of the two is of the order $E^{(k+1)/2}\,\vartheta^{k+1-j}$ and tends to zero or to infinity. This is a contradiction.

So $\omega=0$. Since $a>0$ on $[0,\tau_\star)$, $\partial_va(\tau)=0$ there, and so $\partial_vs(\tau)=0$. The derivative of $\dot a$ in the direction $v$ is then $\sum_ic_iv_iQ'(\beta_i+c_is)=0$ for all $s\in[0,s_\star)$. Each term with $v_i\ne0$ has a double pole at $s=-\beta_i/c_i$, and these points are different. So all $v_i$ are zero, and $v_0=\partial_va(0)=0$. This contradicts $v\ne0$. $\square$

By Lemmas 2 to 4 the supposition of Lemma 1 holds for some choice of the $c_i$. So the claim is proved, and with it parts 1 and 2.

### Step 5: gradient descent and affine activations

Let $\Psi_\eta(\theta)=\theta-\eta\nabla\mathcal{L}(\theta)$ be one step. For an analytic function $F$ of the weights $\frac1\eta(F\circ\Psi_\eta-F)$ converges for $\eta\to0$ to the derivative of $F$ along gradient flow, together with its derivatives and uniformly on compact sets. So the difference of order $k$ of the losses after $0,1,\ldots,k$ steps, divided by $\eta^k$, converges to $F_k$ in the same sense. At a training set and a start for which the claim holds, the differentials of the losses after the steps therefore span $N$ dimensions for small $\eta>0$. The losses are analytic in the learning rate, the training set and the start. So this is true at almost every triple, and part 1 follows as before. That consecutive losses are enough for part 2 follows as above, with the composition with one step in place of the derivative along the flow. For almost every training set and learning rate the determinant of the derivative of $\Psi_\eta$ is not zero at almost every start, because it is one for $\eta=0$. So one step maps open sets to sets with inner points.

For $\varphi(z)=z$ see [[The smallest exact state of a wide two-layer linear network is its function together with its tangent kernel]], used in the span of the inputs. For $\varphi(z)=\alpha z+\alpha'$ all neurons $(a_j,w_j)$ obey the same affine equation, whose coefficients depend on the residuals $f(x_i)-y_i$ alone. So the sums $\sum_j(a_j,w_j)(a_j,w_j)^\top$ and $\sum_j(a_j,w_j)$ over the neurons, with the $w_j$ restricted to the span of the inputs, obey an equation of their own, and they determine the outputs. $\square$

> [!notation]
> - $F_k$ — the derivative of order $k$ of the loss at the time zero, as a function of the start.
> - $\gamma_j$ — coefficients of a linear relation.
> - $M$ — the size of the labels.
> - $c_i$ — the label of the example $i$ divided by $M$.
> - $G$ — the sum of the outputs with the weights $c_i$.
> - $g$ — the part of one neuron in $G$.
> - $z_i$ — the input of the neuron on the example $i$.
> - $u$ — the state $(a,z)$ of one neuron.
> - $J$ — an interval on which the slope of the activation has no zero.
> - $\mathcal{U}$ — the set of the states of a neuron with $z_i\in J$. $\mathcal{U}_1$ is a dense part of it.
> - $\tau$ — the time for the motion of a neuron.
> - $\Phi_\tau$ — the motion (1) of one neuron during the time $\tau$.
> - $\Gamma_u$ — the curve of $g$ along this motion.
> - $\mathcal{A}$ — the derivative along the motion.
> - $v$ — a direction in the space of the states.
> - $V_u$ — the derivatives of the curve in all directions.
> - $P$ — a polynomial.
> - $\mathcal{W}$ — the sum of the spaces of the neurons that are already found.
> - $\varsigma$ — a small time.
> - $\mathcal{S}_\varsigma$ — the shift of a function by $\varsigma$.
> - $\psi_\varsigma$ — an element of $V_u$ whose shift is in $\mathcal{W}$.
> - $h$ — in step 2 an order of differentiation, in step 4 the function that gives $E$ from $s$.
> - $\rho$ — a solution of $\rho'=\varphi'(\rho)$.
> - $\mathcal{I}$ — the interval on which it is defined.
> - $\beta_i$ — the time at which $\rho$ is at $z_i$.
> - $Q$ — the activation along this solution.
> - $\Pi$ — an integral of $Q$.
> - $r$ — a degree.
> - $A_k$ — a leading coefficient.
> - $\varrho_k$ — the Taylor coefficients of $Q$.
> - $\alpha$ — a constant, also with an index.
> - $\beta_\star$ — the place of a pole of $Q$.
> - $\kappa$ — its strength.
> - $s$ — the integral of $a$ over the time. $s_\star$ is where it ends, at the time $\tau_\star$.
> - $E$ — half the square of $a$.
> - $\omega$ — its derivative in the direction $v$.
> - $\nu$ — the distance of $s$ from $s_\star$.
> - $\Omega_1$ — an analytic function.
> - $\chi$ — the exponential of $-E/\kappa$.
> - $\varpi_k$ — coefficients that depend on the start of the neuron.
> - $\Lambda$ — a rate.
> - $\vartheta$ — the time that is left until $\tau_\star$.
> - $\Psi_\eta$ — one step of gradient descent.

## Evidence

The proof does not use a computer. As a check, the experiment computes the rank of the derivatives of the loss curve in the weights in exact arithmetic modulo a prime, for the square, the cube, the hyperbolic tangent, the logistic function and the exponential function. For all 36 shapes with at most three inputs, three units and four examples the rank is $N$ for gradient flow, and for the two polynomials also for gradient descent. The same is true with two outputs, where the number of weights that the training set sees is $m(q+2)$.

## Remarks

- **What it says.** A linear network of any width has an exact state of a fixed size, its function and its tangent kernel. One would like to have such a state for networks that learn features with a real activation. For a typical finite training set there is none: the exact state is the network. This holds at every width, already for one training example, where a linear network needs two numbers and this one $2m$. The number grows with the width without a bound.
- **Where closed equations come from.** Exact equations for a few order parameters are known for other activations in special settings: many inputs from a rotationally symmetric law and a fresh example in every step ([[Closure of training on a small state]] lists them). They use a symmetry of the law of the data, which a typical finite training set does not have. The theorem says that a closed theory for such training sets has to be approximate, or has to give up a part of the loss curve.
- **It is about exact prediction.** Most of the $N$ numbers can change the curve by amounts too small to see. How many matter up to an error is another question ([[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]]).
- **The reason.** With large labels every neuron climbs the same landscape on its own. The loss curve is then a sum of single curves, one for each neuron. A sum of $m$ such curves hides a neuron only if the change of its curve is always in one fixed space of finite dimension. Since the landscape does not change with time, this forces the change to be a sum of exponentials times polynomials, which is what linear equations give and others do not.
- **Kinks matter.** The ReLU is not covered. As long as no neuron changes the set of training examples on which it is active, the neurons with the same set form a linear network, and their second moments close. So a very wide ReLU network has a smaller exact state for such times. Its size is bounded by the number of possible sets.
- **Both layers are trained.** If the output weights are fixed at one, the square activation has a smaller state: $f(x)=x^\top W^\top Wx$ closes on $W^\top W$ ([[yang2026spectral]]).
- **Several outputs.** With labels that are large for one output only, the proof gives the lower bound $m(q+1)$ for any number of outputs. By the experiment the number for $c$ outputs seems to be $m(q+c)$.
- **The excluded powers.** For the activations that the assumption excludes, $Q$ is a polynomial, and for the training sets of step 1 the curve of a neuron has a bounded number of parameters. Whether the theorem holds for them is open.
- **What was known.** That the rank of the derivatives of an output along a flow counts what the output reveals is standard in control theory. For units that square their input, [[yang2026spectral]] shows that one exact loss curve on Gaussian inputs determines the state $W^\top W$ up to signs. We did not find a theorem that rules out a smaller exact state for nonlinear networks.
