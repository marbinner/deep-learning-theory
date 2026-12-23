---
type: result
summary: "For a real-analytic loss, the exact loss curve of one gradient flow run into a nondegenerate minimum with curvatures of no integer relation determines the number of weights and the loss at all weights, up to a rotation and a shift."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: a-loss-landscape-from-one-loss-curve
assumes: ["[[Gradient flow (definition)]]"]
uses: []
models: []
independent-of: [architecture, data, regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Let the loss $\mathcal{L}:\mathbb{R}^p\to\mathbb{R}$ be a real-analytic function of the $p$ weights. A run $\theta_t$ of [[Gradient flow (definition)|gradient flow]] converges to a local minimum $\theta_\star$. Call the run *generic* if

- (i) the Hessian at $\theta_\star$ is positive definite and its eigenvalues, the curvatures $\kappa_1,\ldots,\kappa_p$, are linearly independent over the rational numbers: no combination of them with integer coefficients is zero, except the trivial one,
- (ii) the run takes part in the motion along every eigenvector of the Hessian: the numbers $a_i$ of step 1 below are not zero. This holds for almost every start from which gradient flow converges to $\theta_\star$.

**1. One loss curve determines the landscape.** Let $\theta_t$ be a generic run for the loss $\mathcal{L}$ on $\mathbb{R}^p$, and $\tilde\theta_t$ a generic run for a loss $\tilde{\mathcal{L}}$ on $\mathbb{R}^{\tilde p}$. If the two loss curves agree on some interval of time, then $p=\tilde p$, and there is an isometry $Q$ of $\mathbb{R}^p$, a rotation or reflection with a shift, such that

$$\tilde{\mathcal{L}}=\mathcal{L}\circ Q\ \text{ on all of }\mathbb{R}^p\qquad\text{and}\qquad\theta_t=Q\,\tilde\theta_t\ \text{ for all }t .$$

So the curve of a single run contains the loss at all weights, also far from the run, with all other minima. An isometry never changes the curve.

**2. Smooth is not enough.** Let $p\ge2$. For the loss curve of each generic run there is a loss of *one* weight with two continuous derivatives and a nondegenerate minimum that has the same loss curve for $t\ge0$. It is real-analytic along its run and not analytic at its minimum.

**3. Steps of finite size.** Let two runs of [[Gradient descent (definition)|gradient descent]] with the same learning rate $\eta$ converge to nondegenerate minima with $\eta\kappa_i<1$. Let the numbers $1-\eta\kappa_i$ be multiplicatively independent for each: no product of integer powers of them is one, except the trivial one. Let (ii) hold with the numbers of step 5. If the losses agree at all steps from some step on, then $p=\tilde p$ and $\tilde{\mathcal{L}}=\mathcal{L}\circ Q$ as in part 1, and $\theta_k=Q\,\tilde\theta_k$ for all large $k$.

> [!notation]
> - $\theta_\star$ — the minimum to which the run converges.
> - $\kappa_i$ — the curvatures: the eigenvalues of the Hessian at the minimum.
> - $a_i$ — the size of the mode $i$ of the run.
> - $u_i$ — the component of the distance from the minimum along the eigenvector $i$.
> - $\zeta_i$ — the mode $i$: the function $a_i\exp(-\kappa_it)$ of time.
> - $\alpha$ — a list of $p$ integers that are not negative. $\lvert\alpha\rvert$ is their sum, $\alpha\cdot\kappa=\sum_i\alpha_i\kappa_i$ and $\zeta^\alpha=\prod_i\zeta_i^{\alpha_i}$. $1_i$ is the list with a one at the place $i$ and zeros elsewhere.
> - $\beta$ — another list of this kind.
> - $T_\alpha$ — the Taylor coefficients of the loss at the minimum in the directions of the eigenvectors.
> - $C_\alpha$ — the coefficients of the loss curve as a power series in the modes.
> - $\mu_\alpha$ — the factor of $T_\alpha$ in $C_\alpha$.
> - $\tau_i$ — rational numbers that are not negative.
> - $\mathcal{E}$ — the set of the rates that occur in the loss curve.
> - $\varrho_j$ — the list of steps 4 and 5: the curvature of each mode, as often as $\alpha$ says.
> - $\Lambda$ — the sum of this list. $\Lambda_1=\Lambda-\varrho_1$ is the sum without its first entry.
> - $q_i$ — the factor $1-\eta\kappa_i$ of the mode $i$ in one step of gradient descent.
> - $Q$ — an isometry.
> - $F$ — the loss curve as a function of time in part 2.
> - $V$ — the loss of one weight in part 2.
> - $g$ — the function of a rate whose values at the entries of the list add up to $\mu_\alpha-1$ in part 3.

## Proof

### Step 1: the loss curve is a power series in the modes

By (i) no curvature is a sum of two or more curvatures, with repetition. So by the linearization theorem of Poincaré there are analytic coordinates near $\theta_\star$ in which gradient flow is linear. In terms of $u_i$, the component of $\theta-\theta_\star$ along the eigenvector $i$, this says that for all large $t$

$$u_i=\zeta_i+\sum_{\lvert\beta\rvert\ge2}u_{i,\beta}\,\zeta^\beta,\qquad \zeta_i=a_i\exp(-\kappa_it),\tag{1}$$

with absolute convergence and coefficients $u_{i,\beta}$ that do not depend on the run. The number $a_i$ is the coordinate $i$ of the run at a time $t_0$, times $\exp(\kappa_it_0)$. It does not depend on $t_0$. It is zero only on a surface of lower dimension, so (ii) holds for almost every start. Write

$$\mathcal{L}=\mathcal{L}(\theta_\star)+\tfrac12\sum_i\kappa_iu_i^2+\sum_{\lvert\alpha\rvert\ge3}T_\alpha u^\alpha .$$

Then for large $t$

$$\mathcal{L}(\theta_t)=\mathcal{L}(\theta_\star)+\sum_{\lvert\alpha\rvert\ge2}C_\alpha\,\zeta^\alpha=\mathcal{L}(\theta_\star)+\sum_{\lvert\alpha\rvert\ge2}C_\alpha\,a^\alpha\exp(-(\alpha\cdot\kappa)\,t).\tag{2}$$

By (i) the rates $\alpha\cdot\kappa$ are different for different $\alpha$, and only finitely many of them are below any bound. So the loss curve at late times determines all rates with $C_\alpha\neq0$ and the numbers $C_\alpha a^\alpha$, one after the other. The loss curve is a real-analytic function of time, so an interval determines it at all times.

### Step 2: the curve determines the curvatures

The terms of order two in (2) come from $\frac12\kappa_i\zeta_i^2$ only. So $C_\alpha=\frac12\kappa_i$ if $\alpha$ has a two at the place $i$ and zeros elsewhere, and $C_\alpha=0$ for the other $\alpha$ with $\lvert\alpha\rvert=2$. Let $\mathcal{E}$ be the set of the rates in (2) with $C_\alpha\neq0$. It contains all $2\kappa_i$, and all its elements are sums of curvatures. Consider all finite sums of elements of $\mathcal{E}$ with rational coefficients that are not negative. These are the sums $\sum_i\tau_i\kappa_i$ with rational $\tau_i\ge0$. By (i) the $\tau_i$ are unique. So the only elements that are not the sum of two others of different directions are the multiples of single curvatures. This describes the $p$ rays of the multiples of each curvature in terms of $\mathcal{E}$ alone. On the ray of $\kappa_i$ the smallest element of $\mathcal{E}$ is $2\kappa_i$. So the loss curve determines $p$ and all curvatures. Then $C_\alpha a^\alpha=\frac12\kappa_ia_i^2$ determines $\lvert a_i\rvert$. Choose the directions of the eigenvectors such that all $a_i$ are positive. So all $a_i$ and all $C_\alpha$ are determined.

### Step 3: the curve determines all Taylor coefficients

Let $\lvert\alpha\rvert\ge3$. Where does $T_\alpha$ enter in (1) and (2), at the lowest orders? In (2) it enters directly with $T_\alpha \zeta^\alpha$. In (1) it enters through $\dot u_i=-\kappa_iu_i-\partial\mathcal{L}_{\ge3}/\partial u_i$, where $\mathcal{L}_{\ge3}$ is the part of the loss from the third order on. For $\beta=\alpha-1_i$ this equation gives $-(\beta\cdot\kappa)u_{i,\beta}=-\kappa_iu_{i,\beta}-\alpha_iT_\alpha$ plus terms with Taylor coefficients of lower order. So

$$u_{i,\alpha-1_i}=\frac{\alpha_i\,T_\alpha}{\alpha\cdot\kappa-2\kappa_i}+\text{terms of lower order}.$$

This contributes $\kappa_iu_{i,\alpha-1_i}$ to $C_\alpha$, through $\frac12\kappa_iu_i^2$. No other Taylor coefficient of the order $\lvert\alpha\rvert$ enters $C_\alpha$. Hence

$$C_\alpha=\mu_\alpha\,T_\alpha+\text{a polynomial in the }T_\beta\text{ with }\lvert\beta\rvert<\lvert\alpha\rvert,\qquad\mu_\alpha=1+\sum_i\frac{\alpha_i\,\kappa_i}{\alpha\cdot\kappa-2\kappa_i},\tag{3}$$

where the polynomial depends on the curvatures only. The denominators are not zero by (i). If no $\mu_\alpha$ is zero, all $T_\alpha$ are determined, one order after the other.

### Step 4: the factor is never zero

Let $\varrho_1,\varrho_2,\ldots$ be the list that contains each $\kappa_i$ as often as $\alpha_i$ says. It has at least three entries, all positive. Let $\Lambda$ be their sum. So $\mu_\alpha=1+\sum_j\varrho_j/(\Lambda-2\varrho_j)$. If all $\varrho_j$ are below $\Lambda/2$, then $\mu_\alpha>1$. Otherwise exactly one of them, say $\varrho_1$, is above $\Lambda/2$. Let $\Lambda_1=\Lambda-\varrho_1<\varrho_1$ be the sum of the others. The function $\varrho\mapsto\varrho/(\Lambda-2\varrho)$ is strictly convex on $[0,\Lambda_1]$ and zero at $\varrho=0$. So its values at the others, of which there are at least two, add up to less than its value at $\Lambda_1$, which is $\Lambda_1/(\varrho_1-\Lambda_1)$. Hence

$$\mu_\alpha<1-\frac{\varrho_1}{\varrho_1-\Lambda_1}+\frac{\Lambda_1}{\varrho_1-\Lambda_1}=0 .$$

So $\mu_\alpha\neq0$ in all cases.

*End of the proof of part 1.* The two loss curves give the same $p$, the same curvatures, the same $a_i$ and the same $T_\alpha$. Let $Q$ be the isometry that carries the minimum and the chosen eigenvectors of $\tilde{\mathcal{L}}$ to those of $\mathcal{L}$. Then $\tilde{\mathcal{L}}$ and $\mathcal{L}\circ Q$ have the same Taylor series at a point, and so they agree on $\mathbb{R}^p$, because they are analytic. By (1) $\theta_t=Q\tilde\theta_t$ for large $t$, and then for all $t$, because solutions of gradient flow are unique. $\square$

### Step 5: the other parts

*Part 2.* Let $F(t)=\mathcal{L}(\theta_t)$. The derivative $F'=-\lVert\nabla\mathcal{L}\rVert^2$ is negative, and it falls exponentially. Put

$$u(t)=\int_t^\infty\sqrt{-F'(t')}\,\mathrm{d}t',\qquad V(u(t))=F(t).$$

This defines $V$ on $(0,u(0)]$, and it is analytic there. We have $V'(u(t))=\sqrt{-F'(t)}=-\dot u(t)$. So $u(t)$ is a run of gradient flow for $V$ with the loss curve $F$. Let $\kappa_1$ be the smallest curvature. By (2) and (ii) $F'$ is a constant times $\exp(-2\kappa_1t)$ up to a factor that tends to one, and the same holds after differentiation. So $V'\to0$ and

$$V''(u(t))=-\frac{F''(t)}{2F'(t)}\to\kappa_1>0\qquad(t\to\infty).$$

Put $V(0)=\mathcal{L}(\theta_\star)$ and $V(-u)=V(u)$, and extend $V$ beyond $u(0)$ with two continuous derivatives. If $V$ were analytic at $u=0$, then steps 1 and 2 for $V$ would give that the number of curvatures is one, and not $p\ge2$.

*Part 3.* The linearization theorem holds for maps as well. So for large $k$ the weights after $k$ steps are given by (1) with $\zeta_i=a_iq_i^k$ and $q_i=1-\eta\kappa_i\in(0,1)$, and the loss by (2) with $q^\alpha=\prod_iq_i^{\alpha_i}$ to the power $k$ in place of the exponentials. The $q^\alpha$ are different for different $\alpha$. So step 2 holds with $-\log q_i$ in place of $\kappa_i$. In step 3 one step of gradient descent gives $q^\beta u_{i,\beta}=q_iu_{i,\beta}-\eta\alpha_iT_\alpha$ plus lower orders for $\beta=\alpha-1_i$, and hence

$$\mu_\alpha=1+\sum_i\frac{\alpha_i\,q_i\,(1-q_i)}{q_i^2-q^\alpha}.$$

Now let the list of step 4 contain each $-\log q_i$ as often as $\alpha_i$ says. Then $\mu_\alpha=1+\sum_jg(\varrho_j)$ with $g(\varrho)=(\exp(\varrho)-1)/(1-\exp(2\varrho-\Lambda))$. If all $\varrho_j$ are below $\Lambda/2$, then $\mu_\alpha>1$. If $\varrho_1$ is above $\Lambda/2$, then $g$ is strictly convex on $[0,\Lambda_1]$, as a product of two increasing convex functions that are not negative, and $g(0)=0$. So the terms of the others add up to less than $g(\Lambda_1)$. A direct calculation gives $g(\varrho_1)+g(\Lambda_1)=-1$. So $\mu_\alpha<0$ again. The rest is as in part 1. $\square$

## Evidence

In exact arithmetic the Taylor coefficients of random losses with one to four weights were recovered from the coefficients $C_\alpha$ and the curvatures by (3): all 222 coefficients for gradient flow and all 222 for gradient descent, up to the order 9 for one weight and 5 for four. For a loss with two weights the loss curve of a simulated run agrees with (2) up to the order 12, with a relative error below $10^{-6}$.

## Remarks

- **How one curve can contain a landscape.** The loss is a function of $p$ variables and the curve a function of one. But the curve is a sum of exponentials with one rate for each $\alpha$, and there is one Taylor coefficient for each $\alpha$ as well. The rates keep apart what belongs to different directions.
- **It is not a way to measure a landscape.** The terms of (2) with large rates are extremely small when the curve is seen, and rates such as $\kappa_1+2\kappa_2$ and $3\kappa_1$ can be very close. The theorem is about exact curves.
- **When the conditions fail.** Condition (i) needs a minimum that is isolated and nondegenerate. So it fails for a network that fits its training set exactly under the squared loss with more weights than outputs on the training set, because the Hessian then has the eigenvalue zero. It also fails where a continuous change of the weights leaves the network as it is, as in ReLU networks and for neighbouring linear layers. And it fails if two curvatures are equal, as for one linear layer with several outputs. It can hold for a network with an analytic activation, fewer weights than examples and an error that stays positive.
- **Condition (i) cannot be dropped.** The loss $\frac12(\theta_1^2+2\theta_2^2)$ of two weights, started at $(1,1)$, has the loss curve $\frac12\exp(-2t)+\exp(-4t)$. With $\varrho=\exp(-t)$ and the increasing analytic function $u(\varrho)=\int_0^\varrho\sqrt{1+4\varrho'^2}\,\mathrm{d}\varrho'$, the real-analytic loss $V(u(\varrho))=\frac12\varrho^2+\varrho^4$ has one weight and the same curve. So then the curve does not even determine the number of weights.
- **The first steps of gradient descent.** In part 3 the runs may differ in the first steps, because two weights can move to the same place. An example is the loss $\frac12u^2+\frac14u^3+\frac14u^4-\frac14u^5$ of one weight with the learning rate $\frac12$. It has the value $\frac34$ at $u=1$ and at $u=-1$, and from both the first step goes to $u=\frac14$.
- **Earlier work.** [[yang2026spectral]] uses the same expansion with rates that are independent over the rational numbers to recover the start and the teacher of a quadratic network from one loss curve (Theorems 6.1 and 6.4). [[guillemin2007inverse]] prove that the low eigenvalues of a quantum particle in a potential, for all small values of Planck's constant, determine the potential if it is analytic, symmetric under all reflections of the coordinates, and has a minimum whose frequencies are linearly independent over the rational numbers (Theorem 1.1). They also find the Taylor coefficients one order after the other. In the searches made for this page no earlier statement turned up that the loss along one run determines the landscape.
