---
type: result
summary: "A two-layer polynomial network converges to interpolation with the order at which a training response starts doubling and increasing by one between successive examples."
kind: theorem
rigor: proved
assumes: ["[[A sparse two-layer network with two final units]]", "[[Training a polynomial network on overlapping inputs and auxiliary examples]]", "[[A pair of unobserved input weights at a zero readout]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Use [[A sparse two-layer network with two final units]], [[Training a polynomial network on overlapping inputs and auxiliary examples]] and [[A pair of unobserved input weights at a zero readout]]. Run [[Gradient flow (definition)|gradient flow]] at unit speed on half the sum of the [[Squared loss|squared errors]]. Write $E_i$ for label minus prediction on main row $i$ and $\tau(t)=\int_0^t E_s(v)\,\mathrm{d}v$.

All weights converge and the [[Infinite training time|limiting predictor]] interpolates. For each $i<s$ the displacement $u_i=w_i-1$ starts at derivative order $2^i-1$ and ends at $1/2$. The integrated last residual $\tau$ starts at derivative order $2^s-1$ and ends at a strictly positive number $\tau_\star$ independent of $s$. Starting at order $k$ means the constant term and all derivatives below $k$ vanish at zero and the $k$-th derivative is nonzero.

For $j=1,2$ let $A_j(v),Z_j(v)$ solve

$$A_j'=\varphi(Z_j),\qquad Z_j'=j A_j\varphi'(Z_j),\qquad
A_j(0)=0,\qquad Z_j(0)=3/2.$$

The final units have output weights $\alpha_j(t)=A_j(\tau(t))$. Their preactivations on the last training input among the main rows are $Z_j(\tau(t))$. The limit $\tau_\star$ is the unique positive root of

$$J(\tau_\star)=1,\qquad J(v)=\sum_{j=1}^2 A_j(v)\varphi(Z_j(v)).$$

> [!notation]
> - $E_i$, $\tau$, $\tau_\star$ — residual on main example $i$, integrated last main residual and its limit.
> - $u_i$, $A_j$, $Z_j$, $J$ — displacement of the first input weight, final-unit output weight and preactivation as functions of the integral, and their combined output on the last main row.

## Proof

**Activation bounds.** Use $P,T,C,\kappa$ from [[A polynomial activation with a simple zero and a double zero]]. Direct substitution gives $0.89<D<0.90$ and $64<g(3/2)(1+D/64)<65$. On $0\le u\le1$ we have

$$P(0)=0,\quad P(1)>4.8,\quad P'(u)>0,\qquad P(1/2)=T(1/2)=1.$$

To see the derivative sign, the logarithmic derivative for $0<u\le1$ is

$$\frac2{1+u}+\frac2{1+u+\beta}+\frac2{1+u+2\beta}
+\frac1u-\frac1{2-u}
-\frac{6D(1-u)^5}{1+D(1-u)^6}.$$

The first three terms sum to at least $2.35$. The last fraction is at most three, since $v^5/(1+Dv^6)$ increases on $[0,1]$ and $D<1$. For $u\le1/2$ the middle difference is at least $4/3$, and for $u\ge1/2$ it is nonnegative and the last fraction is at most $6/32$. The simple root gives $P'(0)>0$.

The factorization of $T(u)$ has the factor $u^2(1-u)^2$ times a strictly positive function on $[0,1]$. Thus $T(0)=T'(0)=T(1)=T'(1)=0$ and $T''(0)>0$. Since $u^2(1-u^2)^2\le4/27$ on this interval,

$$0\le T(u)
\le \frac{\beta^6}{64}\frac4{27}(1+2\beta)(3+2\beta)
\left(1+0.9(2+2\beta)^6\right)<2.6.$$

Finally $\kappa\ge\varphi(5/2)>10$, whereas $\varphi(2)<5$ and $\varphi(3)=0$. So $2<C<3$ and $\varphi'(C)=0$. This stationary point is unique in $(2,3)$. Indeed the second derivative of $\log\varphi(v)$ there is at most

$-\frac{1}{(3-v)^2}+30D(v-2)^4<0,$

by differentiating the logarithms of the factors and using $(v-2)^4(3-v)^2\le16/729$.

**The two final units.** The $\rho_j$ weights see zero input throughout training. For $\omega_1$ the preactivation on main row $s$ is $\omega_1$ itself. For the second unit it is $\omega_2+\xi$, and both summands receive the same update. The chain rule with $\dot\tau=E_s$ thus gives precisely the stated scalar equations, with multiplier two in $Z_2'$. Composing their solution with $\tau$ is valid even when the residual changes sign, by uniqueness. Also $\omega_2-\xi$ remains $3/2$.

For positive argument, $A_j$ stays nonnegative and $Z_j$ stays in $[3/2,C]$, since $\varphi$ is positive there, $\varphi'(3/2)>0$ and $\varphi'(C)=0$. Along the solution $\varphi(Z_j)$ is nondecreasing there by the equation for $Z_j$, hence at least one. This gives global existence by boundedness of $A_j'$ and the bound on $Z_j$. Reflection in zero gives odd $A_j$ and even $Z_j$. Thus $J$ is odd and

$$J'(v)=\sum_{j=1}^2\left(\varphi(Z_j)^2+j A_j^2\varphi'(Z_j)^2\right)\ge2.$$

**Invariant region.** Only the auxiliary example $s+i$ uses $c_i$. Its derivative with respect to that weight vanishes at $C$, so $c_i$ remains $C$. The auxiliary prediction is $\kappa a_i$. Initially the sole nonzero residual is one on row one. Loss decreases, so every residual stays bounded in absolute value by one, and $0.9<a_i<1.1$.

Let $F_1=1$ and $F_i=a_{i-1}T(u_{i-1})$ for $2\le i\le s$. The main residuals and displacement equations are

$$\begin{aligned}
E_i&=F_i-a_i P(u_i) && (i<s),\\
E_s&=F_s-J(\tau),\\
\dot u_i&=a_i\big(P'(u_i)E_i-T'(u_i)E_{i+1}\big)&& (i<s).
\end{aligned}$$

The displacements stay in $[0,1]$. At a lower face their derivative is nonnegative because $F_i\ge0$ and $T'(0)=0$. At an upper face $T'(1)=0$ and $F_i\le 1.1\cdot 2.6<0.9 P(1)$, so the derivative is negative. For a direct justification of invariance, project the displacements onto this box by clipping. On any compact initial time interval of existence, the vector field with other variables held at their current values is uniformly Lipschitz on the displacements and their projections. The boundary signs make the inner product of the displacement from the projection with the field at the projection nonpositive. Thus the derivative of squared distance to the box is bounded above by a constant times this squared distance, which starts at zero.

The equation for $E_s$ now bounds $J(\tau)$, hence $\tau$. All parameters remain in a compact set, giving global existence.

**Convergence.** Order the rows of the prediction Jacobian with auxiliary rows first, then the main rows in increasing order. Select the columns for the $a_i$, then the $w_i$, then $\alpha_1$. This square submatrix is lower triangular. Its diagonal consists of $\kappa$, $a_i P'(u_i)$ and $\varphi(Z_1)$, all uniformly positive on the trajectory. The entries are bounded. For fixed $s$ the inverse is therefore bounded, for instance by the cofactor formula. The squared norm of the loss gradient, the squared norm of the transposed Jacobian times the residual vector, is bounded below by a positive constant times loss. Its negative is the time derivative of loss. This proves exponential decay at each fixed size. The bounded Jacobian then gives integrable speed, hence weight convergence.

At interpolation all $a_i=1$. Since $P$ increases on $[0,1]$ and $P(1/2)=T(1/2)=1$, the rows in order force every $u_i=1/2$ and finally $J(\tau_\star)=1$. Strict increase of $J$ with $J(0)=0$ gives the unique positive $\tau_\star$.

> [!notation]
> - $F_i$ — part of the main residual supplied by the label on row one or the preceding unit on subsequent rows.

**Leading orders.** The displacement equation is of the form

$$\dot u_i=a_iP'(0)F_i+u_i \chi_i(t)$$

with smooth $\chi_i$, since $P(0)=T'(0)=0$. The first displacement starts at order one with positive coefficient. If $u_{i-1}$ starts at order $k$ with positive coefficient, $F_i$ starts at $2k$ with positive coefficient since $T$ has a positive quadratic leading term and $a_{i-1}(0)=1$. The equation then gives order $2k+1$ for $u_i$, again with positive coefficient. This follows by an integrating factor, whose value at zero can be taken to be one. The equation $\dot\tau=F_s-J(\tau)$ has the same property since $J(0)=0$. The resulting orders are $2^i-1$ at successive positions, including $2^s-1$ for $\tau$. ∎

> [!notation]
> - $\chi_i$ — smooth scalar function multiplying the displacement in the local equation.

## Remarks

The rate in the convergence proof need not be uniform in width. Though the training inputs have little linear dependence, the prediction Jacobian changes along the trajectory and its smallest singular value can enter the bound.
