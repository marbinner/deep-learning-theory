---
type: definition
kind: procedure
summary: Gradient descent in continuous time with inertia, a second-order flow with one parameter tau multiplying the acceleration.
axis: algorithm
source: "[[papazov2024leveraging]]"
locator: "Section 2, Eq. (MGF)"
uses: ["[[Gradient flow (definition)]]", "[[Heavy ball momentum]]"]
about: ["[[Momentum]]"]
review: draft
---

**Momentum gradient flow** with parameter $\tau \ge 0$ on a differentiable training objective $\mathcal{L}$ is the second-order flow

$$\tau \ddot{\theta}_t + \dot{\theta}_t + \nabla_\theta \mathcal{L}(\theta_t) = 0, \qquad t \ge 0,$$

started from a position $\theta_0$ and an initial speed $\dot{\theta}_0$. At $\tau = 0$ the acceleration term drops out and the flow is [[Gradient flow (definition)|gradient flow]].

```quote
Hence, up to a time reparametrisation, it is sufficient to consider the following differential equation which depends on a unique parameter $\lambda\geq 0$:

$\displaystyle\lambda\ddot{w}_{t}+\dot{w}_{t}+\nabla F(w_{t})=0.$

($\mathrm{MGF}(\lambda)$)

We call the differential equation

MGF

(
λ
)

momentum gradient flow (MGF) with parameter $\lambda$.
```

> [!notation]
> - $\tau$ — the momentum flow parameter: the coefficient of the acceleration. It equals $\eta/(1-\beta)^2$ for the heavy ball update with step size $\eta$ and momentum $\beta$ under the discretization of Proposition 1 of [[papazov2024leveraging]]; the source writes it $\lambda$.
> - $\ddot{\theta}_t$, $\dot{\theta}_t$ — the second and first time derivatives of the parameters.

## Remarks

- [[papazov2024leveraging]] calls the equation `MGF(\lambda)` and writes the parameters as `w_t`; this wiki writes them $\theta_t$ and writes the parameter $\tau$ because $\lambda$ is reserved for the penalty strength. The paper's step size (written `\gamma`) and momentum (written `\beta`) enter only through $\tau = \eta/(1-\beta)^2$ (Proposition 1), so the flow is the continuous-time proxy for the [[Heavy ball momentum|heavy ball]] update with step size $\eta$ and momentum $\beta$ at matched $\tau$.
- The equation is the same second-order momentum flow whose effects on least squares and on diagonal linear networks [[papazov2024leveraging]] characterizes; the paper attributes the least squares case to Alvarez (2000).
