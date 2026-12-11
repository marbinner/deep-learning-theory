---
type: result
summary: There is an online convex optimization problem, with linear losses on an interval, on which Adam's average regret does not go to zero, for any constant decay rates with the first below the square root of the second.
rigor: proved
kind: theorem
provenance: published
source: "[[reddi2018convergence]]"
locator: "Theorems 1-3"
about: ["[[Adaptive gradient methods]]"]
uses: ["[[Adam]]"]
assumes: ["[[Adam]]"]
independent-of: [data, target, architecture, initialization, objective]
shows: ["[[Implicit bias]]"]
review: draft
---

[[reddi2018convergence]] construct an online convex optimization problem on which [[Adam]] does not converge. The feasible set is the interval $[-1, 1]$ and the loss functions are linear,

$$f_t(x) = \begin{cases} Cx, & t \bmod 3 = 1, \\ -x, & \text{otherwise}, \end{cases}$$

with $C > 2$; the point of minimum regret is $x = -1$. With the decay rates $\beta_1 = 0$ and $\beta_2 = 1/(1 + C^2)$, Adam converges to $x = +1$: the large gradient $C$ arrives once every three steps and is scaled down by the second-moment average by a factor of almost $C$, while the two frequent small gradients move the algorithm in the wrong direction. The same construction extends to:

- any constant step size, and any constant $\xi > 0$ in the denominator of the update;
- any constant decay rates $\beta_1, \beta_2 \in [0, 1)$ with $\beta_1 < \sqrt{\beta_2}$, a condition the source calls benign and typically satisfied in practice;
- the stochastic setting: for any such decay rates there is a stochastic convex problem on which Adam does not converge to the optimal solution.

The cause the source identifies is the quantity $\Gamma_t$, the change in time of the inverse of the effective learning rate: for SGD and Adagrad it is positive semi-definite at every step, while the exponential moving average of Adam lets it become indefinite, so the effective learning rate can grow. The source proposes [[AMSGrad]], which normalizes by the running maximum of the second-moment average and keeps the effective learning rate non-increasing.

```quote
There is an online convex optimization problem where Adam has non-zero average regret i.e., $R_{T}/T\nrightarrow 0$ as $T\rightarrow\infty$. [...] For any constant $\beta_{1},\beta_{2}\in[0,1)$ such that $\beta_{1}<\sqrt{\beta_{2}}$, there is an online convex optimization problem where Adam has non-zero average regret i.e., $R_{T}/T\nrightarrow 0$ as $T\rightarrow\infty$. [...] For any constant $\beta_{1},\beta_{2}\in[0,1)$ such that $\beta_{1}<\sqrt{\beta_{2}}$, there is a stochastic convex optimization problem for which Adam does not converge to the optimal solution.
```

> [!notation]
> - $C$ — the large gradient of the counterexample; the source writes it `$C$`.
> - $\Gamma_t$ — the change in time of the inverse of the effective learning rate; the source writes it `$\Gamma_{t}$`.

## Proof

The source proves the theorems in its Section 3 and Appendix, by following the iterates of Adam on the linear function sequence and showing that the second-moment average makes the three-step cycle converge to the wrong endpoint; the extension to constant decay rates below $\sqrt{\beta_2}$ is Theorem 2 and the stochastic version is Theorem 3.

## Remarks

- The counterexample is a construction: the source says it is "carefully constructed to demonstrate the problems in Adam" while "not unrealistic to imagine scenarios where such an issue can at the very least slow down convergence".
- The examples use constant step size and constant decay rates; the analysis of [[kingma2015adam]] relies on a decreasing $\beta_1$, and the source notes its examples extend to decreasing $\beta_1$ as long as $\beta_2$ stays bounded away from one, since the critical parameter is $\beta_2$.
- [[zhang2022adamconverge]] later shows that the order in which the problem and the hyperparameters are picked matters: the number of terms of the finite-sum objective in the counterexamples grows with the hyperparameters, while practice fixes the objective first; with the objective fixed, Adam converges for large enough $\beta_2$.