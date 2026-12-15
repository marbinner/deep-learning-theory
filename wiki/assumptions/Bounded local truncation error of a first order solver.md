---
type: assumption
summary: For a sufficiently smooth trajectory, Euler's method has local error bounded by a constant times the step size squared, and a Lipschitz denoiser bounds the global error by the largest local error.
axis: algorithm
source: "[[karras2022elucidating]]"
locator: "Appendix D.1"
review: draft
---

The [[Probability flow ODE]] of a diffusion model is integrated numerically, and the source of this note states the two facts that its deterministic sampler rests on. Euler's method is a first-order solver, so for any sufficiently smooth true trajectory $\boldsymbol{x}(t)$ its local truncation error $\tau_i$ at step $i$ — the distance between the true solution and the one the solver computes from the previous point — is bounded by a constant times the square of the local step size $h_i$: $\lVert\tau_i\rVert < C h_i^2$ for every $h_i$ below a fixed bound, for a constant $C$ and that bound. And if the denoiser $D_\theta$ is Lipschitz continuous, which the source says is true for every architecture it considers, the global truncation error $e_N$ after $N$ steps is bounded by

$$\lVert e_N \rVert \le E \max_i \lVert \tau_i \rVert,$$

where the constant $E$ depends on the number of steps, on the end points of the interval and on the Lipschitz constant.

```quote
Euler’s method is a first order ODE solver, meaning that $\boldsymbol{\tau}_{i}=\mathcal{O}\left(h_{i}^{2}\right)$ for any sufficiently smooth $\boldsymbol{x}(t)$, where $h_{i}=|t_{i}-t_{i-1}|$ is the local step size [50]. [...] Furthermore, if we assume that $D_{\theta}$ is Lipschitz continuous — which is true for all network architectures considered in this paper — the global truncation error is bounded by $||\boldsymbol{e}_{N}||\leq E\max_{i}||\boldsymbol{\tau}_{i}||$, where the value of $E$ depends on $N$, $t_{0}$, $t_{N}$, and the Lipschitz constant [50].
```

> [!notation]
> - $\boldsymbol{x}(t)$ — the true trajectory of the probability flow ODE, the exact solution the solver approximates. The source writes `$\boldsymbol{x}(t)$` and asks that it be sufficiently smooth.
> - $\tau_i$ — the local truncation error at step $i$ of the numerical integration of the ODE: the difference between the true solution and the one the solver computes from the point at step $i-1$. The source writes `$\boldsymbol{\tau}_{i}=\boldsymbol{x}^{*}_{i}-\boldsymbol{x}_{i}$`.
> - $h_i$ — the local step size of step $i$: the distance between the times of two successive steps.
> - $e_N$ — the global truncation error after $N$ steps: the accumulated distance between the true solution and the trajectory the solver computes.
> - $N$ — the number of steps of the integration.
> - $C$, $E$ — the numerical constants of the bounds, unspecified; $E$ depends on the number of steps, the end points and the Lipschitz constant.
> - $D_\theta$ — the denoiser network of the sampler, the one whose score estimate drives the ODE; see [[Sampling guarantees for diffusion models]].

## Remarks

- This is the textbook error analysis of a numerical ODE solver, stated for the diffusion sampler by the source in its Appendix D.1; the assumption is what lets a schedule of step sizes be judged by the largest local error it leaves.
- The two bounds are what the deterministic sampler's error is measured by: the global error is controlled by the largest local error, and the source's own schedule of step sizes balances the local errors between low and high noise levels (Appendix D.1, Figure 13).
- The bound on the global error needs the denoiser to be Lipschitz continuous; the source says every architecture it considers is, and names no architecture for which it fails.
- The local error of Heun's method, as the source uses it, is of the third order in the step size, at the cost of one extra evaluation of the denoiser per step (Appendix D.1).