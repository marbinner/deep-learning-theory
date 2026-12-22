---
type: result
summary: "If sign flips of coordinates leave the input law unchanged and no large group of squared coordinates varies against the rest, the overlaps of one-pass SGD from spread-out weights follow a closed equation up to order one over root dimension."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: dependent-inputs-closure
assumes: ["[[Sign-symmetric inputs whose squared coordinates have contrasts of bounded variance]]", "[[Loss gradient in the input projections bounded with five bounded derivatives]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
about: ["[[Closure of training on a small state]]", "[[Effective dynamics of summary statistics]]", "[[Online learning dynamics in teacher-student models]]"]
frameworks: ["[[Gaussian equivalence]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]", "[[Teacher-student setup]]"]
review: draft
---

The inputs meet the condition on [[Sign-symmetric inputs whose squared coordinates have contrasts of bounded variance|signs, length and contrasts]] with the constant $\kappa$. The loss depends on $x$ through [[Loss gradient in the input projections bounded with five bounded derivatives|the projections $h=U^\top x$]] on $q$ vectors, trained or fixed, with the gradient $\gamma$ in the projections. Train by [[One-pass SGD|one-pass SGD]] with the learning rate $\eta=c_\eta/d$ and the penalty $\lambda\ge0$:

$$U_{k+1}=U_k(I-\eta\lambda J)-\eta\,x_k\,\gamma(U_k^\top x_k)^\top .$$

Here $J$ is the diagonal matrix with a one for each trained column. We follow the overlaps $G_k=U_k^\top U_k$ in the time $t=\eta k$. Let $u_1,\dots,u_d\in\mathbb{R}^q$ be the rows of the starting matrix $U_0$, and

$$\Xi_0=\sum_{j=1}^d\lVert u_j\rVert^4 ,\qquad r=\frac{\lVert x\rVert^2}d,\qquad \sigma_r^2=\operatorname{Var}(r).$$

**The closed equation.** For a positive semidefinite $q\times q$ matrix $G$ let $N\sim\mathcal{N}(0,G)$ be independent of $r$, let $\gamma$ stand for $\gamma(\sqrt r\,N)$, and let

$$F(G)=-\mathbb{E}\bigl[\sqrt r\,(N\gamma^\top+\gamma N^\top)\bigr]+c_\eta\,\mathbb{E}\bigl[r\,\gamma\gamma^\top\bigr]-\lambda(JG+GJ).$$

The input enters $F$ through the law of the single number $r$ only. The equation $\frac{\mathrm{d}\bar G_t}{\mathrm{d}t}=F(\bar G_t)$ with $\bar G_0=G_0$ has a unique solution for all $t\ge0$, and it stays positive semidefinite.

**1. The error.** Let $\operatorname{tr}\bar G_t\le\rho$ for $t\le T$. Then

$$\mathbb{E}\,\min\Bigl(1,\ \max_{k\le T/\eta}\lVert G_k-\bar G_{\eta k}\rVert\Bigr)\le c_1\,\mathrm{e}^{c_1T}\Bigl(\frac1{\sqrt d}+\Xi_0+\sigma_r\sqrt{\Xi_0}\Bigr),\tag{1}$$

where $c_1$ depends on $\kappa$, $q$, $\Lambda$, $\rho$ and upper bounds on $c_\eta$ and $\lambda$, and not on $d$, $T$, the start or anything else.

**2. The Gaussian equation.** If the equation for standard Gaussian inputs is used in its place, which is the one with $r=1$, and its solution has a trace of at most $\rho$, then (1) holds with $\sigma_r^2$ added in the parentheses.

**3. Long times.** If $\lambda>0$, then $\operatorname{tr}\bar G_t$ is bounded for all time by a number $\rho$ that depends on $\lambda$, $c_\eta$, $q$, $\Lambda$ and $\operatorname{tr}G_0$ only. So (1) holds for every $T$ with one $c_1$. For $T=\delta\log d$, which is a number of steps of the order $\delta d\log d$, the error is at most $c_1d^{\,c_1\delta}(d^{-1/2}+\Xi_0+\sigma_r\sqrt{\Xi_0})$. If $\Xi_0$ is of the order $1/d$, this tends to zero for $\delta<\frac1{2c_1}$.

> [!notation]
> - $U_k$ — the matrix $U$ after $k$ steps.
> - $J$ — the diagonal matrix with a one for each trained column of $U$ and a zero for each fixed one.
> - $G$ — the matrix of the inner products of the trained and the fixed vectors, $G=U^\top U$. $G_k$ is its value after $k$ steps and $\bar G_t$ the solution of the closed equation.
> - $u_j$ — row $j$ of the matrix $U$: the coordinate $j$ of all vectors.
> - $\Xi$ — the sum of the fourth powers of the lengths of the rows of $U$. It is small if the vectors are spread over the coordinates. $\Xi_0$ is its value at the start and $\Xi_k$ that after $k$ steps.
> - $N$ — a Gaussian vector with the covariance matrix $G$.
> - $F$ — the velocity of the overlaps in the closed equation.
> - $\rho$ — a bound on the trace of the solution.
> - $c_1$ — a constant that does not depend on the dimension.
> - $\delta$ — a positive number.
> - $\zeta$ — an exponent that says how much larger than $d^{-1/2}$ an entry may be.

## Proof

$C$ is a number that depends on $\kappa$, $q$, $\Lambda$ and upper bounds on $c_\eta$ and $\lambda$ only. It may change from line to line. We assume $\eta\lambda\le1$. For the other dimensions, $d<c_\eta\lambda$, (1) is trivial if $c_1^2\ge c_\eta\lambda$. The norm of a matrix is the root of the sum of its squared entries. The condition on contrasts with $\beta_i=1-\frac1d$ for one coordinate and $-\frac1d$ for the others gives $\mathbb{E}(x_j^2-r)^2\le\kappa$, so $\mathbb{E}\,x_j^4\le4\kappa$.

**Step 1: one step, with the sizes of the coordinates held fixed.** Take any $U$ with rows $u_j$, and let $G=U^\top U$ and $\Xi=\sum_j\lVert u_j\rVert^4$. As the law of $x$ does not change under flips of signs, we may write $x_j=s_j\lvert x_j\rvert$ with independent random signs $s_j$. Let $\mathbb{E}_s$ be the mean over the signs alone, and

$$V=\sum_jx_j^2u_ju_j^\top,\qquad Y=\sum_jx_j^4\lVert u_j\rVert^4,\qquad D=V-rG .$$

$V$ is the covariance matrix of $h=\sum_js_j\lvert x_j\rvert u_j$ given the sizes. Write $N_V$ for a Gaussian vector with the covariance matrix $V$.

*(a)* If $g$ and its derivatives up to order four are bounded, then $\lvert\mathbb{E}_sg(h)-\mathbb{E}\,g(N_V)\rvert\le C\min(1,Y)$ with a $C$ that depends on the bounds. To see this, replace the signs one after the other by standard normal variables. The first three moments of the two agree, so in the Taylor expansion in one of them the terms up to order three cancel, and the error is at most a constant times $x_j^4\lVert u_j\rVert^4$.

*(b)* $\lVert\mathbb{E}_s[h\,\gamma(h)^\top]-V\,\mathbb{E}\,\gamma'(N_V)^\top\rVert\le C\bigl(Y+\lVert V\rVert\min(1,Y)\bigr)$, where $\gamma'$ is the matrix of the derivatives of $\gamma$, with a row for each entry of $\gamma$. Let $h^{(j)}$ be $h$ without the term of coordinate $j$. Averaging over $s_j$ first,

$$\mathbb{E}_s[s_j\gamma(h)]=\tfrac12\mathbb{E}_s\bigl[\gamma(h^{(j)}+\lvert x_j\rvert u_j)-\gamma(h^{(j)}-\lvert x_j\rvert u_j)\bigr]=\lvert x_j\rvert\,\mathbb{E}_s\gamma'(h^{(j)})u_j+O\bigl(\lvert x_j\rvert^3\lVert u_j\rVert^3\bigr),$$

and $\mathbb{E}_s\gamma'(h^{(j)})=\mathbb{E}_s\gamma'(h)+O(x_j^2\lVert u_j\rVert^2)$, because the term of first order has the mean zero. Multiply by $\lvert x_j\rvert u_j$ and add over $j$. This gives $V\,\mathbb{E}_s\gamma'(h)^\top$ up to $CY$. Now use (a) for the entries of $\gamma'$, which have four bounded derivatives.

**Step 2: the velocity.** Suppose $\operatorname{tr}G\le\rho_1$ with $\rho_1\ge1$. We show that

$$\bigl\lVert\mathbb{E}\bigl[-h\gamma^\top-\gamma h^\top+c_\eta r\gamma\gamma^\top\bigr]-\lambda(JG+GJ)-F(G)\bigr\rVert\le C\rho_1^2\,(\Xi+\sigma_r\sqrt\Xi).\tag{2}$$

Four bounds are needed. First, $\mathbb{E}\,Y\le4\kappa\,\Xi$. Second, the entry of $D$ in row $i$ and column $l$ is $\sum_j\beta_jx_j^2$ with $\beta_j=u_{ji}u_{jl}-\frac1dG_{il}$, and these numbers add up to zero. So $\mathbb{E}\,D=0$, because all $x_j^2$ have the mean one, and $\mathbb{E}\lVert D\rVert^2\le\kappa\,\Xi$ by the condition on contrasts. Third, by Cauchy and Schwarz

$$\mathbb{E}\bigl[r\min(1,Y)\bigr]\le\mathbb{E}\,Y+\mathbb{E}\bigl[\lvert r-1\rvert\sqrt Y\bigr]\le C(\Xi+\sigma_r\sqrt\Xi),$$

and in the same way $\mathbb{E}[\lvert r-1\rvert\lVert D\rVert]\le C\sigma_r\sqrt\Xi$ and $\mathbb{E}[\lVert D\rVert\min(1,Y)]\le\mathbb{E}[\lVert D\rVert\sqrt Y]\le C\,\Xi$. Fourth, for a function $g$ as in (a) let $P(V)=\mathbb{E}\,g(N_V)$ and $\nabla P(V)=\frac12\mathbb{E}\,\nabla^2g(N_V)$. Both are defined for singular $V$ too. On the segment between two positive semidefinite matrices $V_0$ and $V_1$, the matrix $V_0+t(V_1-V_0)$ is the covariance matrix of $\sqrt{1-t}\,N_{V_0}+\sqrt t\,N_{V_1}$ with independent $N_{V_0}$ and $N_{V_1}$. Integration by parts, which needs no inverse, shows that the derivative of $P$ along the segment is $\langle\nabla P,V_1-V_0\rangle$. The same formula for the entries of $\nabla^2g$ bounds the second derivative. So

$$P(V)-P(rG)=\langle\nabla P(rG),D\rangle+O\bigl(\min(\lVert D\rVert,\lVert D\rVert^2)\bigr),\qquad \lVert r\nabla P(rG)-\nabla P(G)\rVert\le C\rho_1\lvert r-1\rvert .$$

With $r\min(\lVert D\rVert,\lVert D\rVert^2)\le\lVert D\rVert^2+\lvert r-1\rvert\lVert D\rVert$ and $\mathbb{E}\langle\nabla P(G),D\rangle=0$ this gives

$$\bigl\lvert\mathbb{E}\bigl[r\,(P(V)-P(rG))\bigr]\bigr\rvert\le C\rho_1(\Xi+\sigma_r\sqrt\Xi).\tag{3}$$

For the term $c_\eta r\gamma\gamma^\top$ take for $g$ the products of two entries of $\gamma$. By (a), the third bound and (3), its mean is $c_\eta\mathbb{E}[r\,P(rG)]$ up to the error in (2), and $rG$ is the covariance matrix of $\sqrt rN$. For the term $h\gamma^\top$ let $Q(V)=\mathbb{E}\,\gamma'(N_V)^\top$. By (b) its mean is $\mathbb{E}[VQ(V)]$ up to $C\,\mathbb{E}[Y+\lVert V\rVert\min(1,Y)]$, and since $\lVert V\rVert\le r\rho_1+\lVert D\rVert$ this error is at most $C\rho_1(\Xi+\sigma_r\sqrt\Xi)$. Further,

$$VQ(V)-rG\,Q(rG)=D\,Q(G)+D\bigl(Q(V)-Q(G)\bigr)+G\,r\bigl(Q(V)-Q(rG)\bigr).$$

The first term has the mean zero. The second is at most $C\lVert D\rVert(\lVert D\rVert+\rho_1\lvert r-1\rvert)$. For the third use (3) with the entries of $\gamma'$ for $g$, which is where the fifth derivative of $\gamma$ is needed, times $\lVert G\rVert\le\rho_1$. Finally $rG\,Q(rG)=\mathbb{E}[\sqrt rN\,\gamma(\sqrt rN)^\top\mid r]$ by integration by parts for Gaussian variables. This proves (2).

**Step 3: the weights stay spread out.** Let $\Xi_k$ be the sum for $U_k$. In one step a row $u$ becomes $v-z$ with $v=(I-\eta\lambda J)u$ and $z=\eta x_j\gamma(h)$, where $\lVert v\rVert\le\lVert u\rVert$. Expanding the square of $\lVert v\rVert^2-2\langle v,z\rangle+\lVert z\rVert^2$ gives

$$\lVert v-z\rVert^4\le\lVert v\rVert^4-4\lVert v\rVert^2\langle v,z\rangle+8\lVert v\rVert^2\lVert z\rVert^2+3\lVert z\rVert^4 .$$

By the flip of the sign of coordinate $j$, as in (b), $\lVert\mathbb{E}[x_j\gamma(h)]\rVert\le C\,\mathbb{E}[x_j^2]\lVert u\rVert=C\lVert u\rVert$. So the second term adds at most $C\eta\lVert u\rVert^4$ on average. For the third, $\mathbb{E}\lVert z\rVert^2\le C\eta^2$ and $\lVert u\rVert^2\eta^2\le\eta\lVert u\rVert^4+\eta^3$, and for the fourth $\mathbb{E}\lVert z\rVert^4\le C\eta^4$. Adding over the $d$ rows, with $d\eta=c_\eta$,

$$\mathbb{E}[\Xi_{k+1}\mid U_k]\le(1+C\eta)\,\Xi_k+C\eta/d,\qquad\text{so}\qquad\mathbb{E}\,\Xi_k\le\mathrm{e}^{C\eta k}\bigl(\Xi_0+\tfrac1d\bigr).\tag{4}$$

**Step 4: the closed equation.** By step 2, $F(G)=-GZ-Z^\top G+A$ with $Z=\mathbb{E}[r\,Q(rG)]+\lambda J$, which is bounded, and $A=c_\eta\mathbb{E}[r\,\gamma\gamma^\top]$, which is positive semidefinite and bounded. Both are Lipschitz in $G$, since $\mathbb{E}\,r^2\le\kappa$. Extend $Z$ and $A$ to all symmetric matrices by applying them to the nearest positive semidefinite matrix. The extended equation has a Lipschitz right side on bounded sets with at most linear growth, so it has a unique solution for all time. Along it, with $Z_t$ and $A_t$ for their values at time $t$ and the matrix $M_{t,\tau}$ that solves $\frac{\mathrm{d}}{\mathrm{d}t}M_{t,\tau}=-M_{t,\tau}Z_t$ and $M_{\tau,\tau}=I$,

$$\bar G_t=M_{t,0}^\top G_0M_{t,0}+\int_0^tM_{t,\tau}^\top A_\tau M_{t,\tau}\,\mathrm{d}\tau .$$

This is positive semidefinite, so the solution solves the original equation. For positive semidefinite $G$ and $G'$ with $\operatorname{tr}G'\le\rho_1$

$$\lVert F(G)-F(G')\rVert\le C\rho_1\lVert G-G'\rVert .\tag{5}$$

**Step 5: part 1.** We may take $\rho\ge1$. Let $\rho_1=\rho+\sqrt q$, and stop at the first step $k_1$ at which $\operatorname{tr}G_k>\rho_1$, or at the last step $T/\eta$ if there is none. If the trace gets above $\rho_1$, then $\lVert G_{k_1}-\bar G_{\eta k_1}\rVert\ge\frac1{\sqrt q}\operatorname{tr}(G_{k_1}-\bar G_{\eta k_1})>1$, so the minimum in (1) is one whether we go on or not. It is enough to bound the largest error up to $k_1$. One step changes the overlaps by

$$G_{k+1}-G_k=\eta\,\Psi_k+\eta^2\bigl(\lambda^2JG_kJ+\lambda(Jh\gamma^\top+\gamma h^\top J)\bigr),\qquad\Psi_k=-h\gamma^\top-\gamma h^\top+c_\eta r\gamma\gamma^\top-\lambda(JG_k+G_kJ),$$

since $\eta^2\lVert x\rVert^2=\eta\,c_\eta r$. Before $k_1$ we have $\mathbb{E}[\lVert h\rVert^2\mid U_k]=\operatorname{tr}G_k\le\rho_1$, because the coordinates are uncorrelated. So $\mathbb{E}[\lVert\Psi_k\rVert^2\mid U_k]\le C\rho_1^2$. Split the sum of the changes into four parts.

- The differences $\eta(\Psi_k-\mathbb{E}[\Psi_k\mid U_k])$ form a martingale. By Doob's inequality the largest value of its norm has a mean square of at most $4\frac T\eta\eta^2C\rho_1^2\le C\rho_1^2T/d$.
- The terms with $\eta^2$ add up to at most $C\rho_1T/d$ on average.
- By (2) and (4) the differences $\eta(\mathbb{E}[\Psi_k\mid U_k]-F(G_k))$ add up to at most $C\rho_1^2T\mathrm{e}^{CT}\bigl(\Xi_0+\frac1d+\sigma_r\sqrt{\Xi_0+\frac1d}\bigr)$ on average, and $\sigma_r\le\sqrt\kappa$.
- $\eta\sum F(G_k)$ against $\int F(\bar G_t)\,\mathrm{d}t$: the solution moves by at most $C\rho_1\eta$ in the time $\eta$, so by (5) the difference is at most $C\rho_1\eta\sum_{i<k}\lVert G_i-\bar G_{\eta i}\rVert+C\rho_1^2T\eta$.

By Grönwall's inequality the largest error up to $k_1$ is at most $\mathrm{e}^{C\rho_1T}$ times the sum of the other parts. Its mean is at most the right side of (1).

**Part 2.** In $F(G)$ the terms are means over $r$ of $r\,P(rG)$ and of $rG\,Q(rG)$. With $P$ or $Q$ for $P$, $r\,P(rG)=P(G)+(r-1)\bigl(P(G)+\langle\nabla P(G),G\rangle\bigr)+O(\rho_1^2(r-1)^2)$. For $r\le2$ this is Taylor's formula, since the second derivative of $r\,P(rG)$ in $r$ is at most $C\rho_1^2$ there. For $r>2$ every term is at most $C\rho_1r$, and $r\le2(r-1)^2$. Also $\mathbb{E}\,r=1$. So the two velocities differ by at most $C\rho_1^3\sigma_r^2$ where the trace is at most $\rho_1$. Take $\rho_1=\rho+2\sqrt q$. By (5) and Grönwall's inequality the two solutions differ by at most $C\rho_1^3T\mathrm{e}^{C\rho_1T}\sigma_r^2$ for as long as both have a trace of at most $\rho_1$. If this bound is below one, then the solution of the closed equation has a trace below $\rho+\sqrt q$ all that time, so it does not reach $\rho_1$ before $T$, and part 1 applies to it with $\rho+\sqrt q$ for $\rho$. Otherwise the claim is trivial.

**Part 3.** Let $\alpha_t=\operatorname{tr}(J\bar G_t)$, the sum of the squared lengths of the trained vectors. As $\gamma$ is zero in the fixed columns, $\lvert\mathbb{E}\sqrt r\langle N,\gamma\rangle\rvert\le C\sqrt{\alpha_t}$, so $\frac{\mathrm{d}\alpha_t}{\mathrm{d}t}\le C\sqrt{\alpha_t}+C-2\lambda \alpha_t$. Here $C$ depends on $q$, $\Lambda$ and $c_\eta$ only, because all that is used of the law of $r$ is that $\mathbb{E}\,r=1$ and $\mathbb{E}\sqrt r\le1$. The right side is negative if $\alpha_t$ is above a number that depends on $C$ and $\lambda$. The other part of the trace belongs to the fixed vectors and does not change. $\square$

> [!notation]
> - $C$ — a constant that does not depend on the dimension, the time, the start or $\rho$, and that may change from line to line.
> - $s_j$ — the sign of coordinate $j$ of the input.
> - $V$ — the covariance matrix of the projections when the sizes of the coordinates are given.
> - $Y$ — the sum over the coordinates of the fourth power of what each contributes to the projections.
> - $D$ — the difference between $V$ and its value if all squared coordinates were equal.
> - $g$ — a smooth function of the projections.
> - $P$, $Q$ — means of smooth functions of a Gaussian vector, as functions of its covariance matrix. $\nabla P$ is the matrix of the derivatives of $P$.
> - $\rho_1$ — a bound on the trace of the overlaps.
> - $v$, $z$ — a row after the penalty, and what the gradient takes from it.
> - $Z$, $A$ — the linear part of the closed equation, and the part that comes from the noise of single examples.
> - $M_{t,\tau}$ — the matrix that carries the linear part from time $\tau$ to time $t$.
> - $\tau$ — a time up to $t$.
> - $\Psi_k$ — the change of the overlaps in one step, divided by the learning rate, to first order.
> - $\alpha_t$ — the sum of the squared lengths of the trained vectors in the closed equation.
> - $k_1$ — the step at which the overlaps get large, or the last one.

## Remarks

- **What is near to what.** If the law of the inputs is unchanged by rotations, a symmetry makes the overlaps a [[The orbit of a Markov process with a symmetric transition law is a Markov process|closed state exactly]], for every $d$. Here the law has only the symmetry under flips of signs, whose invariants are as many as the weights. The overlaps then close up to the error in (1). What counts is not that the law is near a rotation-invariant one: random signs are supported on $2^d$ points. It is that the average change of the overlaps in one step does not see the difference, up to a constant times $\Xi+\sigma_r\sqrt\Xi$ in (2). The deviations of single steps from this average add up to the order $d^{-1/2}$.
- **How small the error is.** If the largest entry of $U_0$ is of the order $d^{-1/2}$, then $\Xi_0$ is of the order $1/d$ and the error is of the order $d^{-1/2}$. This is the size of the fluctuations of the overlaps between two runs. In general $\Xi_0\ge(\operatorname{tr}G_0)^2/d$. If the vectors have bounded lengths and all entries are at most $d^{-1/2+\zeta}$, as in [[Weights, teachers and class means spread over the coordinates]], then $\Xi_0$ is of the order $d^{-1+2\zeta}$, which tends to zero for every $\zeta<\frac12$.
- **The term $\sigma_r\sqrt{\Xi_0}$** comes from the mean of $(r-1)D$ in the proof, that is, from inputs whose length and contrasts depend on each other. It cannot be left out of (2). Take $x_j^2=1+\omega(\sigma_r+\nu_j)$ with one common random sign $\omega$, random signs of the coordinates, and numbers $\nu_j$ with $\sum_j\nu_j=0$ and $\sum_j\nu_j^2\le1$, all small enough. Then $r-1=\omega\sigma_r$, a contrast is $\omega\sum_j\beta_j\nu_j$, so the condition holds, and the mean of $(r-1)D$ is $\sigma_r\sum_j\nu_ju_ju_j^\top$. If $\nu_j$ is larger where $u_j$ is longer, this is of the order $\sigma_r\sqrt\Xi$ for weights with unequal rows. If the law is unchanged by permutations of the coordinates, then $\mathbb{E}[x_j^2\mid r]=r$ for every $j$, and this mean is zero.
- **The fixed vectors count too.** A teacher on few coordinates has a large $\Xi_0$ whatever the student is. The theorem says nothing for a sparse teacher.
- **A start that is not spread out.** Then the bound is empty. The fourth item of [[On inputs with dependent coordinates the overlaps of online SGD deviate from their closed equation by the order of the inverse root of the dimension]] shows in a simulation that the equation fails there. For phase retrieval, whose gradient is not bounded, [[A start on a coordinate axis makes the limit of online SGD depend on the fourth moment of the inputs]] proves the same.
- **The condition on contrasts cannot be dropped.** Let one half of the coordinates be large whenever the other half is small, with random signs. This law is unchanged by flips of signs. But the projections of a vector that lies on one half are far from Gaussian, however evenly it is spread there. The fifth item of [[On inputs with dependent coordinates the overlaps of online SGD deviate from their closed equation by the order of the inverse root of the dimension|the experiment]] has two starts with the same overlaps and small $\Xi_0$. The overlaps follow the equation from one of them. From the other they stay at a distance that hardly shrinks with $d$. So for these inputs no equation for the overlaps alone holds for all spread-out starts.
- **When the law of the length matters.** If $r$ keeps a spread of order one, as for inputs that are noisy to a varying degree, then the theorem gives the equation with this law of $r$, and in general this is not the Gaussian equation. In the [[On inputs with dependent coordinates the overlaps of online SGD deviate from their closed equation by the order of the inverse root of the dimension|experiment]] the two differ by an amount that does not depend on $d$, and the overlaps follow the one with the law of $r$. That the law of the length matters in high dimension is known for minimizers of convex losses on elliptical inputs ([[elkaroui2018impact]], Theorem 2.1). For inputs from a convex body that is symmetric under flips, $\sigma_r^2\le16/d$, and the Gaussian equation is as good.
- **Label noise** that is independent of the input can be a further argument of $\gamma$, if the bounds hold for all its values. The proof is the same with a mean over it.
- **What was known.** [[The closed equations of online SGD do not depend on the noise distribution for spread-out weights]] is the theorem that this one follows. It needs independent coordinates, gives the limit without a rate, and is for a number of steps in proportion to $d$. Up to a small multiple of $d\log d$ steps its source compares the laws of the projections of one fresh input, without a rate, and not the paths of the overlaps ([[Projections of non-Gaussian inputs stay close to Gaussian ones along online SGD up to order d log d steps]]). It calls an extension beyond independent coordinates an important question ([[gheissari2025universality]], Section 1.4). In exchange it allows means, unbounded derivatives, trained output weights and a non-zero third moment. For least squares with a linear student, [[collinswoodfin2024highdimensional]] (Theorem 1.5) allows dependent coordinates under a concentration inequality for quadratic forms. It bounds the error by a constant times $\mathrm{e}^{Ck/d}d^{-1/2+9\varepsilon}$, with a small $\varepsilon>0$, up to a constant times $d\log d$ steps. [[marshall2024clip]] (Theorem 7) has a bound of this kind for clipped gradients. It assumes that the two numbers that describe the clipping depend on the weights through the risk (Assumption 5), which is a closure of the kind that is proved here. The data condition of both papers makes $\sigma_r$ small. For Gaussian inputs, [[SGD on a two-layer network stays near its limit equations up to an error that grows exponentially with time]] has the same dependence on $d$ and an exponential in $T$. For inputs that are a nonlinear function of a low-dimensional Gaussian vector, [[Online SGD on the hidden manifold model follows closed integro-differential equations for its order parameters|closed equations]] were derived under the assumption that the projections stay Gaussian during training.
- **What is new.** We did not find the combination elsewhere: a nonlinear loss of several projections, inputs with dependent coordinates, and an explicit bound on the distance of the overlaps from a closed equation that contains the law of the length.
- **Where the proof comes from.** It follows that of [[gheissari2025universality]]: replace the coordinates by Gaussian variables one after the other (Section 3 there), show that training keeps the weights spread out (Theorem 4.1 there, and [[young2026when]], Lemma 4, for steps on the sphere), and conclude with Grönwall's inequality. The fourth powers of the weights as the measure of the error are also in [[bruna2023single]] (Proposition 4.16), for independent coordinates. What makes dependent coordinates possible is to fix the sizes of the coordinates first and to use the signs only, as [[klartag2009berry]] does for the central limit theorem (Section 6), together with the condition on contrasts, which controls what the sizes do. Random signs are used for a similar purpose in [[dudeja2024spectral]], for a fixed number of full-batch steps in linear regression.
- **Limits.** The symmetry under flips of signs is exact. It removes the third moment, which for independent coordinates changes the overlaps at the order $d^{-1/2}$ ([[Fluctuations of online SGD around an uninformative point depend on the third moment of the inputs]]). The bound says nothing beyond a small multiple of $d\log d$ steps: at $T=\delta\log d$ it is below one only if $\delta<\frac1{2c_1}$, and $c_1$ is not computed. The growth with $T$ cannot be avoided in general: near a saddle point of the closed equation deviations of the order $d^{-1/2}$ grow exponentially. Near an attracting point we expect no such growth, but the theorem does not show it.

> [!notation]
> - $\varepsilon$ — a small positive number.
> - $\omega$ — a random sign that all coordinates share.
> - $\nu_j$ — by how much this sign changes the squared coordinate $j$ beyond the common part.
