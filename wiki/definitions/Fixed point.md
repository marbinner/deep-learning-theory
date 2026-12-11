---
type: definition
kind: object
summary: A state of a dynamical system that an iterated map or a flow leaves where it is.
source: "[[kadmon2015transition]]"
locator: "Section III.1"
review: draft
---

A **fixed point** of a map $F$ is a state $u^\star$ that the map leaves where it is,

$$F(u^\star) = u^\star ,$$

so that a trajectory that starts there stays there: for an iterated map $u_{t+1} = F(u_t)$, $u^\star$ is a constant sequence, and for a flow $\mathrm{d}u/\mathrm{d}t = f(u)$ it is a state at which the vector field vanishes, $f(u^\star) = 0$. A fixed point that a neighbourhood of initial states flows into is an **attracting fixed point**, and the set of those initial states is its basin of attraction; a fixed point from which nearby states move away is **unstable**. Whether a fixed point is stable or unstable is decided by the eigenvalues of the Jacobian of the map at it, all inside the unit circle for stability, as the note on linear stability of a fixed point says.

> [!notation]
> - $F$ — the map of one step of an iterated map, or the flow, of the dynamical system.
> - $u$ — the state of the dynamical system.
> - $u^\star$ — a fixed point of the map: a state that the map leaves where it is.

```quote
First, we study the fixed point solution of the network dynamics, corresponding to a time independent state, where $\delta h_{k}^{i}(t)=\delta h_{k}^{i}=\delta\eta_{k}^{i}$ are Gaussian distributed with zero mean and variance $\Delta_{k}\equiv\langle(\delta h_{k}^{i})^{2}\rangle$.
```

## Remarks

- The source states the fixed point of its random recurrent rate network in Section III.1, the time-independent state of its network dynamics, and its two stability conditions in Section III.3, one for population-average perturbations and one for local ones; this wiki's results refer to the fixed point: [[The squared length of a random network approaches a fixed point with depth]], [[A self-normalizing network has an attracting fixed point]] and [[The fixed point of a random recurrent rate network loses stability to chaos when the gain-weighted derivative matrix exceeds one]].
- The word is also used for a stationary point of a training objective, a state at which the gradient vanishes and one step of [[Gradient descent (definition)|gradient descent]] leaves it where it is; that use has its own note, [[Critical point]].
- When the population-average stability condition fails, the network can settle to another stable fixed point, a stable limit cycle, or another coherent state instead of the fixed point; a limit cycle is an attractor the trajectory approaches, not a fixed point ([[kadmon2015transition]], Section III.3).