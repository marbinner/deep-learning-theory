---
type: definition
kind: object
summary: "The residual loss of a physics-informed neural network: the objective that adds the squared residual of the differential equation at sampled collocation points to the squared mismatch with the boundary and initial data."
source: "[[raissi2017physics]]"
locator: "Sections 2 and 3"
architectures: ["[[Physics-informed neural networks]]"]
review: draft
---

Let $u$ be the solution of a partial differential equation on a domain, written as a network $u(x; \theta)$ with parameters $\theta$, and let the equation be $\mathcal{A} u = \nu$ in the interior with the data $u = g$ on the boundary, where $\mathcal{A}$ is the differential operator of the equation and $\nu$ its source term. The **residual loss** of the physics-informed neural network is the training objective that penalizes both the mismatch with the data and the residual of the equation at sampled points:

$$\mathcal{L}(\theta) = \frac{1}{2} \sum_{i=1}^{n_{\mathrm{b}}} \big| u(x_{\mathrm{b}}^{i}; \theta) - g(x_{\mathrm{b}}^{i}) \big|^2 + \frac{1}{2} \sum_{i=1}^{n_{\mathrm{r}}} \big| \mathcal{A} u(x_{\mathrm{r}}^{i}; \theta) - \nu(x_{\mathrm{r}}^{i}) \big|^2 ,$$

where the $n_{\mathrm{b}}$ points $x_{\mathrm{b}}^{i}$ carry the boundary and initial data and the $n_{\mathrm{r}}$ points $x_{\mathrm{r}}^{i}$, the **collocation points**, are sampled from the interior of the domain. The derivatives of $u$ that the residual needs are computed by automatic differentiation, so the loss is differentiable in $\theta$ and the network is trained by gradient descent on it. The source's own formulation writes the two terms as `MSE_u`, the initial and boundary data, and `MSE_f`, the residual at the collocation points, and states that the loss is their sum.

```quote
The shared parameters between the neural networks $u(t,x)$ and $f(t,x)$ can be learned by minimizing the mean squared error loss [...] Here, $\{t_{u}^{i},x_{u}^{i},u^{i}\}_{i=1}^{N_{u}}$ denote the initial and boundary training data on $u(t,x)$ and $\{t_{f}^{i},x_{f}^{i}\}_{i=1}^{N_{f}}$ specify the collocations points for $f(t,x)$. The loss $MSE_{u}$ corresponds to the initial and boundary data while $MSE_{f}$ enforces the structure imposed by equation (3) at a finite set of collocation points.
```

> [!notation]
> - $u$ — the solution of the partial differential equation, the function the network approximates; the same meaning as in [[Approximation of solutions of partial differential equations]].
> - $\mathcal{A}$ — the differential operator of the equation, applied to the network as a function of its input; the same letter as in [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]].
> - $\nu$ — the source term of the equation in the interior, as a function of the input; the same letter as in [[A Feynman-Kac representation writes the solution of an elliptic PDE as an expectation over the paths of a diffusion]].
> - $g$ — the Dirichlet data of the equation on the boundary, as a function of the input; the source's `g` in its boundary condition.
> - $x_{\mathrm{b}}^{i}$, $x_{\mathrm{r}}^{i}$ — the $i$-th boundary or initial point and the $i$-th collocation point; the index $i$ runs over the sampled points, as the wiki's notation has it.
> - $n_{\mathrm{b}}$ — the number of boundary or initial points.
> - $n_{\mathrm{r}}$ — the number of collocation points.

## Remarks

- The source states the loss for its continuous-time model, where time is one of the coordinates and the initial condition is a boundary condition of that kind (Section 2); its discrete-time model (Section 3) trains a network at one time step against the previous step's solution, with the same two terms.
- The two terms need not carry equal weight: the later analyses multiply them by hyperparameters, and [[wang2022when]] gives a rule for choosing them from the spectrum of its kernel.
- Nothing in the loss ties the network to the equation outside the sampled points: the residual is enforced at $n_{\mathrm{r}}$ points, and the source's claim that the networks "naturally encode any underlying physical laws" is about the training, not a constraint the network obeys pointwise.
- The residual loss is what the kernel analyses of this page take as the training objective; the definitions below build the kernel of its gradient flow on top of it.