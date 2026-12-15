---
type: result
summary: "The least derivative order for a unit probe grows exponentially in the width of a sparse two-layer network, even with all training predictions and the initial tangent kernel known."
kind: theorem
rigor: proved
assumes: ["[[A sparse two-layer network with two final units]]", "[[Training a polynomial network on overlapping inputs and auxiliary examples]]", "[[A pair of unobserved input weights at a zero readout]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Two-layer network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

How much can exact initial time derivatives tell us about the function a nonlinear network will learn? In this sparse two-layer example, learning at one position affects the next through a quadratic response. The derivative order doubles with each link. The ambiguity at the last two units then costs a further factor of three.

Use [[A sparse two-layer network with two final units]] of width $m=s+1\ge3$, [[Training a polynomial network on overlapping inputs and auxiliary examples]] and [[A pair of unobserved input weights at a zero readout]]. Train by [[Gradient flow (definition)|gradient flow]] at unit speed on half the sum of the [[Squared loss|squared errors]], to the [[Infinite training time|limit in time]]. For every tolerance $0<\varepsilon\le 1/100$, the [[Derivative order for predicting an unseen output]] at the unit probe $x'$ is exactly

$$\boxed{\quad Q_\varepsilon(m)=3(2^{m-1}-1).\quad}$$

The value is unchanged if one also gives all of the following information.

- The full multiset of initial weights in each layer.
- The initial [[Neural tangent kernel (definition)|tangent kernel]] on every pair of inputs.
- All training predictions and tangent kernels on training pairs at every time.

Only the two weights on an unseen coordinate may vary in the upper bound. The lower bound uses just their interchange. This pair also gives a lower bound for any larger class containing it under the same observations. The activation is a fixed polynomial of degree fourteen. The sample size, dimension and number of parameters are linear in width. Every singular value of the training matrix is between $1/3$ and $2$.

> [!notation]
> - $\varepsilon$, $Q_\varepsilon$ — tolerance and least derivative order for the given width.

## Proof

**What can change.** By [[Convergence and transfer between successive examples in a polynomial network]], the weights converge and the network interpolates. The two probe weights $\rho_j$ are constant. The training examples all have $z=0$, so the dynamics of all other parameters are independent of $\rho_1,\rho_2$. This gives identical training trajectories of predictions and identical training tangent kernels. For the kernels the parameter derivatives in the two unseen directions vanish, and the remaining derivatives on training inputs are independent of $\rho_1,\rho_2$.

Let $h=2^s-1$, the starting order of the last integrated residual $\tau(t)$. Recall that the two output weights at that end are $A_j(\tau(t))$, where as functions of the scalar argument $v$,

$$A_j'=\varphi(Z_j),\quad Z_j'=j A_j\varphi'(Z_j),\quad
A_j(0)=0,\quad Z_j(0)=3/2,\qquad j=1,2.$$

The two preactivations on main row $s$ are $Z_1=\omega_1$ and $Z_2=\omega_2+\xi$. Also $\omega_2-\xi=3/2$. Thus $\omega_j=3/2+O(\tau^2)$ and $\xi=O(\tau^2)$. Using $A_j''=j A_j\varphi'(Z_j)^2$, oddness and $\varphi(3/2)=1$ gives

$$A_j(v)=v+j\,\frac{\varphi'(3/2)^2}{6}v^3+O(v^5).$$

**Upper bound.** Write $\chi_j=\varphi(\rho_j)$ for the probe activations. All other units give zero at the probe since $\varphi(0)=0$. Its prediction is exactly

$$\chi_1 A_1(\tau(t))+\chi_2 A_2(\tau(t)).$$

Matching derivatives through $3h$ implies matching $\chi_1+\chi_2$ by the term of order $h$. With that coefficient fixed, matching order $3h$ forces equality also of $\chi_1+2 \chi_2$, since $\varphi'(3/2)>0$ and the entire function $\tau(t)$ is shared. This determines both activations and hence the probe prediction for every time. Only the derivatives at the probe were needed.

**Lower pair.** Interchange $(\rho_1,\rho_2)=(0,C)$ and $(C,0)$. Both layer multisets agree. Initially both final readouts are zero. The derivatives in their input weights therefore vanish, and the two parameter derivatives in their output weights are just

$$\varphi(3 U_s/2+\rho_j z),\qquad j=1,2.$$

Interchanging the two functions preserves the tangent kernel on all input pairs. For each fixed input the joint contribution of these units during training is

$$\tau(t)\left(\varphi(3 U_s/2+\rho_1 z)+\varphi(3 U_s/2+\rho_2 z)\right)+O(\tau(t)^3).$$

This uses the quadratic changes of the preactivations and the expansion of $A_j$. Thus the two smooth output functions match through order $3h-1$ on every input, even those that activate the extra coordinate $r$.

> [!notation]
> - $h$, $\tau$, $A_j$, $Z_j$ — starting order, integrated residual on the last main row, final output weight and preactivation there as functions of the integral.
> - $\chi_j$ — activation of final unit $j$ at the probe.
> - $u$ — scalar displacement in the primary response $P(u)$.

**The probe gap persists.** The terminal gap of the pair is $\kappa|A_2(\tau_\star)-A_1(\tau_\star)|$. Here $\tau_\star$ is fixed by $J(\tau_\star)=1$ with $J=\sum_j A_j\varphi(Z_j)$ as in the convergence proof. We give a numerical lower bound using only inequalities.

On $3/2\le v\le8/5$,

$$1\le\varphi(v)\le 1.5,\qquad 3\le\varphi'(v)\le6.5.$$

Indeed $\varphi$ increases there and direct substitution at $8/5$ gives the upper function bound. In the logarithmic derivative estimate for $P$ in the convergence proof, $1/2\le u\le3/5$ gives a lower bound $2.35+5/3-5/7-6/32>3$. An upper bound is $4/3+12/13+12/17+2-2/3<4.3$, by omitting the last negative term. Multiplying by the function bounds suffices.

For $0\le v\le1/10$, as long as $Z_j$ is in this interval of preactivations, $A_j(v)\le1.5v$ and

$$0\le Z_j(v)-3/2\le 1.5\cdot6.5\,v^2<0.1.$$

Thus by continuity the estimates hold to $1/10$. Then $J(1/10)\le 2(1.5)^2/10<1$, so $\tau_\star>1/10$.

By scaling the scalar equations and using uniqueness,

$$A_2(v)=A_1(\sqrt 2 v)/\sqrt 2,\qquad Z_2(v)=Z_1(\sqrt 2 v).$$

Since $A_1''\ge0$ on the positive half-line, $A_2-A_1$ is nondecreasing there. Moreover $Z_1$ remains in the above interval up to $\sqrt 2/10$ by the scaling, so $A_1''(v)\ge9v$ there. Subtract $9v^3/6$ from $A_1(v)$ to obtain a convex function vanishing at zero on this interval. Its value at $1/10$ is at most its value at $\sqrt 2/10$ divided by $\sqrt 2$. Adding back the cubic yields

$$A_2(\tau_\star)-A_1(\tau_\star)\ge
A_2(1/10)-A_1(1/10)\ge 9/(6\cdot 10^3).$$

As $\kappa>10$ the gap exceeds $1/100$. The lower and upper orders therefore coincide.

**Training matrix.** The main rows restricted to the $U$ block form the identity minus $\beta$ times a shift of norm one. On row combinations the transpose therefore bounds lengths from below by $1-\beta$ and above by $1+\beta$. The $r$ column adds at most one to the squared upper bound on unit combinations. The auxiliary rows are orthonormal and orthogonal to the main rows. This gives singular values between $1/3$ and $\sqrt{(5/3)^2+1}<2$. ∎

> [!notation]
> - $\tau_\star$, $J$ — limiting integral and combined final-unit prediction on main row $s$ as a function of that integral.

## Remarks

The construction uses a particular activation and a sparse connectivity pattern. All edges are trained. Both the examples and the rules for choosing starts are fixed before comparing the two assignments. No probability of finding such a pair at random is asserted. This example answers a worst-case version of [[Predicting the learned function from early training]]. It leaves open the derivative order in fully connected networks with common activations.
