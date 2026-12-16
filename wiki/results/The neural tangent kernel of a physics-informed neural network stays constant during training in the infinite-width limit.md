---
type: result
summary: "For the one-dimensional model problem, in the infinite-width limit the neural tangent kernel of a physics-informed neural network trained by gradient flow converges to a deterministic kernel and stays near it on any finite time interval."
rigor: proved
kind: theorem
provenance: published
source: "[[wang2022when]]"
locator: "Theorems 4.3 and 4.4"
assumes: ["[[Width to infinity with the learning rate to zero]]", "[[Bounded parameters, residuals and integrals along the training path of a physics-informed neural network]]", "[[Activation with four bounded derivatives]]"]
uses: ["[[The neural tangent kernel of a physics-informed neural network]]", "[[The residual loss of a physics-informed neural network]]"]
independent-of: [data, target]
architectures: ["[[Physics-informed neural networks]]"]
review: draft
---

Let $u(x, \theta)$ be a fully connected network of one hidden layer with the [[NTK parameterization]] and the [[Activation with four bounded derivatives]], solving the one-dimensional Poisson equation $u_{xx}(x) = \nu(x)$ on a bounded open interval with the Dirichlet condition $u(x) = g(x)$ on its boundary, and trained on the [[The residual loss of a physics-informed neural network|residual loss]] by gradient descent with an infinitesimally small learning rate, which is gradient flow. Let $\mathbf{K}(t)$ be its [[The neural tangent kernel of a physics-informed neural network|neural tangent kernel]] on the $n_{\mathrm{b}}$ boundary points and the $n_{\mathrm{r}}$ residual points, and suppose the training path obeys [[Bounded parameters, residuals and integrals along the training path of a physics-informed neural network]]: the parameters stay uniformly bounded on $[0, T]$ for every $T$, and the time integrals of the summed boundary and residual errors stay bounded too. Then in the limit of [[Width to infinity with the learning rate to zero]], first the kernel at initialization converges in probability to a deterministic block matrix

$$\mathbf{K}(0) \to \mathbf{K}^\star = \begin{bmatrix} \mathbf{\Theta}_{\mathrm{uu}} & \mathbf{\Theta}_{\mathrm{ur}} \\ \mathbf{\Theta}_{\mathrm{ru}} & \mathbf{\Theta}_{\mathrm{rr}} \end{bmatrix}$$

whose blocks are the limits of the gradients of the network output and of its second derivative, and then, uniformly over the training path,

$$\lim_{m \to \infty} \sup_{t \in [0, T]} \lVert \mathbf{K}(t) - \mathbf{K}(0) \rVert_2 = 0$$

for every $T$. The two limits together say that in this setting the training is kernel gradient flow with the fixed kernel $\mathbf{K}^\star$, and the components of the residual and of the boundary error decay at rates set by the eigenvalues of $\mathbf{K}^\star$.

```quote
For a physics-informed network with one hidden layer at initialization, and in the limit as the layer's width $N\rightarrow\infty$, the NTK $\bm{K}(t)$ of the PINNs model defined in equation 3.9 converges in probability to a deterministic limiting kernel, i.e, [...] For the model problem 4.1 with a fully-connected neural network of one hidden layer, consider minimizing the loss function 3.4 by gradient descent with an infinitesimally small learning rate. For any $T>0$ satisfying the following assumptions: [...] where $\bm{K}(t)$ is the corresponding NTK of PINNs.
```

> [!notation]
> - $\mathbf{K}$ — the neural tangent kernel of a physics-informed neural network, as in [[The neural tangent kernel of a physics-informed neural network]].
> - $\mathbf{K}^\star$ — the deterministic limiting kernel of the physics-informed neural network in the infinite-width limit, the source's `\bm{K}^{*}`.
> - $\mathbf{\Theta}$ — the matrix of the blocks $\mathbf{\Theta}_{\mathrm{uu}}$, $\mathbf{\Theta}_{\mathrm{ur}}$, $\mathbf{\Theta}_{\mathrm{ru}}$ and $\mathbf{\Theta}_{\mathrm{rr}}$ of $\mathbf{K}^\star$, the limits of the blocks of $\mathbf{K}$, as the source's Theorem 4.3 writes them.
> - $T$ — the time horizon of the statement: the kernel is controlled on $[0, T]$, and the boundedness conditions hold for every $T$.
> - $\nu$ — the source term of the one-dimensional Poisson equation; the source writes it `f`, which this wiki reserves for the output of the model.
> - $x_{\mathrm{r}}^{i}$ — the $i$-th residual point of the training loss, as in [[The residual loss of a physics-informed neural network]]; the subscript `r` of the kernel blocks marks the residual of the equation.

## Proof

In the source: Theorem 4.3 in Appendix C, by the moment method on the Gaussian process limits of the network output and of its second derivative (Theorem 4.1); Theorem 4.4 in Appendix D, from the bound that the parameters move by $O(1/\sqrt{m})$ during training (its Lemma D.2) and the consequent bound on the change of the gradients (its Lemma D.4).

## Remarks

- The source writes `N` for the width and `T` for both the time horizon and a set; this page writes $m$ for the width and $T$ for the horizon, and its conditions (i) and (ii) are the assumption note above.
- The result is proved for one hidden layer and the one-dimensional Poisson model problem. The source notes that its experiments with three hidden layers behave the same (Section 7.1) and conjectures the kernel-constant behaviour for any linear or nonlinear equation in the infinite-width limit; that conjecture is not a theorem.
- The source observes that the limiting kernel is empirically degenerate, so the kernel-regression prediction it suggests at the end of training may not be available in practice (Section 4, after Equation 4.10).
- The conditions bound the training path; they are assumptions of the theorem, not consequences of the setup, as the source says: without them one would obtain unstable and divergent training processes (Section 4, before Theorem 4.4).