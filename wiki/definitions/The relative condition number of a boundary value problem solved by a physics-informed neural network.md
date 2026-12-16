---
type: definition
kind: quantity
summary: "The relative condition number of a boundary value problem solved by a physics-informed neural network: the worst-case relative error in the prediction over the relative error in the optimization, as the latter tends to zero."
source: "[[liu2024preconditioning]]"
locator: "Definition 3.1"
assumes: ["[[The neural network has sufficient approximation capability for the boundary value problem]]"]
architectures: ["[[Physics-informed neural networks]]"]
review: draft
---

For the boundary value problem $\mathcal{P}$ with the differential operator $\mathcal{G}$, the exact solution $u$ and the data $\nu$, solved by a physics-informed neural network whose outputs $u_\theta$ range over the parameter set $\mathcal{Q}$, the **relative condition number** of the problem is

$$\mathrm{cond}(\mathcal{P}) = \lim_{\varepsilon \to 0^+} \sup_{\substack{0 < \lVert \delta \nu \rVert \le \varepsilon \\ \theta \in \mathcal{Q}}} \frac{\lVert \delta u \rVert \, / \, \lVert u \rVert}{\lVert \delta \nu \rVert \, / \, \lVert \nu \rVert} ,$$

where $\delta u = u_\theta - u$ is the error in the prediction and $\delta \nu = \mathcal{G}[u_\theta] - \nu$ the residual of the equation at the network, and the norms are those of the problem. The condition number is the asymptotic worst-case relative error in the prediction for a relative error in the optimization.

```quote
For the boundary value problem (BVP) in Eq. (1), denoted by $\mathcal{P}$, by assuming the neural network has sufficient approximation capability (see Assumption A.5), the relative condition number for solving $\mathcal{P}$ with a PINN is defined as: [...] The condition number signifies the asymptotic worst-case relative error in prediction for a relative error in optimization.
```

> [!notation]
> - $\mathcal{P}$ — the boundary value problem: the equation with its data, as one object.
> - $\mathcal{G}$ — the differential operator of the equation, applied to the network as a function of its input; the source writes $\mathcal{F}$, and the wiki's global symbol $\mathcal{F}$ is reserved for a function class.
> - $u$ — the exact solution of the boundary value problem, and $u_\theta$ the network's output at the parameters $\theta$, the approximation of $u$; the same meaning as in [[The residual loss of a physics-informed neural network]] and [[The neural network has sufficient approximation capability for the boundary value problem]].
> - $\nu$ — the data of the boundary value problem: the right-hand side of the equation and the boundary values together, as one element of the space in which the problem is stated; the source writes $f$ for it, which the wiki's global symbol $f$ reserves for a model output.
> - $\mathcal{Q}$ — the set of the parameters of the physics-informed neural network over which the supremum runs.
> - $\mathrm{cond}$ — the condition number of the boundary value problem, as a function of the problem $\mathcal{P}$.
> - $\varepsilon$ — the size of the perturbation of the data: the supremum runs over the perturbations of norm at most $\varepsilon$, and the limit is taken as $\varepsilon$ tends to zero from above.
> - $\delta$ — a perturbation: of the data $\delta \nu$, and of the prediction $\delta u$ that it causes.

## Remarks

- The definition is relative on both sides: it compares the relative error in the prediction with the relative error in the data, and so it is scale-free in the size of the problem.
- The supremum runs over the parameter set of the network and over all perturbations of the data of norm at most $\varepsilon$, in the limit as $\varepsilon$ tends to zero.
- The source defines the absolute condition number the same way without the two divisions by the norms, for the case $\lVert u \rVert = 0$ or $\lVert \nu \rVert = 0$ (Remark 3.2).
- The condition number is the quantity that [[The condition number of the problem controls the error and the convergence rate of the physics-informed neural network|Theorem 3.9]] bounds the error and the convergence rate by.