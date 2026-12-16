---
type: result
summary: "Dynamic adversarial training with the inner maximization solved only to a FOSC precision has average squared gradient norm at most a decaying term plus a floor set by that precision, so training can converge to a stationary point up to it."
rigor: proved
kind: theorem
provenance: published
source: "[[wang2022convergence]]"
locator: "Theorem 1"
assumes: ["[[Adversarial training]]", "[[Gradient Lipschitz in the parameters and the input]]", "[[Local strong concavity of the loss in the input]]", "[[Bounded variance of the stochastic gradient]]"]
independent-of: [data, target, architecture, regime]
shows: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let the training objective of [[Adversarial training]] be the average loss on the training sample of a deep network classifier with the inner maximization solved over the perturbation ball of radius $\varepsilon$ around each input — the source writes the ball with the $\ell_\infty$ norm and notes that its theory applies to other norms as well — and let the inner maximization be solved only approximately: an adversarial example $\hat x$ is a $\delta$-approximate solution when its first-order stationarity measure $c(\hat x)$ is at most $\delta$, the FOSC of [[wang2022convergence]], with $\delta$ the precision of the inner solution. Under [[Gradient Lipschitz in the parameters and the input]], [[Local strong concavity of the loss in the input]] with constant $\mu_{\mathrm{conc}}$, and [[Bounded variance of the stochastic gradient]], the dynamic training of [[wang2022convergence]] with step size $\sqrt{\Delta/(T L \sigma_{\mathrm{sg}}^2)}$ and $T \ge \Delta L/\sigma_{\mathrm{sg}}^2$ satisfies

$$\frac{1}{T} \sum_{t=0}^{T-1} \mathbb{E}\bigl[ \lVert \nabla \mathcal{L}(\theta^t) \rVert_2^2 \bigr] \le 4 \sigma_{\mathrm{sg}} \sqrt{\frac{L \Delta}{T}} + \frac{2\, L_{\theta x}^2\, \delta}{\mu_{\mathrm{conc}}},$$

where $\Delta$ is the gap between the initial value of the objective and its minimum, $\sigma_{\mathrm{sg}}^2$ the bound on the variance of the stochastic gradient, $L_{\theta x}$ the Lipschitz constant of the parameter-gradient in the input, and $L$ the combination of the three Lipschitz constants of [[Gradient Lipschitz in the parameters and the input]]: the product of the two constants that compare the parameter-gradient with the input, divided by $\mu_{\mathrm{conc}}$, plus the constant that compares the parameter-gradient with the parameters. The first term falls with the number of steps $T$; the second is a floor set by the precision $\delta$ of the inner maximization, and drives the average squared gradient norm to zero only when $\delta$ does.

> [!notation]
> - $\Delta$ — the gap between the value of the training objective at the initialization and its minimum over the parameters.
> - $T$ — the number of steps of the dynamic training, at least $\Delta L/\sigma_{\mathrm{sg}}^2$ in the theorem.
> - $c(\hat x)$ — the first-order stationarity measure of a candidate adversarial example $\hat x$ in the perturbation ball: the largest inner product of the movement inside the ball with the input-gradient at $\hat x$; the source calls it FOSC.
> - $\sigma_{\mathrm{sg}}$ — the bound on the standard deviation of the stochastic gradient of the training objective; the source writes it $\sigma$, which the wiki's registry reserves for the label noise.
> - $\mu_{\mathrm{conc}}$ — the strong concavity constant of [[Local strong concavity of the loss in the input]]; that note writes it $\mu$, and this note gives it a subscript so that the two letters do not collide.

```quote
Theorem 1. Suppose Assumptions 1, 2 and 3 hold. Let $\Delta=L_{S}({\bm{\theta}}^{0})-\min_{{\bm{\theta}}}L_{S}({\bm{\theta}})$. If the step size of the outer minimization is set to $\eta_{t}=\eta=\sqrt{\Delta/(TL\sigma^{2})}$ and $T\geq\Delta L/\sigma^{2}$. Then the output of Algorithm 1 satisfies

$\displaystyle\frac{1}{T}\sum_{t=0}^{T-1}\mathbb{E}\big[\|\nabla L_{S}({\bm{\theta}}^{t})\|_{2}^{2}\big]\leq 4\sigma\sqrt{\frac{L\Delta}{T}}+\frac{2L_{\theta x}^{2}\delta}{\mu},$

where $L=(L_{\theta x}L_{x\theta}/\mu+L_{\theta\theta})$.
```

```figure
id: adversarial-training-stationarity-bound
title: The bound of Theorem 1 on the average squared gradient norm against the number of training steps *T*, at the precision *δ* of the inner maximization
about: The upper bound of Theorem 1 of Wang, Ma, Bailey, Yi, Zhou and Gu (2021), On the Convergence and Robustness of Adversarial Training, arXiv:2112.08304: dynamic adversarial training with the inner maximization solved only to the FOSC precision δ has average squared gradient norm at most 4 σ_sg √(L Δ / T) plus the floor 2 L_θx² δ / μ_conc. The curve draws the bound for the precision δ set by the control, with the decaying term alone in grey and the floor as a rule, against the number of steps T from 10 to 2000 on a logarithmic axis, for σ_sg = 1, L Δ = 1, L_θx² = 1 and μ_conc = 1 at the defaults; the floor is where the decaying term stops falling.
x: number of steps *T* | 10 .. 2000 | log
y: bound on the average squared gradient norm | 0 .. 1.5
control: delta | precision *δ* of the inner maximization | 0 .. 0.5 step 0.05 | 0.1
let: base = 2 * delta
series: decaying term plus floor | 4 * sqrt(1 / x) + base
series: decaying term alone | 4 * sqrt(1 / x) | grey
rule: y = base | the floor 2 L_θx² δ / μ_conc
```

## Proof

The source states the theorem in Section 4.2 of the paper and gives its proof in Appendix A of the arXiv text; line 301 sends the complete proof to the supplementary material, and the arXiv record (line 4) says the latest version fixes bugs in the proof of Theorem 1.

## Remarks

- The theorem is about the whole min-max problem, not only the inner maximization: it says that when the inner problem is solved to a fixed precision $\delta$, the outer problem converges to a first-order stationary point of the training objective at a sublinear rate, up to the floor $2 L_{\theta x}^2 \delta / \mu_{\mathrm{conc}}$ that precision sets. The dynamic strategy of the paper lowers the precision threshold $c_t$ over training (Algorithm 1); the theorem reads the precision $\delta$ as a fixed constant and says nothing about the bound while that schedule lowers it.
- The two terms of the bound say what the criterion is for. The first term decays as $1/\sqrt{T}$; the second is the price of an inner solution that is not exact, a constant floor on the average squared gradient norm. The theorem bounds the average squared gradient norm from above only: it does not prove that the average stays above the floor $2 L_{\theta x}^2 \delta / \mu_{\mathrm{conc}}$, and a run whose inner solutions are all $\delta$-approximate may converge below it.
- The conditions are the ones the source states: the loss is smooth in the parameters and in the input ([[Gradient Lipschitz in the parameters and the input]]), locally strongly concave in the input inside the ball ([[Local strong concavity of the loss in the input]]), and the stochastic gradient has bounded variance ([[Bounded variance of the stochastic gradient]]). The source notes that the strong concavity is verified through the relation between robust and distributional robust optimization and not measured on any network, and that the loss of a ReLU network is only semi-smooth.
- The result says nothing about which stationary point is reached, nor about the robustness of the model it stops at: the source's own experiments show that the robustness of the trained network depends on the schedule of the inner precision, and that strong inner solutions early in training can hurt.