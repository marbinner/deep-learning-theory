---
type: result
summary: "In an isotropic unspiked example, the ordinary-power approximation of the trained feature matrix of one gradient step has an error that diverges at the sqrt(n) scale, because it omits the variance shift of the bulk-gradient remainder."
rigor: proved
kind: proposition
provenance: published
source: "[[young2026onestep]]"
locator: "Proposition 8"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Proportional asymptotics]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Consider one [[One gradient step with weight decay on the first layer|weight-decayed gradient step]] on the first layer of a [[Two-layer network]] under the conditions of Proposition 8 of [[young2026onestep]], an isotropic unspiked example in the quadratic window of [[moniri2023theory]]'s step sizes: independent isotropic, unspiked Gaussian inputs, spherical first-layer weights, standard Gaussian outer weights drawn independently of the data and of each other, the squared loss with pure-noise labels $y_i \sim \mathcal{N}(0,1)$ independent of the inputs, $d = m = n$, no weight decay, the mean-field network scale, and a step size $\eta = n^{\alpha+1/2}$ with $1/4 < \alpha < 1/3$, which puts the step in the quadratic window with two spikes. For the activation $\sigma(t) = 0.1 t + \cos t - \mathrm{e}^{-1/2}$, the ordinary-power approximation of the trained feature matrix is

$$F_{\mathrm{op}} = F_{B} + c_1 F_{\mathrm{spike}} + c_2 F_{\mathrm{spike}}^{\circ 2}, \qquad L_{\mathrm{col}} = n^{-1} \lVert (F_1 - F_{\mathrm{op}}) \mathbf{1}_n \rVert_2,$$

where $F_B$ is the bulk reference, $F_{\mathrm{spike}}$ the low-rank bulk-gradient term and $c_1$, $c_2$ the first two Hermite coefficients of the activation. Then, with

$$C_0 = \frac{\sqrt{3}}{4} \mathrm{e}^{-1/2} (1 - \mathrm{e}^{-2}) > 0,$$

the column-normalized error converges to a constant and the operator-norm error diverges:

$$n^{1/2 - 2\alpha} L_{\mathrm{col}} \to C_0 \quad \text{in probability}, \qquad \frac{\lVert F_1 - F_{\mathrm{op}} \rVert}{\sqrt{n}} \ge L_{\mathrm{col}} = \Theta(n^{2\alpha - 1/2}) \quad \text{in probability}.$$

In particular the normalized ordinary-power approximation error diverges. The reason is that keeping only ordinary powers of $F_{\mathrm{spike}}$ omits the variance shift coming from the bulk-gradient remainder: the post-update preactivation variance of each neuron differs from the one the expansion is matched to, and the difference contributes a constant column. The source states the size of that column for the quadratic case $L = 2$ of its example: when a constant fraction of the neurons have a variance shift that grows strictly faster than $n^{-1/2}$ and a quadratic Hermite coefficient of order $\Omega(1)$, the operator norm of that column grows strictly faster than $\sqrt{n}$ and exceeds the bulk scale. The variance-matched proxy of [[One gradient step on spiked inputs adds a polynomial hierarchy of bounded rank to the feature matrix]] — the bulk reference plus a correction of Hermite products whose coefficients are matched to each neuron's post-update variance — shrinks in the same example.

```quote
#### Proposition 8 (Ordinary-power approximation error) . Consider independent isotropic, unspiked Gaussian gradient and evaluation samples, with spherical inner weights and standard Gaussian outer weights drawn independently of the data and of each other. Take squared loss, $y_{i}=\varepsilon_{i}\overset{\mathrm{i.i.d.}}{\sim}\mathcal{N}(0,1)$ independent of the inputs, $d=m=n$, $\rho=1$, $\gamma_{m}=1/m$, and $\eta=n^{\alpha+1/2}$ with $1/4<\alpha<1/3$. [...] Then, with $C_{0}=\frac{\sqrt{3}}{4}e^{-1/2}(1-e^{-2})>0$, $$n^{1/2-2\alpha}L_{n}\longrightarrow_{P}C_{0},\qquad\frac{\|F_{1}-F_{\mathrm{M},2}\|_{\mathrm{op}}}{\sqrt{n}}\geq L_{n}=\Theta_{\mathbb{P}}(n^{2\alpha-1/2}).$$ In particular, the normalized ordinary-power approximation error diverges. [...] The error of our variance-matched proxy $F_{B}+\mathcal{P}_{2}(0,P_{B})$ decreases as $n$ grows.
```

> [!notation]
> - $F_1$ — the trained feature matrix after one gradient step, on the evaluation sample; the source writes it `F_1`.
> - $F_{\mathrm{op}}$ — the ordinary-power approximation of the trained feature matrix, the bulk reference plus the first two ordinary powers of the bulk-gradient direction; the source writes it `F_M,2`.
> - $F_B$ — the bulk reference feature matrix: the scaled initial weights on the bulk inputs alone; the source writes it `F_B`.
> - $F_{\mathrm{spike}}$ — the low-rank bulk-gradient term of the trained features: the part of the gradient evaluated on the bulk inputs; the source writes it `P_B`.
> - $c_1$, $c_2$ — the first two Hermite coefficients of the activation; the source writes them `c_1`, `c_2`.
> - $L_{\mathrm{col}}$ — the column-normalized approximation error, $n^{-1}$ times the norm of the column sums of the difference; the source writes it `L_n`.
> - $C_0$ — the limiting constant of the normalized error; the source writes it `C_0`.
> - $s$ — the number of polynomial degrees whose spikes appear in [[moniri2023theory]]'s step-size windows; here $s$ is a count of degrees, not the loss.

## Proof

In the source, Appendix C.3: the exact expansion of the trained features in the quadratic window, the variance shift of the bulk-gradient remainder, and its constant-column contribution to the error; the numerical check is Figure 2 of the source.

## Remarks

- The source states this as Proposition 8 of [[young2026onestep]], in its comparison with [[moniri2023theory]] (Section 3.4). It shows that the ordinary-power approximation of [[One gradient step adds a spike per degree to the feature matrix]] — the expansion of that page's notation, in which the degree-$k$ term carries the $k$-th Hermite coefficient of the activation — is not accurate at the $\sqrt{n}$ scale in the example it constructs: the omission of the variance contractions makes the error diverge, which the theorem's own approximation does not claim to control. The source's example is isotropic and unspiked, in the quadratic window of that theorem's step sizes, and it shows the ordinary-power approximation's error diverging there; the source does not say the theorem stands or falls as a whole beyond this, and what survives of the comparison is the correspondence of its step-size windows with the degree cutoffs.
- The source's windows $(s-1)/(2s) < \alpha < s/(2s+2)$ for the step-size exponent, with $s$ the number of spikes of [[One gradient step adds a spike per degree to the feature matrix]], correspond to the degree cutoffs of [[One gradient step on spiked inputs adds a polynomial hierarchy of bounded rank to the feature matrix]] under the identification $\kappa = 1/2 - \alpha$, which is the mean-field, unspiked case with Gaussian outer weights and no weight decay.
- The construction takes the labels to be pure noise and $d = m = n$; its point is the divergence of the error, and the source verifies it numerically for the full untruncated activation (Figure 2). The variance-matched proxy of the source's hierarchy shrinks in the same example.
- The source writes the ordinary-power approximation as `F_M,2`, the bulk-gradient term as `P_B` and the bulk reference as `F_B`; this wiki writes $F_{\mathrm{op}}$, $F_{\mathrm{spike}}$ and $F_B$ to avoid clashes with symbols declared elsewhere.