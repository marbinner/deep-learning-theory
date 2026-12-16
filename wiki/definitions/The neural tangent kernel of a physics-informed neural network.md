---
type: definition
kind: object
summary: "The neural tangent kernel of a physics-informed neural network: the block matrix of the inner products of the parameter gradients of the output and of the residual, which drives the gradient flow of the residual loss."
source: "[[wang2022when]]"
locator: "Lemma 3.1"
architectures: ["[[Physics-informed neural networks]]"]
review: draft
---

Let $u(x, \theta)$ be a physics-informed neural network trained by gradient flow on the [[The residual loss of a physics-informed neural network|residual loss]], on $n_{\mathrm{b}}$ boundary points and $n_{\mathrm{r}}$ residual points. The **neural tangent kernel of a physics-informed neural network** is the block matrix

$$\mathbf{K}(t) = \begin{bmatrix} \mathbf{K}_{\mathrm{uu}}(t) & \mathbf{K}_{\mathrm{ur}}(t) \\ \mathbf{K}_{\mathrm{ru}}(t) & \mathbf{K}_{\mathrm{rr}}(t) \end{bmatrix}$$

of the inner products over the parameters of the gradients of the network output and of the residual of the equation, with

$$(\mathbf{K}_{\mathrm{uu}})_{ij}(t) = \Big\langle \frac{\mathrm{d} u(x_{\mathrm{b}}^{i}, \theta_t)}{\mathrm{d} \theta}, \frac{\mathrm{d} u(x_{\mathrm{b}}^{j}, \theta_t)}{\mathrm{d} \theta} \Big\rangle, \quad (\mathbf{K}_{\mathrm{ur}})_{ij}(t) = \Big\langle \frac{\mathrm{d} u(x_{\mathrm{b}}^{i}, \theta_t)}{\mathrm{d} \theta}, \frac{\mathrm{d} \mathcal{R} u(x_{\mathrm{r}}^{j}, \theta_t)}{\mathrm{d} \theta} \Big\rangle, \quad (\mathbf{K}_{\mathrm{rr}})_{ij}(t) = \Big\langle \frac{\mathrm{d} \mathcal{R} u(x_{\mathrm{r}}^{i}, \theta_t)}{\mathrm{d} \theta}, \frac{\mathrm{d} \mathcal{R} u(x_{\mathrm{r}}^{j}, \theta_t)}{\mathrm{d} \theta} \Big\rangle,$$

where $\mathcal{R} u$ is the residual of the equation applied to the network. It is positive semi-definite, being the product of the stacked Jacobian of the output and residual with its transpose, and it drives the training: under gradient flow the errors of the output and of the residual at the sampled points obey

$$\frac{\mathrm{d}}{\mathrm{d} t} \begin{bmatrix} u(x_{\mathrm{b}}, \theta_t) - g(x_{\mathrm{b}}) \\ \mathcal{R} u(x_{\mathrm{r}}, \theta_t) - \nu(x_{\mathrm{r}}) \end{bmatrix} = - \mathbf{K}(t) \begin{bmatrix} u(x_{\mathrm{b}}, \theta_t) - g(x_{\mathrm{b}}) \\ \mathcal{R} u(x_{\mathrm{r}}, \theta_t) - \nu(x_{\mathrm{r}}) \end{bmatrix}.$$

```quote
Then the following lemma characterizes how $u(t)$ and $\mathcal{L}u(t)$ evolve during training by gradient descent. [...] Given the data points $\{\bm{x}_{b}^{i},g(\bm{x}_{b}^{i})\}_{i=1}^{N_{b}},\{\bm{x}_{r}^{i},f(\bm{x}_{r}^{i})\}_{i=1}^{N_{r}}$ and the gradient flow 3.7, $u(t)$ and $\mathcal{L}u(t)$ obey the following evolution [...] where $\bm{K}_{ru}(t)=\bm{K}_{ur}^{T}(t)$ and $\bm{K}_{uu}(t)\in\mathbb{R}^{N_{b}\times N_{b}},\bm{K}_{ur}(t)\in\mathbb{R}^{N_{b}\times N_{r}},and\bm{K}_{rr}(t)\in\mathbb{R}^{N_{r}\times N_{r}}$ whose $(i,j)$-th entry is given by [...] It is easy to see that $\bm{K}_{uu}(t),\bm{K}_{rr}(t)$ and $\bm{K}(t)$ are all positive semi-definite matrices. [...] The statement of Lemma 3.1 involves the matrix $\bm{K}(t)$, which we call the neural tangent kernel of a physics-informed neural network (NTK of PINNs).
```

> [!notation]
> - $\mathbf{K}$ — the neural tangent kernel of a physics-informed neural network, with the blocks $\mathbf{K}_{\mathrm{uu}}$, $\mathbf{K}_{\mathrm{ur}}$ and $\mathbf{K}_{\mathrm{rr}}$: the gradients of the output against themselves, the output against the residual, and the residual against themselves; the source writes it `\bm{K}`.
> - $\mathcal{R} u$ — the residual of the equation applied to the network, the source's `\mathcal{L}u`; the source writes the differential operator itself `\mathcal{L}`, which this wiki reserves for the training objective.
> - $\nu$ — the source term of the equation, as in [[The residual loss of a physics-informed neural network]]; the source writes its right-hand side `f`.
> - $x_{\mathrm{r}}^{i}$ — the $i$-th residual point, as in [[The residual loss of a physics-informed neural network]]; the subscript `r` of the blocks of the kernel marks the residual, and the index $i$ runs over the sampled points.

## Remarks

- The source proves the evolution equation for any differential operator and any network architecture (its Remark 3.4); what the architecture and the equation change is the kernel itself, and whether it stays close to its initialization during training ([[The neural tangent kernel of a physics-informed neural network stays constant during training in the infinite-width limit]]).
- The blocks are not the [[Neural tangent kernel (definition)|neural tangent kernel]] of the network alone: $\mathbf{K}_{\mathrm{rr}}$ pairs the gradients of the residual of the equation, which carry derivatives of the network, so the kernel of a physics-informed neural network is not the kernel of the regression problem its outputs would define.
- The source writes `N` for the width of the network and `N_b`, `N_r` for the batch sizes; this page writes $m$ for the width and $n_{\mathrm{b}}$, $n_{\mathrm{r}}$ for the numbers of sampled points, as the wiki's notation has them.