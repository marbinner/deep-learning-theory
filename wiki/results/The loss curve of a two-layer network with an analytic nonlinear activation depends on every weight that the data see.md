---
type: result
summary: "For one output and a real-analytic activation that is not affine, no continuous exact state is smaller than the set of weights that the training set sees: for typical data the loss curve depends on each of them, at every width."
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

is trained in both layers on $n$ examples in $\mathbb{R}^d$ with the [[Squared loss|squared loss]] $\mathcal{L}=\frac12\sum_i(f(x_i)-y_i)^2$. The activation is [[Real-analytic activation that is not affine|real-analytic and not affine]]. Let

$$q=\min(n,d),\qquad N=m\,(q+1).$$

If the training inputs span $q$ dimensions, as almost all training sets do, $N$ is the number of weights that the training set sees: the $a_j$, and the components of the $w_j$ in the span of the inputs. The other components never move under [[Gradient flow (definition)|gradient flow]] or [[Gradient descent (definition)|gradient descent]] and do not change the loss. So these $N$ weights are an exact closed state. The theorem says that for almost every training set there is no smaller one that is continuous.

**1. No smaller state.** For [[Training sets outside a null set|almost every training set]], every exact [[Predictive summary of training|predictive summary]] of gradient flow on any nonempty open set of starts has at least $N$ numbers.

**2. The loss curve determines the weights.** For almost every training set, [[Starts outside a null set|almost every start]] has a neighbourhood in which the present loss and its first $N-1$ derivatives in time determine all $N$ weights that the training set sees.

**3. Steps of finite size.** For almost every pair of a training set and a learning rate, parts 1 and 2 hold for gradient descent, with the losses after the next $N-1$ steps in place of the derivatives.

**4. Affine activations are the exception.** For $\varphi(z)=z$, gradient flow and almost every training set the number is $\frac{q(q+3)}2$ at every width $m\ge q$. For gradient descent it is larger by one if $q\ge2$ and $m\ge q+1$. For every affine activation there is a closed state whose size does not depend on the width.

With a bias in every hidden unit the statements 1 to 3 hold with $\min(n,d+1)$ in place of $q$.

```figure
id: numbers-that-a-nonlinear-network-needs
title: The smallest exact state of a trained network
about: Gradient flow on a two-layer network without bias, with 4 inputs and one output, on at least 4 typical examples, by its width. With a real-analytic activation that is not affine the smallest continuous state that determines the rest of the loss curve has as many numbers as there are weights, 5 for each unit. For a linear network it has 14 at every width of at least 4.
x: width | 4 .. 24
y: numbers | 0 .. 125
series: analytic nonlinear activation | 5 * x
series: linear activation | 14 + 0 * x
```

> [!notation]
> - $a_j$ — the output weight of the unit $j$.
> - $q$ — the smaller of the number of examples and the input dimension. $q'$ is a number of outputs.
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

Let $V'\subset V_u$ be the span of the $\psi_\varsigma$ with $\varsigma$ in this interval, and choose a basis $\psi_{\varsigma_1},\ldots$ of $V'$ among them. The derivatives of $\psi_\varsigma$ in $\varsigma$ are in $V'$. So (2) at $\varsigma_1,\ldots$ says that the derivative of order $h$ in $\tau$ of each basis function is a combination, with constant coefficients, of derivatives of lower order of the basis functions. This is a linear differential equation with constant coefficients. So all functions in $V'$ are *exponential polynomials*, which are sums of terms $\tau^k\exp(\alpha\tau)$ with complex $\alpha$. (For a space that is invariant under all shifts this is a classical fact.)

So for every $u\in\mathcal{U}_1$ there is a small $\varsigma$ for which $\mathcal{S}_\varsigma\psi_\varsigma$ is a nonzero exponential polynomial in $\mathcal{W}$. The exponential polynomials in $\mathcal{W}$ have finite dimension. So there is one polynomial $P\ne0$ with $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\psi=0$ for all of them. This operator commutes with shifts, so $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\psi_\varsigma=0$, and $\psi_\varsigma=\partial_v\Gamma_u$ with some $v\ne0$. This contradicts the supposition for $P$ at every $u\in\mathcal{U}_1$, and so at every $u$, since the minors are analytic. $\square$

Of the functions $\partial_v\Gamma_u$ the proof uses only this: they are linear in $v$ and analytic in $u$ and $\tau$, and $V_{\Phi_\varsigma u}=\mathcal{S}_\varsigma V_u$ for almost every $u$ and small $\varsigma$. Step 5 uses the lemma for other functions of this kind.

### Step 3: one neuron

*Straight coordinates.* Let $\rho$ be a solution of $\rho'=\varphi'(\rho)$ with values in $J$ on an interval $\mathcal{I}$ that is as large as possible. It is a one-to-one map from $\mathcal{I}$ to $J$. With $z_i=\rho(\beta_i)$ and $Q=\varphi\circ\rho$, (1) becomes

$$\dot a=\sum_ic_i\,Q(\beta_i),\qquad\dot\beta_i=c_i\,a,\qquad g=a\sum_ic_i\,Q(\beta_i),\qquad Q'=(\rho')^2>0.\tag{3}$$

From here on the state $u$ of a neuron and the direction $v=(v_0,\ldots,v_q)$ are written in the coordinates $(a,\beta)$. The change of coordinates has an invertible derivative, so the supposition of Lemma 1 does not depend on it.

**Lemma 2.** *$J$ can be chosen such that $Q$ is not a polynomial, unless $\varphi'$ has no zero and $Q$ is a polynomial of an odd degree $r\ge3$ on the whole line.* First let $\varphi'$ have a zero $z_\circ$, and let $J$ end there. A solution needs infinite time to reach $z_\circ$. So $\mathcal{I}$ is unbounded on this side, and $Q$ tends to $\varphi(z_\circ)$ there. It is not constant, so it is not a polynomial. Now let $\varphi'$ have no zero, and let $Q$ be a polynomial. Then $J=\mathbb{R}$, and $\rho'$ is bounded on bounded sets, so $\mathcal{I}=\mathbb{R}$. $Q'=(\rho')^2$ is a positive polynomial of an even degree $r-1$. If $r=1$, then $\rho'=\varphi'(\rho)$ is constant and $\varphi$ is affine. $\square$

**Lemma 3.** *Let $Q$ be neither a polynomial nor the sum of a polynomial and a simple pole $\frac{\alpha}{\beta-\beta_\star}$ with real $\beta_\star$. Then there are $c_1>\ldots>c_q>0$ for which the supposition of Lemma 1 holds.*

*Proof.* $\mathcal{A}^kg$ is a polynomial in $a$ of degree $k+1$ with the leading coefficient $A_k(\beta)=\sum_ic_i^{k+1}Q^{(k)}(\beta_i)$, by induction from (3). So if $P$ has the degree $r$ and the leading coefficient one, $P(\mathcal{A})\mathcal{A}^kg$ has the degree $k+r+1$ and the leading coefficient $A_{k+r}$. Suppose that the supposition fails for $P$. Then all minors of size $q+1$ of the differentials in $(a,\beta)$ are zero everywhere, and so are their leading coefficients in $a$. These are the minors of the matrix with the rows $\bigl((k+1)A_k,\,c_1^{k+1}Q^{(k+1)}(\beta_1),\ldots,c_q^{k+1}Q^{(k+1)}(\beta_q)\bigr)$, $k\ge r$. So at every $\beta$ there is a vector $v\ne0$ with

$$v_0\,(k+1)A_k+\sum_iv_i\,c_i^{k+1}Q^{(k+1)}(\beta_i)=0\qquad\text{for all }k\ge r.$$

Take all $\beta_i$ equal to one number $\beta$ at which no derivative of $Q$ is zero. It exists, because $Q$ is not a polynomial. With $\varrho_k=Q^{(k)}(\beta)/k!$ the equation is $v_0\,\varrho_k\sum_ic_i^{k+1}+\varrho_{k+1}\sum_iv_ic_i^{k+1}=0$. If $v_0=0$, then $v=0$ by Vandermonde. So let $v_0=-1$:

$$\frac{\varrho_k}{\varrho_{k+1}}=\frac{\sum_iv_i\,c_i^{k+1}}{\sum_ic_i^{k+1}}\qquad\text{for all }k\ge r.\tag{4}$$

The right side is $v_1+O((c_2/c_1)^k)$. So $\lvert v_1\rvert$ is the radius of convergence of the Taylor series of $Q$ at $\beta$, and it is finite and not zero. And $\varrho_k=\alpha_1v_1^{-k}\bigl(1+O((c_2/c_1)^k)\bigr)$ with $\alpha_1\ne0$. So the only singularity of $Q$ in the disc around $\beta$ with the radius $\lvert v_1\rvert c_1/c_2$ is a simple pole at the real point $\beta+v_1$. If the supposition failed for some $P$ for every choice of the $c_i$, this would hold for $c_2/c_1$ as small as we like, so $Q=\frac\alpha{\beta-\beta_\star}+Q_1$ with an entire function $Q_1$. (For $q=1$ the right side of (4) is $v_1$, and $Q_1$ is a polynomial at once.) The Taylor coefficients of $Q_1$ decay faster than every exponential. So by (4), for any fixed $c$, the difference of the right side and $v_1$, which is $\sum_{i\ge2}(v_i-v_1)c_i^{k+1}/\sum_ic_i^{k+1}$, decays faster than every exponential. This is only possible if all $v_i$ are equal to $v_1$. Then $\varrho_k/\varrho_{k+1}=v_1$ for all $k\ge r$, and $Q_1$ is a polynomial. This case is excluded. $\square$

### Step 4: activations of exponential type

Now let $Q=\frac\alpha{\beta-\beta_\star}+\text{polynomial}$ with $\alpha\ne0$. The exponential function is an example, with $Q(\beta)=-\frac1\beta$.

**Lemma 4.** *In this case the supposition of Lemma 1 holds for all $c_1>\ldots>c_q>0$.*

*Proof.* $Q$ is analytic on $\mathcal{I}$, so $\beta_\star$ is not in $\mathcal{I}$. If the end of $\mathcal{I}$ on the side of $\beta_\star$ were not $\beta_\star$, then $\rho'=\pm\sqrt{Q'}$ would be bounded near it and $\rho$ would tend to a point $z_\circ$. If $\varphi'(z_\circ)\ne0$, the solution could be continued in $J$. If $\varphi'(z_\circ)=0$, it would reach a point at rest in finite time. Both are impossible. So $\mathcal{I}$ ends at $\beta_\star$. We may assume that $\beta_\star=0$ and that $\mathcal{I}$ is on the left of it. (Otherwise replace $a$, $\beta$, $Q(\beta)$ by $-a$, $-\beta$, $-Q(-\beta)$, which does not change (3).) Since $Q'>0$, $Q(\beta)=-\frac\kappa\beta$ plus a polynomial, with $\kappa>0$.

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

If $Q$ is not a polynomial, the supposition of Lemma 1 holds by Lemmas 3 and 4 for some choice of the $c_i$, and the claim is proved.

### Step 5: the activations that are left

By Lemma 2 what is left are activations for which $\varphi'$ has no zero and $Q$ is a polynomial of an odd degree $r\ge3$ on the whole line. An example is the function with $\varphi'(\rho(t))=\sqrt{1+t^2}$ for an integral $\rho$ of $\sqrt{1+t^2}$. The training sets of step 1 are not enough for them if $q>r$: there the curve of a neuron has at most $r+1$ parameters for every $q$.

*Other training sets.* Let $x_1=e_1$ with the label $M$, and $x_i=e_1+\varepsilon e_i$ with the label $\delta M$ for $2\le i\le q$, where $\varepsilon$ and $\delta$ are small. All other labels are zero. With a bias take $(x_1,1)=(0,1)$ and $(x_i,1)=(\varepsilon e_{i-1},1)$. As in step 1, for large $M$ the neurons move on their own. For one neuron let $z=w^\top x_1$ and $\mu_i=w^\top(x_i-x_1)$, and write $\mu$ for all the $\mu_i$. With

$$\Upsilon_\mu(z)=\varphi(z)+\delta\sum_{i=2}^q\varphi(z+\mu_i)$$

its part in $G$ is $g=a\,\Upsilon_\mu(z)$, and along the gradient of $G$

$$\dot a=\Upsilon_\mu(z),\qquad\dot z=a\,\Upsilon_\mu'(z),\qquad\dot \mu_i=\varepsilon^2\delta\,a\,\varphi'(z+\mu_i).\tag{7}$$

In the coordinates $(a,z,\mu)$ the functions $(\nabla G\cdot\nabla)^kG$ are polynomials in $\varepsilon^2$. So it is enough to find $m$ neurons at which their differentials span $N$ dimensions for $\varepsilon=0$ and some $\delta>0$. For $\varepsilon=0$ the $\mu_i$ stand still.

*Small $\delta$.* For $\varepsilon=0$ let $\Gamma_u+\delta\,\Delta_u+O(\delta^2)$ be the curve of $g$ along (7) from $u=(a,z,\mu)$. $\Gamma_u$ is the curve for one example. It does not depend on $\mu$. We divide the derivatives in the $\mu_i$ by $\delta$, which does not change a rank, and let $\delta\to0$. So it is enough to find $u_1,\ldots,u_m$ such that $\sum_j\zeta_{u_j,v_j}=0$ only if all $v_j$ are zero, where

$$\zeta_{u,v}=v_0\,\partial_a\Gamma_u+v_1\,\partial_z\Gamma_u+\sum_{i=2}^qv_i\,\partial_{\mu_i}\Delta_u.$$

Lemma 1 holds for these functions. The property for shifts follows from the one for $\delta>0$: the derivative of $a$ and $z$ at the time $\varsigma$ in $\mu_i$ is of the order $\delta$, so after the division by $\delta$ it has a limit, and it adds only multiples of $\partial_a\Gamma$ and $\partial_z\Gamma$ at the shifted state. So $\mathcal{S}_\varsigma\zeta_{u,v}=\zeta_{\Phi_\varsigma u,v'}$, where the map from $v$ to $v'$ is linear and triangular with an invertible diagonal part, and hence invertible. Here $\Phi_\varsigma$ is the motion (7) for $\varepsilon=\delta=0$, and all $u=(a,z,\mu)\in\mathbb{R}^{q+1}$ are allowed, since $J=\mathbb{R}$. So it remains to show that for every polynomial $P\ne0$ there is a $u$ for which $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\,\zeta_{u,v}=0$ only for $v=0$.

**Lemma 5.** *Let $a>0$ be large. Then $v_0\,\partial_a\Gamma_u+v_1\,\partial_z\Gamma_u$ is an exponential polynomial only for $v_0=v_1=0$.*

*Proof.* With $z=\rho(\beta)$ the motion is $\dot a=Q(\beta)$, $\dot\beta=a$. Let $\Pi'=Q$ and $E=\frac12a^2$. Then $E=\Pi(\beta)+C$ with a constant $C$. $\Pi$ is a polynomial of the even degree $r+1$ with a positive leading coefficient, since $Q$ increases. For large $a$ the function $\Pi+C$ is positive on the whole line. So $\beta$ runs through the whole line. It comes from $-\infty$ at a time $\tau_-$ and is at $\infty$ at the time $\tau_+$, and

$$\tau_+-\tau=\int_{\beta(\tau)}^\infty\frac{\mathrm{d}\beta'}{\sqrt{2(\Pi+C)}},\qquad\tau_+-\tau_-=\int_{-\infty}^\infty\frac{\mathrm{d}\beta'}{\sqrt{2(\Pi+C)}}.\tag{8}$$

The integrals are finite because $\frac{r+1}2\ge2$. Suppose that the function in the lemma is an exponential polynomial. In the coordinates $(a,\beta)$ it is $\partial_v\Gamma_u$ for some direction $v$. Because $\dot E=\Gamma_u$, the function $\omega=\partial_vE$ is analytic on the whole real line. So it is bounded near $\tau_+$ and $\tau_-$. The derivatives of the first equation in (8) and of $E=\Pi(\beta)+C$ in the direction $v$ give

$$\partial_v\tau_+=-\frac{\partial_v\beta}a-\partial_vC\int_\beta^\infty\frac{\mathrm{d}\beta'}{(2(\Pi+C))^{3/2}},\qquad\omega=Q\,\partial_v\beta+\partial_vC.\tag{9}$$

For $\tau\to\tau_+$ the product $aQ$ grows like $\beta^{(3r+1)/2}$, and the integral in (9) falls like the inverse of this. So $\omega=-aQ\,\partial_v\tau_++O(1)$. As $\omega$ is bounded, $\partial_v\tau_+=0$. In the same way $\partial_v\tau_-=0$. So the derivative of the second equation in (8) is

$$0=-\partial_vC\int_{-\infty}^\infty\frac{\mathrm{d}\beta'}{(2(\Pi+C))^{3/2}},$$

and $\partial_vC=0$. Now (9) at $\tau=0$ gives $\partial_v\beta=0$ and $\omega=0$. So $v=0$. $\square$

*The other directions.* For an analytic function $\xi$ on the line let $\mathcal{T}\xi$ be the derivative at $\delta=0$ of the curve of $g$ from the fixed start $(a,z)$ with $a>0$ if $\varphi$ is replaced by $\varphi+\delta\xi$. It is linear in $\xi$, and $\partial_{\mu_i}\Delta_u=\mathcal{T}\varphi'(\cdot+\mu_i)$.

- *$\mathcal{T}$ is one-to-one.* Let $\mathcal{T}\xi=0$. Then the derivatives of $E$, of $a$ and of $s=\int_0^\tau a$ at $\delta=0$ are zero. For $\Upsilon=\varphi+\delta\xi$ and with $s$ as the time, $\frac{\mathrm{d}E}{\mathrm{d}s}=\Upsilon(z)$, $\frac{\mathrm{d}z}{\mathrm{d}s}=\Upsilon'(z)$ and $\frac{\mathrm{d}}{\mathrm{d}s}\Upsilon(z)=\Upsilon'(z)^2$. So the derivatives of $\Upsilon(z)$, of $\Upsilon'(z)$ and of $z$ as functions of $s$ are zero at $\delta=0$. The first of them is $\xi(z)+\varphi'(z)\cdot0$. So $\xi=0$ along the curve and everywhere.
- *The functions $\varphi'(\cdot+\alpha)$, $\alpha\in\mathbb{R}$, span a space of infinite dimension.* Otherwise this space, which is invariant under shifts, consists of exponential polynomials, and $\varphi$ is one too. Then the numbers $\varphi(k)$, $k=0,1,2,\ldots$, satisfy a linear recursion, and $\sum_k\varphi(k)\iota^k$ is a rational function of the number $\iota$. But for $\beta\to\pm\infty$ the size of $\rho(\beta)$ grows like $\lvert\beta\rvert^{(r+1)/2}$ and that of $Q(\beta)$ like $\lvert\beta\rvert^r$. So, whether $\varphi$ increases or decreases, $\varphi(k)k^{-r'}$ with $r'=\frac{2r}{r+1}$ has a limit different from zero, and for $\iota\to1$ the sum is of the order $(1-\iota)^{-1-r'}$. A rational function behaves like a power with an integer exponent there. This is a contradiction, since $1<r'<2$.

Now fix $P\ne0$ and a state $(a,z)$ as in Lemma 5. The functions $\zeta$ of $\tau$ with $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\zeta=0$ form a space of finite dimension. So we can choose $\mu_2,\ldots,\mu_q$ one after the other such that the $\mathcal{T}\varphi'(\cdot+\mu_i)$ are linearly independent modulo the sum of this space and the span of $\partial_a\Gamma_u$ and $\partial_z\Gamma_u$. If $P(\frac{\mathrm{d}}{\mathrm{d}\tau})\,\zeta_{u,v}=0$, then $v_2=\ldots=v_q=0$, and by Lemma 5 $v_0=v_1=0$. So the supposition of Lemma 1 holds. This proves the claim for all activations, and with it parts 1 and 2.

### Step 6: gradient descent and affine activations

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
> - $r$ — a degree. $r'$ is the power with which an activation of step 5 grows.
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
> - $\varepsilon$ — the distance of the other inputs of step 5 from the first one.
> - $\delta$ — the size of their labels.
> - $\mu_i$ — the difference of the inputs of a neuron on the examples $i$ and one. $\mu$ stands for all of them.
> - $\Upsilon_\mu$ — the activation of a neuron, summed over the examples with their labels. $\Upsilon$ is the activation with an added function.
> - $\Delta_u$ — the derivative of the curve of a neuron in $\delta$.
> - $\zeta_{u,v}$ — the derivative of the curve in the direction $v$, with the part for $\mu$ divided by $\delta$. $\zeta$ is any function of the time.
> - $C$ — the constant of the motion of a neuron on one example.
> - $\tau_+$ — the time at which $\beta$ reaches $\infty$. $\tau_-$ is that at which it comes from $-\infty$.
> - $\xi$ — a function that is added to the activation.
> - $\mathcal{T}$ — the map from this function to the change of the curve.
> - $\iota$ — the variable of a power series.
> - $\Psi_\eta$ — one step of gradient descent.

## Evidence

The proof does not use a computer. As a check, the experiment computes the rank of the derivatives of the loss curve in the weights in exact arithmetic modulo a prime, for the square, the cube, the hyperbolic tangent, the logistic function and the exponential function. For all 36 shapes with at most three inputs, three units and four examples the rank is $N$ for gradient flow, and for the two polynomials also for gradient descent. For the activation of step 5 with $\varphi'(\rho(t))=\sqrt{1+t^2}$ it is $N$ for up to five inputs and as many examples, with one unit and with two. With two outputs the rank is $m(q+2)$, the number of weights that the training set sees, in all cases with the first five activations. With three outputs and one example it is smaller by one.

## Remarks

- **What it says.** Under gradient flow a linear network of any width has an exact state of a fixed size, its function and its tangent kernel. One would like to have such a state for networks that learn features with a nonlinear activation. For one output, an analytic activation that is not affine and a typical finite training set there is none that is continuous: the smallest exact state is the set of all weights that the training set sees. This holds at every width, already for one training example, where a linear network needs two numbers and this one $2m$.
- **Where closed equations come from.** Exact equations for order parameters are known for other activations if the inputs have a rotationally symmetric law. For Gaussian inputs, fixed output weights and small steps on fresh examples, the equations for the overlaps of the weights with each other and with a teacher do not contain the input dimension ([[arnaboldi2023highdimensional]]). [[Closure of training on a small state]] lists more cases. They use a symmetry of the law of the data, which a typical finite training set does not have.
- **What is left.** For such a network and training set a continuous closed state with fewer than $N$ numbers has to be approximate, or to be about special starts, or to predict less than the loss curve on an interval of time, for example the loss at fewer than $N$ fixed times. A piece of the curve is not easier than the whole: under gradient flow the loss is analytic in time, so every interval determines the rest. An example of special starts: if all neurons start equal they stay equal, and $q+1$ numbers are enough.
- **It is about exact prediction.** Many of the $N$ numbers may change the curve only by amounts too small to see. How many matter up to an error is another question ([[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]]).
- **The reason.** With large labels every neuron climbs the same landscape on its own. The loss curve is then a sum of single curves, one for each neuron. A sum of $m$ such curves hides a neuron only if the change of its curve is always in one fixed space of finite dimension. Since the landscape does not change with time, this forces the change to be a sum of exponentials times polynomials, which is what linear equations give and others do not.
- **"Almost every training set" cannot be dropped.** Inputs that span fewer than $q$ dimensions show fewer weights. A finer exception is the square activation with two inputs, if the training inputs are the corners of a regular polygon with its centre at zero and all labels are equal, for three corners or more than four. The loss is then the same after a rotation of all input weights, so at least one number is not needed.
- **Analytic cannot be replaced by smooth.** Take an activation with derivatives of all orders that is equal to $z$ for $z\ge1$ but not everywhere, and let $n\le d$ and $m\ge2$. Typical training inputs are linearly independent, so the inputs $w_j^\top x_i$ of the neurons can have any values. Take $a_1=1$ and $a_2=-1$, with inputs of the first two neurons that are large and differ by $y_i$ on the example $i$. For the other neurons take $a_j=0$ and inputs above one. Then the loss is zero and the tangent kernel is positive definite. Gradient flow from a start nearby makes only a short path, and the network stays linear on the training inputs for all times. So a state whose size does not depend on the width is enough there.
- **The ReLU** is an exception for the same reason. As long as no neuron changes the set of training examples on which it is active, the neurons with the same set form a linear network, and their second moments close. [[wang2026dynamical]] shows this for one input with a bias, with five moments for each set. In general there are at most $\frac{(q+1)(q+2)}2$ numbers for each possible set, whatever the width. Whether the count $N$ is right for starts from which many neurons change their sets is open.
- **Both layers are trained.** Let $W$ be the matrix with the rows $w_j$. If the output weights are fixed at one, the square activation has a state that does not grow with the width: $f(x)=x^\top W^\top Wx$ closes on $W^\top W$, which has $\frac{d(d+1)}2$ different entries ([[yang2026spectral]]).
- **Several outputs.** With labels that are large for one output only, the proof gives the lower bound $m(q+1)$ for any number of outputs. In all cases of the experiment the number for two outputs is $m(q+2)$. For $q'$ outputs the number is at most $m(q+q')$, and it is smaller if $q'\ge n+2$. Then there are $q'-n\ge2$ output directions in which all labels are zero, and rotations among them change no loss curve. This takes away $\frac{(q'-n)(q'-n-1)}2$ numbers if $m\ge q'-n-1$. For a polynomial more can be lost. For example, with one input the square gives outputs that are all multiples of $x^2$, so for three outputs at least one number is not needed, whatever the number of examples.
- **What was known.** That the rank of the derivatives of an output along a flow counts what the output reveals is standard in control theory. Lower bounds on the size of an exact state were known for other networks. For units with the centred square of their input, with output weights fixed at one, Gaussian inputs and a teacher whose eigenvalues are linearly independent over the rational numbers, one exact loss curve determines the state $W^\top W$ up to signs if it is positive definite at the start, and locally no fewer than $\frac{d(d+1)}2$ values of the loss do ([[yang2026spectral]], Theorems 6.1 and 6.2). For a model of attention that is quadratic in its weights, [[No fixed finite system of equations reproduces the training of a tied attention matrix]]. For a ReLU network with $m$ units, one input, a bias in each unit and different kinks, a smooth state that determines the whole function has at least $2m$ numbers, by the rank ([[wang2026dynamical]], Theorem 3 and the text after it). We did not find a theorem that counts the smallest state for a given finite training set and a general nonlinear activation, or one that needs only the loss curve there.
