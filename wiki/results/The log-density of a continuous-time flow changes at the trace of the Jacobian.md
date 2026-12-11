---
type: result
summary: Along a continuous-time flow whose velocity field is uniformly Lipschitz in the state and continuous in time, the log-density changes at minus the trace of the Jacobian of the velocity field.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2018neuronal]]"
locator: "Theorem 1"
assumes: ["[[Continuous-time flow]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[Log-density of a normalizing flow]]"]
review: draft
---

Let $\zeta_\tau$ be the state of a [[Continuous-time flow|continuous-time flow]] with velocity field $v$ that is uniformly Lipschitz in the state and continuous in time, let $q_\tau$ be the density of $\zeta_\tau$, and let the flow run from $\tau_0$ to $\tau_1$. Then the log-density along a trajectory changes at minus the trace of the Jacobian of the velocity field:

$$\frac{\mathrm{d}}{\mathrm{d}\tau}\log q_\tau(\zeta_\tau) = -\operatorname{tr}\left(\frac{\partial v(\zeta_\tau, \tau)}{\partial \zeta_\tau}\right),$$

and integrating from the initial to the final time gives the log-density of the flow:

$$\log q_{\tau_1}(x) = \log q_{\tau_0}(z) - \int_{\tau_0}^{\tau_1} \operatorname{tr}\left(\frac{\partial v(\zeta_\tau, \tau)}{\partial \zeta_\tau}\right) \mathrm{d}\tau .$$

The log-determinant of a discrete flow is replaced by a trace, and the velocity field itself need not be invertible: uniqueness of the solution of the differential equation makes the transformation from $\zeta_{\tau_0}$ to $\zeta_{\tau_1}$ invertible.

```quote
Let ${\mathbf{z}}(t)$ be a finite continuous random variable with probability $p({\mathbf{z}}(t))$ dependent on time.
Let $\frac{d{\mathbf{z}}}{dt}=f({\mathbf{z}}(t),t)$ be a differential equation describing a continuous-in-time transformation of ${\mathbf{z}}(t)$.
Assuming that $f$ is uniformly Lipschitz continuous in ${\mathbf{z}}$ and continuous in $t$, then the change in log probability also follows a differential equation,

$$\displaystyle\frac{\partial\log p({\mathbf{z}}(t))}{\partial t}=-\textnormal{tr}\left(\frac{df}{d{\mathbf{z}}(t)}\right)$$

(8)

Proof in Appendix A.
Instead of the log determinant in (6), we now only require a trace operation.
```

## Proof

In the source, Theorem 1, proved in its Appendix A. The proof differentiates the change-of-variables formula for an infinitesimal step of the flow and lets the step tend to zero; the log-determinant of the identity plus a small multiple of the Jacobian is linear in the step, to first order in the step, in the trace of the Jacobian.

## Remarks

- The source writes the state as `z(t)`, the velocity field as `f`, the density as `p` and the time as `t`; this note writes them $\zeta_\tau$, $v$, $q_\tau$ and $\tau$, because $z$ is the base variable of a flow, $f$ is the model function and $t$ is the training time of the wiki. The source's operator `\textnormal{tr}` is written $\operatorname{tr}$ here.
- The theorem is the continuous-time analogue of the change of variables for a discrete flow: the determinant of the Jacobian becomes the trace of the Jacobian of the velocity field, and a sum over layers becomes an integral over time.
- The trace is what makes a wide flow layer cheap: the trace is linear in its argument, so a velocity field that is a sum of functions has a log-density whose rate is the sum of the traces, and the cost is linear in the number of functions, where a flow of the same width with a determinant costs the cube of that number (Section 4, Eq. (10)). The theorem itself is about the exact quantity.