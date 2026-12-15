---
type: result
summary: "For smooth hidden units on a rotated triple, adding independent units while matching the hidden update multiplier strictly increases the initial growth rate and makes the first small improvement earlier with high probability."
kind: theorem
rigor: proved
assumes: ["[[Gaussian prefixes and matched hidden updates on a rotated triple]]", "[[Separate learning rates for the hidden layer and readout on a rotated triple]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Take [[Gaussian prefixes and matched hidden updates on a rotated triple]]. Compare any fixed widths $m<M$, using matched steps with the same $\eta,\gamma>0$ in both. At each width divide the hidden weights and biases by $\sqrt{m\gamma}$ to express the updates as ordinary gradient descent in the new variables. Write $J_m$ for the initial population Hessian in those variables and set

$$\kappa_m=-\lambda_{\min}(J_m),\qquad \rho_m=1+\eta\kappa_m.$$

Almost surely in the initial Gaussian sequence,

$$0<\kappa_m<\kappa_M.$$

Suppose in addition that $\eta\lambda_{\max}(J_m)<2$ and $\eta\lambda_{\max}(J_M)<2$. Let $\tau_m(r)$ be the [[Time to a specified drop in population risk|first update giving a population risk drop]] of at least $r$. For any deterministic $r_n\to0$ with $nr_n\to\infty$, conditional on almost every such initialization, as the number of examples grows,

$$\frac{\tau_M(r_n)}{\tau_m(r_n)}
\longrightarrow \frac{\log\rho_m}{\log\rho_M}<1
\quad\text{in probability}.$$

The same limit holds for each sufficiently small fixed $r>0$ in place of $r_n$. Assign any value to the ratio if a crossing is missing. The probability both crossings occur and the wider one is strictly earlier tends to one.

> [!notation]
> - $z_j(x)$ — scaled input to unit $j$ before adding its bias.
> - $M$, $J_m$, $\kappa_m$, $\rho_m$, $\tau_m$ — larger width, Hessian after rescaling, magnitude of most negative curvature, leading expansion per update and first passage time.

## Proof

Let the hidden step be $m\gamma\eta$. The chain rule gives ordinary gradient descent with step $\eta$ after the stated change of coordinates. Put

$$z_j(x)=w_j(0)^\top x/\sqrt d,\qquad c_j=\mathbb E[y\varphi'(z_j(x))],\qquad
F_{ij}=\frac{\mathbb E[\varphi(z_i(x))\varphi(z_j(x))]}m,\quad C=\operatorname{diag}(c_1,\ldots,c_m).$$

The [[A trainable bias exposes an odd target at second order|population saddle calculation]] applies since the hidden triple is odd with zero linear component. The incoming-weight blocks vanish. In the order readouts, rescaled biases, the remaining part of $-J_m$ is

$$\begin{pmatrix}-F&\sqrt{\gamma}\, C\\ \sqrt{\gamma}\, C&0\end{pmatrix}.$$

Indeed the mixed block is multiplied by $\sqrt{m\gamma}$ in the coordinate change. With probability one the $c_j^2$ are all positive and pairwise distinct by the analytic argument in [[Smooth rectifiers expose a rotated triple almost surely]], applied to countably many pairs. The matrix has a positive largest eigenvalue, as one sees by restricting to just one readout and its bias.

Take any unit eigenvector for $\kappa_m$ with readout and rescaled bias parts $a,u$. Then $a\ne0$ and $u=\sqrt\gamma\,Ca/\kappa_m$. We have $a^\top F a>0$. Otherwise $Fa=0$, so $\gamma C^2a=\kappa_m^2a$. Distinctness forces $a$ to be supported on one coordinate, impossible since $\varphi$ is strictly positive and $F_{jj}>0$.

Extend this eigenvector by zeros in all the new units. In its quadratic form the mixed term is unchanged and the readout second moment is multiplied by $m/M$. Hence

$$\kappa_M\ge\kappa_m+(1-m/M)a^\top F a>\kappa_m.$$

For either width the variance of the initial single-example negative gradient along its leading eigenvector is precisely $a^\top F a$, since the label has square one and the population gradient is zero. This verifies excitation. The law is finite and the losses are smooth in the rescaled coordinates. With the stated step restriction, [[How the initial empirical gradient sets the time to a drop in population risk]] gives

$$\tau_m(r_n)=\frac{\log(nr_n)}{2\log\rho_m}+O_{\mathbb P}(1),\qquad
\tau_m(r)=\frac{\log n}{2\log\rho_m}+O_{\mathbb P}(1)$$

for sufficiently small fixed $r$ in the second formula. The remainders are bounded in probability simultaneously at the two fixed widths by a union bound. Division proves both limits. ∎

> [!notation]
> - $c_j$, $C$, $F$ — label correlation with an activation derivative, diagonal of the correlations and second moment matrix of the scaled features at the current width.
> - $a$, $u$ — readout and rescaled bias components of the eigenvector.

## Remarks

Keeping the same step on all parameters at every width would shrink the mixed block as the width increases. The strict inequality uses matched steps and an excited direction at the larger width. Exact copies can introduce faster directions with zero projection of the sampling perturbation. In fact copies with matched steps follow the original path by [[Widening by copying units can preserve every gradient descent prediction]].

The limit concerns updates to a small improvement. It does not compare final errors or fix the amount of computation. For the growth rate across widths see [[Bounding the fastest growing direction by one hidden unit]].
