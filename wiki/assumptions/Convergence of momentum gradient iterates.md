---
type: assumption
summary: The iterates of stochastic momentum gradient descent converge in parameter space to limiting weights.
axis: trajectory
source: "[[papazov2024leveraging]]"
locator: "Assumption 3"
review: draft
---

The iterates of [[Stochastic momentum gradient descent|stochastic momentum gradient descent]] on the diagonal linear network converge in parameter space to limiting weights, so the recovered predictor coefficient vector $c^{\mathrm{SMGD}}$ is well defined.

```quote
#### Assumption 3 (Convergence) .

The iterates $(u_{k},v_{k})$ converge towards the limiting weights $(u_{\infty},v_{\infty})$. We denote by $\theta^{\texttt{SMGD}}\coloneqq u_{\infty}\odot v_{\infty}$ the recovered predictor.
```

> [!notation]
> - $c^{\mathrm{SMGD}}$ — the predictor coefficient vector recovered as $k \to \infty$, written $a_\infty \odot q_\infty$ in the factorization of [[Balancedness of a diagonal linear network]].

## Remarks

- In contrast to the continuous-time analysis of [[papazov2024leveraging]], which assumes a bounded trajectory, the discrete analysis assumes the iterates converge.
