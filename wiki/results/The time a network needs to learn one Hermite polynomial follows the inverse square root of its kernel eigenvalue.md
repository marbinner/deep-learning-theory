---
type: result
summary: "For wide three-layer ReLU networks, each trained online on one Hermite polynomial, the learning rate times the number of steps to a loss of 0.1 follows the inverse square root of a kernel eigenvalue."
rigor: empirical
provenance: published
source: "[[karkada2026predicting]]"
locator: "Section 6 and Fig. 4; Appendix G, Figs. 19 to 21"
assumes: ["[[Gaussian inputs with a shifted power-law covariance or CIFAR-5m images]]", "[[A single multivariate Hermite polynomial as the target]]", "[[Three-layer ReLU network of width 8192]]", "[[Maximal update parametrization (definition)]]", "[[Online batches from the data distribution]]", "[[Squared loss]]"]
uses: ["[[Hermite eigensystem]]", "[[Neural tangent kernel (definition)]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Learning order from the data distribution]]", "[[Spectral bias]]"]
review: draft
---

Train one three-layer ReLU network of width 8192 on one target, a single normalized Hermite polynomial $h_\alpha$ of the whitened principal components of the input, by online stochastic gradient descent on the squared loss, in the [[Maximal update parametrization (definition)|maximal update parametrization]]. Let $T_\alpha$ be the first step at which a moving average of the training loss is at most $0.1$; the target has variance one, so the loss starts at about one. Repeat with a new network for many multi-indices $\alpha$. Plotted on logarithmic axes against the eigenvalue

$$\mu_\alpha = c_{|\alpha|} \prod_{i=1}^d \gamma_i^{\alpha_i}$$

that the [[Hermite eigensystem]] gives to the target, the effective time $\eta\, T_\alpha$ follows a line of slope one half:

$$\eta\, T_\alpha \propto \mu_\alpha^{-1/2}.$$

The level coefficients $c_k$ are those of the [[Neural tangent kernel (definition)|neural tangent kernel]] of a ReLU network. The source plots this for Gaussian inputs in dimension 200 and for images of CIFAR-5m. **The slope one half is a line drawn through the points for comparison: the source reports no fitted slope, no error bar and no measure of the quality of the fit.** The source gives no derivation of it for networks.

```quote
We train MLPs online on multi-Hermite polynomial target functions of Gaussian data and CIFAR-5m and count the number of steps $n_{\text{iter}}$ required to reach online loss $\texttt{MSE}\leq 0.1$. We find that the effective optimization time $\eta\cdot n_{\text{iter}}$ is well predicted by the HEA eigenvalue (Figure 4). [...] each dot being a trained MLP on one multi-Hermite polynomial target once a test error of $\texttt{MSE}\leq 0.1$ is reached. We find that the optimization time is well-predicted by the inverse square root of the HEA eigenvalue $\lambda_{\bm{\alpha}}^{-1/2}$.
```

> [!notation]
> - $\alpha$ — the multi-index of the target: $\alpha_i$ is its degree in the $i$-th principal component, and $|\alpha|$ its total degree.
> - $h_\alpha$ — the target: the product of normalized Hermite polynomials of the whitened principal components with these degrees.
> - $\gamma_i$ — the $i$-th eigenvalue of the input covariance.
> - $c_k$ — the coefficient of degree $k$ of the kernel, as in [[Hermite eigensystem]].
> - $\mu_\alpha$ — the eigenvalue that belongs to the target; the source writes it `λ_α`.
> - $T_\alpha$ — the number of steps after which the averaged training loss is at most $0.1$; the source writes it `n_iter`.
> - $\zeta$ — the richness of the parametrization: the output is divided by $\zeta$ and the learning rate is multiplied by $\zeta^2$ below one and, for this network, by $\zeta$ above one.
> - $\eta_0$ — the learning rate before this factor.

## Method

- **Inputs.** Gaussian with $d = 200$ and variances $\gamma_i = (i+6)^{-1.7}$, or images of CIFAR-5m in their principal components. The source does not say how the images were scaled or whitened for these runs.
- **Targets.** One polynomial for each network. The legend of the figure names constant, linear, quadratic, cubic and quartic targets.
- **Network.** Two hidden layers of 8192 ReLU units with biases, all weights Gaussian at the start, richness $\zeta = 1$. The output is the difference between the network and its value at initialization, so it starts at zero.
- **Training.** Fresh batches of 1024 examples and the learning rate $\eta = 0.02$.
- **Learning time.** The first step at which the moving average $0.9\,(\text{loss at this step}) + 0.1\,(\text{average before})$ is at most $0.1$. It is computed on the training batches, which are fresh at every step. The caption of the figure calls the quantity a test error and Appendix G a training error.
- **Repetitions.** The two main panels average three runs. The variations below are single runs.

## Remarks

- **Variations.** On Gaussian inputs the source changes one setting at a time: the depth, the learning rate (0.1), the width (1024), the batch size (64) and the exponent of the covariance (1.14). It reports the same slope each time, and one change of the constant, for a shallower network (Fig. 20).
- **The slope depends on the richness.** With $\zeta = 10^{-3}$ the network stays close to its linearization and the slope is one, as kernel theory predicts. With $\zeta = 10^{3}$ it is about $0.4$, which the authors suspect "is thus not fundamental" (Fig. 21). Time is measured with $\eta_0$ there.
- **One target for each run.** The experiment compares networks that learn different targets. It does not show in what order one network learns the components of a sum, and it does not produce a power-law loss curve.
- **The fit is looser on images.** On CIFAR-5m the points at middle eigenvalues lie above the line and those at the smallest eigenvalues below it, by a factor of up to about four (Fig. 4, right). The trend of these points is flatter than the line.
- **What the plot leaves open.** The source does not report whether the slope is the same within each degree, nor whether the points of different degrees fall on one line. The horizontal axis contains the coefficients $c_k$ of a kernel at initialization, while the network it describes changes its features.
- **Inconsistencies in the source.** The moving average as written has a half-life below one step, while the text says about 7 steps; the two agree if the weights $0.9$ and $0.1$ are exchanged. The caption of Fig. 20 calls the shallower network the one with two hidden layers, which is the base case.
