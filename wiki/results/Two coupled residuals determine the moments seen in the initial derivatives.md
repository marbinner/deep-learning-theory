---
type: result
summary: "Balanced linear paths on two nonorthogonal examples interpolate under gradient flow, with changing residual direction and one additional power sum per group revealed by each time derivative."
kind: theorem
rigor: proved
assumes: ["[[Balanced parallel linear paths on three input coordinates]]", "[[Two overlapping inputs with different labels and a coordinate probe]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
uses: ["[[Neural tangent kernel (definition)]]", "[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Use [[Balanced parallel linear paths on three input coordinates]] and [[Two overlapping inputs with different labels and a coordinate probe]]. Run [[Gradient flow (definition)|gradient flow]] at speed $M$ on **half the sum** of the two [[Squared loss|squared errors]]. Put $a=L-2$.

The residual direction changes already at the start. The weights converge and interpolate in the [[Infinite training time|limit of infinite training time]]. For the probe,

$$f_\infty(x')=P_1(s_\infty),\qquad P_1(s_\infty)+P_2(s_\infty)=2,$$

where $P_j(s)=M^{-1}\sum_i g_s(z_{ji})^L$ and

$$g_s(z)=
\begin{cases}
z(1-a s z^a)^{-1/a},&a>0,\\
z\exp(s),&a=0.
\end{cases}$$

The equation has a unique solution before any pole in the first two groups. Matching the initial functions and their [[Derivative order for predicting an unseen output|time derivatives through order]] $q$ on every input is equivalent to matching the quantities

$$\frac1M\sum_{i=1}^M z_{ji}^{L+a h},\qquad j=1,2,3,\qquad 0\le h\le q.$$

For $q\ge1$ this also forces the initial [[Neural tangent kernel (definition)|neural tangent kernels]] to agree on all pairs of inputs.

> [!notation]
> - $a$, $s$, $g_s$, $P_j$ — depth minus two, integrated residual for the first two groups, path factor at a given integral and resulting coefficient in group $j$.
> - $h$, $q$ — derivative index and largest matched order.

## Proof

**Two residuals.** Denote target minus prediction on each example by $r_1,r_2$. Each factor's derivative is the product of the other factors on its path times $r_1+r_2$ in groups one and two, or times $r_2$ in group three. The speed cancels the normalization. Symmetry and local uniqueness keep all factors on a given path equal. Thus for

$$\dot s=r_1+r_2,\qquad \dot u=r_2,\qquad s(0)=u(0)=0,$$

each factor is $g_s(z)$ or $g_u(z)$ respectively, by solving $\partial_s g_s=g_s^{L-1}$. Write $V=P_1+P_2$ and $C=P_3$. The two residuals are

$$r_1=2-V(s),\qquad r_2=3-V(s)-C(u).$$

To check that their ratio changes, differentiate to get

$$r_1\dot r_2-r_2\dot r_1=V'(s)(r_2^2-r_1^2)-C'(u)r_1r_2.$$

At zero both residuals are positive, $r_2/r_1=1+(1-z_-^L)/r_1>1.49$ and $C'(0)\le V'(0)/2$, since each derivative of a path contribution at zero is $Lz^{2L-2}$. The displayed difference is strictly positive there.

**Convergence.** Each of $V$ and $C$ is strictly increasing on its interval from negative infinity to its first pole, or to positive infinity when $L=2$. Both increase from zero to infinity. Use the potential

$$\Psi(s,u)=\int_0^s(V(v)-2)\,\mathrm{d}v+
\int_0^u(C(v)-1)\,\mathrm{d}v.$$

Its sublevel sets are compact inside the domain. The terms grow without bound toward negative infinity, and at each finite right endpoint at least one summand diverges like the distance to the endpoint raised to $-L/a$, with $L/a>1$. In the case without a pole there is exponential growth on the right. The evolution is

$$\begin{pmatrix}\dot s\\ \dot u\end{pmatrix}
=-\begin{pmatrix}2&1\\1&1\end{pmatrix}\nabla\Psi(s,u).$$

The matrix is positive definite. The trajectory therefore stays in a compact sublevel set and exists for all positive time. There the two diagonal entries of $\nabla^2\Psi$ have a strictly positive lower bound. To see convergence directly, differentiate the squared distance to the unique minimizer in the norm given by the inverse of the displayed matrix. The derivative is minus twice the inner product of the displacement with the gradient, bounded above by a negative constant times the squared distance by the Hessian bound on the convex sublevel set. Hence the integrated residuals converge to the minimizer, all weights have finite limits and $V(s_\infty)=2$, $C(u_\infty)=1$. Both limiting coordinates $s_\infty,u_\infty$ are positive, since $V(0)<2$ and $C(0)<1$.

**Which moments are observed.** Differentiating a path contribution $h$ times in its own argument at zero gives

$$\left.\frac{\mathrm{d}^h}{\mathrm{d}s^h}g_s(z)^L\right|_{s=0}
=\left(\prod_{k=0}^{h-1}(L+ka)\right)z^{L+ah}.$$

Function equality on all inputs is coefficient equality. At time zero, order zero gives the three power sums at $h=0$. At each higher order $h$, derivatives of $s$ and $u$ through that order are determined by coefficient derivatives through order $h-1$, by the residual equations. In the derivative of $P_j(s(t))$, the only term containing $P_j^{(h)}(0)$ multiplies it by $\dot s(0)^h>0$, with $\dot u(0)^h>0$ instead for the third group. Induction proves both implications. Finally, each parameter derivative of the initial prediction is $z_{ji}^{L-1}x^{(j)}/M$. Summing products of these derivatives uses only moments of degree $2L-2=L+a$. ∎

> [!notation]
> - $r_1$, $r_2$ — residuals on the two training inputs.
> - $u$, $V$, $C$, $\Psi$, $v$ — integrated second residual, sum of the first two coefficients as a function of their integral, third coefficient as a function of its integral, potential and integration variable.

## Remarks

Both training examples involve the first two input groups in the same proportion. Their relative contributions on the probe are undetermined by interpolation. The third group makes the residuals change direction while the first two still share a single integrated residual.
