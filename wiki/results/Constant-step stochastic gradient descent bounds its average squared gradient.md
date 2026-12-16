---
type: result
summary: On a smooth objective bounded below, constant-step stochastic gradient descent has an average squared gradient bounded by the step size times the noise variance plus the initial gap over the number of steps times the step size.
rigor: proved
kind: theorem
provenance: published
source: "[[bottou2018optimization]]"
locator: "Theorem 4.8"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Lipschitz gradient of the training objective]]", "[[Objective bounded below on an open set containing the iterates]]", "[[The stochastic gradient is unbiased with bounded variance along the iterates]]"]
independent-of: [data, target, architecture, initialization, regime]
quantity: ["[[Average squared gradient norm of the iterates]]"]
about: ["[[Convergence of SGD on nonconvex objectives]]"]
review: draft
---

Let the training objective $\mathcal{L}$ have a gradient that is Lipschitz with constant $U$ ([[Lipschitz gradient of the training objective]]), and let the iterates lie in an open set on which $\mathcal{L}$ is bounded below by $L_{\inf}$ ([[Objective bounded below on an open set containing the iterates]]). Let the stochastic gradient of [[Stochastic gradient descent (definition)|stochastic gradient descent]] be an unbiased estimate of $\nabla_\theta \mathcal{L}(\theta_t)$ with variance at most $\nu^2$ at every iterate (for all $t$), the special case of the source's Assumption 4.3 in which its constants `M` and `M_V` are the variance bound and zero and its `\mu` and `\mu_G` are one ([[The stochastic gradient is unbiased with bounded variance along the iterates]]), and run the iteration from $\theta_0$ with a constant step size $\eta$ satisfying $0 < \eta \le 1/U$. Then for every integer $T \ge 1$, the [[Average squared gradient norm of the iterates|average squared gradient norm]] over the first $T$ iterates obeys

$$\mathbb{E}\left[ \frac{1}{T} \sum_{t=0}^{T-1} \lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2 \right] \le \eta U \nu^2 + \frac{2(\mathcal{L}(\theta_0) - L_{\inf})}{T\eta} .$$

When $\nu > 0$, as $T$ grows the bound tends to $\eta U \nu^2$, a positive floor set by the step size and the variance of the gradient; when $\nu = 0$ the limit is zero.

```quote
Under Assumptions 4.1 and 4.3, suppose that the SG method (Algorithm 4.1) is run with a fixed stepsize, $\alpha_{k}=\bar{\alpha}$ for all $k\in\mathbb{N}$, satisfying

$$0<\bar{\alpha}\leq\frac{\mu}{LM_{G}}.$$

(4.27)

Then, the expected sum-of-squares and average-squared gradients of $F$ corresponding to the SG iterates satisfy the following inequalities for all $K\in\mathbb{N}$:

$\displaystyle\mathbb{E}\left[\sum_{k=1}^{K}\|\nabla F(w_{k})\|_{2}^{2}\right]\leq$
$\displaystyle\ \frac{K\bar{\alpha}LM}{\mu}+\frac{2(F(w_{1})-F_{\inf})}{\mu\bar{\alpha}}$

(4.28a)

$\displaystyle\text{and therefore}\ \ \mathbb{E}\left[\frac{1}{K}\sum_{k=1}^{K}\|\nabla F(w_{k})\|_{2}^{2}\right]\leq$
$\displaystyle\ \frac{\bar{\alpha}LM}{\mu}+\frac{2(F(w_{1})-F_{\inf})}{K\mu\bar{\alpha}}$

(4.28b)

$\displaystyle\xrightarrow{K\rightarrow\infty}$
$\displaystyle\ \frac{\bar{\alpha}LM}{\mu}.$
```

```figure
id: constant-step-average-squared-gradient-bound
title: Constant-step bound on the average squared gradient against the number of steps *T*
about: The bound of Theorem 4.8 of Bottou, Curtis and Nocedal (2018), Eq. (4.28b), in the special case of an unbiased stochastic gradient with variance bound ν² (their μ = 1, M = ν², M_V = 0, M_G = 1): the expected average squared gradient over T steps is at most ηUν² + 2(ℒ(θ₀) − L_inf)/(Tη). The coloured curve is this bound and the grey curve is the noiseless case ν = 0; the horizontal rule marks the noise floor ηUν². T runs from 1 to 100 on a logarithmic axis and the bound from 0.02 to 6 on a logarithmic axis; the controls are the step size η with 0 < η ≤ 1/U, the smoothness U, the noise scale ν and the initial gap ℒ(θ₀) − L_inf.
x: number of steps *T* | 1 .. 100 | log
y: bound on the average squared gradient | 0.02 .. 6 | log
control: eta | step size *η* | 0.02 .. 0.5 step 0.01 | 0.1
control: u | smoothness *U* | 0.5 .. 2 step 0.25 | 1
control: nu | gradient noise scale *ν* | 0 .. 2 step 0.05 | 1
control: gap | initial gap *ℒ*(*θ*₀) − *L*inf | 0.05 .. 1 step 0.05 | 0.2
series: bound | eta * u * nu^2 + 2 * gap / (x * eta)
series: noiseless bound (*ν* = 0) | 2 * gap / (x * eta) | grey
rule: y = eta * u * nu^2 | noise floor *ηUν*²
```

> [!notation]
> - $T$ — the number of steps of the run.

## Proof

In the source, Theorem 4.8, by the descent lemma of its Lemma 4.4 (which builds on Lemma 4.2), which bounds the expected decrease of the objective by a negative term in the squared gradient plus a positive term in the second moment of the stochastic direction, and by telescoping that inequality over $T$ steps from Assumption 4.3(a). The theorem is stated there under the source's Assumption 4.3, which lets the stochastic direction be biased and have variance that grows with the squared gradient; the unbiased case with bounded variance is the special case in which the source's `\mu` and `\mu_G` are one, `M` is the variance bound and `M_V` is zero, which the source says holds immediately for an unbiased estimate.

## Remarks

- The source writes the objective `F`, the iterates `w_k`, the step size `\bar{\alpha}`, the smoothness constant `L`, the lower bound `F_{\inf}`, and the constants `\mu`, `\mu_G`, `M`, `M_V` and `M_G` of its Assumption 4.3. This note writes $\mathcal{L}$, $\theta_t$, $\eta$, $U$, $L_{\inf}$ and $\nu$. Its index runs from $0$ where the source's runs from $1$.
- The boundedness condition is that of the source's Assumption 4.3(a), only over an open set containing the iterates; the stronger global condition [[Objective bounded below by its smallest value]] would also suffice.
- The source notes that with no noise (the source's `M` is zero) the sum of squared gradients stays finite and the gradient norms tend to zero, while with noise the right-hand side keeps the floor $\eta U \nu^2$; a smaller step size lowers that floor but makes the initial gap term fall more slowly.
- The bound is an expectation over the noise and an average over the first $T$ iterates; it does not say which critical point the iterates approach, and a small average squared gradient does not make every gradient along the run small.
