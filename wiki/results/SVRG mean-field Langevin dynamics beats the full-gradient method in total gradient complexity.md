---
type: result
summary: The SVRG control-variate estimator lowers the total gradient complexity of the mean-field Langevin dynamics below the full-gradient method by a stated factor when the step size is at most the temperature.
rigor: proved
kind: theorem
provenance: published
source: "[[suzuki2023convergence]]"
locator: "Section 4.3, Theorem 4"
assumes: ["[[Convex measure-valued objective with smooth first variation]]", "[[Strongly convex smooth regularizer of the measure-valued objective]]", "[[Bounded Lipschitz first variation with bounded second variation]]", "[[Uniform log-Sobolev inequality along the dynamics]]", "[[Stochastic gradient of the first variation]]", "[[Bounded Lipschitz per-observation first variation]]"]
independent-of: [data, target, architecture, initialization]
shows: []
quantity: ["[[Free energy of a measure-valued objective]]"]
uses: ["[[Free energy of a measure-valued objective]]", "[[Mean-field Langevin dynamics (definition)]]", "[[Stochastic variance reduced gradient]]"]
models: []
architectures: []
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let the assumptions of [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]] hold, with the loss term of the objective a finite sum of $n$ per-observation losses each satisfying [[Bounded Lipschitz per-observation first variation]], and let the dynamics take the SVRG control-variate estimator of [[Stochastic variance reduced gradient]] of the first variation, with batch size $B$, fixed step size $\eta$ satisfying $\tau\kappa_\tau\eta\le 1/4$ and $\eta\le\lambda_1/(4\lambda_2)$, and update frequency $T_{\mathrm{upd}}$: every $T_{\mathrm{upd}}$ steps the anchor point is refreshed with a full-gradient pass and the other steps use the control variate. Writing $\Xi=\frac{n-B}{B(n-1)}$, the per-particle free-energy gap obeys the same bound as in [[Full-gradient and stochastic mean-field Langevin dynamics reach a target accuracy with a stated iteration complexity]] with the accumulated variance term

$$\bar\Upsilon=4\eta\delta_\eta+\bigl(1+\sqrt{\tau/\eta}\bigr)\left\{(R_{\mathrm{po}}+\lambda_2\bar R)\eta^2\sqrt{C_1\Xi\Lambda^2T_{\mathrm{upd}}(\eta^2+\eta\tau)R_{\mathrm{po}}^2\Xi}+\bigl[(R_{\mathrm{po}}+\lambda_2\bar R)R_{\mathrm{po}}\eta^3+(\Lambda+\lambda_2)^2\eta^2\bigr]\right\}$$

under the additional smoothness of part (ii) of [[Bounded per-observation first variation of the measure-valued objective]], and $\bar\Upsilon=C_1\Xi\Lambda^2T_{\mathrm{upd}}\eta^2(\eta+\tau)$ without it. With the step sizes, batch size and update frequency the source states, the total gradient complexity

$$Bk+\frac{nk}{T_{\mathrm{upd}}}+n\ \lesssim\ \max\left\{n^{\frac{1}{3}}\bigl(1+\sqrt{\eta/\tau}\bigr)^{\frac{4}{3}},\ \sqrt{n}\,(\eta\tau)^{\frac{1}{4}}\bigl(1+\sqrt{\eta/\tau}\bigr)^{\frac{3}{2}}\right\}\frac{1}{\eta}\frac{\log(\varepsilon^{-1})}{\tau\kappa_\tau}+n$$

reaches the same error $\varepsilon+O(1/N)$ as the full-gradient method, and when $\eta\le\tau$ it is better by at least

$$\min\left\{n^{\frac{2}{3}},\ \sqrt{n}\,(\kappa_\tau\varepsilon\tau)^{-\frac{1}{4}}\right\}$$

times; even without the additional smoothness the gain is of order $\sqrt n$.

> [!notation]
> - $D$ — the dimension of the parameter space of one particle.
> - $F$ — the free energy; its subscript denotes the temperature.
> - $\tau$ — the temperature; the source writes it `\lambda`.
> - $\kappa_\tau$ — the log-Sobolev constant of the proximal Gibbs measures; the source writes it `\alpha`.
> - $N$ — the number of particles of the finite system; the wiki's `m` is the width of a layer, so this note writes the source's `N`.
> - $T_{\mathrm{upd}}$ — the SVRG update frequency: the number of steps between two full-gradient refreshes of the anchor point; the source writes it `m`, which the wiki reserves for the width of a layer.
> - $\lambda_1$, $\lambda_2$ — the curvature bounds of the regularizer, as in [[Strongly convex smooth regularizer of the measure-valued objective]].
> - $\bar R$ — the bound on the second moment of one particle, as in [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]].
> - $\Lambda$ — the joint Lipschitz constant of the gradient of the first variation, as in [[Bounded Lipschitz per-observation first variation]]; the source writes it `L`.
> - $R_{\mathrm{po}}$ — the uniform bound on the gradient of the per-observation first variation, as in that note.
> - $C_1$ — the constant of the discretization error, as in [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]].
> - $\delta_\eta$ — the one-step discretization error at step size $\eta$, as in that note.
> - $\Xi$ — the factor $\frac{n-B}{B(n-1)}$ of the variance of the SVRG estimator; the source writes it with the same letter.
> - $\bar\Upsilon$ — the accumulated gradient-variance term of the bound, as in [[Full-gradient and stochastic mean-field Langevin dynamics reach a target accuracy with a stated iteration complexity]].
> - $\varepsilon$ — the target accuracy of the free-energy gap.

```quote
#### Theorem 4 .

Suppose that $\lambda\alpha\eta\leq 1/4$ and $\eta\leq\lambda_{1}/(4\lambda_{2})$.
Let $\Xi=\frac{n-B}{B(n-1)}$.
Then, under Assumptions 1, 2, 3 and 6, we have
the same error bound as Eq. (8) with different $\bar{\Upsilon}$:

$$\bar{\Upsilon}=4\eta\delta_{\eta}+\left(1\!+\!\sqrt{\tfrac{\lambda}{\eta}}\right)\left\{\left(\!R\!+\!\lambda_{2}\bar{R}\right)\eta^{2}\sqrt{C_{1}\Xi L^{2}m(\eta^{2}+\eta\lambda)R^{2}\Xi}+\left[\left(\!R\!+\!\lambda_{2}\bar{R}\right)R\eta^{3}\!+\!(L\!+\!\lambda_{2})^{2}\eta^{2}\right]\right\},$$

under Assumption 6-(ii),
and $\bar{\Upsilon}=C_{1}\Xi L^{2}m\eta^{2}(\eta+\lambda)$ without Assumption 6-(ii).
```

## Proof

The source evaluates the variance of the SVRG control variate under its Assumption 6 in Appendix D: the anchor-point pass contributes $O(n/T_{\mathrm{upd}})$ gradients and the control variate has variance that decays with the frequency of the refreshes, giving the $\Xi$ factor; summing the one-step recursion as in Appendix C gives the complexity bound, and setting the objective linear and the smoothness part (ii) aside recovers the $O\bigl((n+\frac{\sqrt n}{\varepsilon})\frac{\log(\varepsilon^{-1})}{(\tau\kappa_\tau)^2}\bigr)$ iteration complexity of Kinoshita and Suzuki (2022) for standard Langevin dynamics under a log-Sobolev inequality, up to a factor $\tau$ that reflects the difference between their KL divergence and this objective.

## Remarks

- The source writes the update frequency as `m`, the temperature as `\lambda`, the log-Sobolev constant as `\alpha` and the target accuracy as `\epsilon`; here they are $T_{\mathrm{upd}}$, $\tau$, $\kappa_\tau$ and $\varepsilon$. The source's batch size and update frequency at the stated optimum are $B=O\bigl(\left[n^{\frac{1}{3}}(1+\sqrt{\eta/\tau})^{\frac{4}{3}}\vee\sqrt{n}(\eta\tau)^{\frac{1}{4}}(1+\sqrt{\eta/\tau})^{\frac{3}{2}}\right]\wedge n\bigr)$ and $T_{\mathrm{upd}}=\Omega(n/B)$.
- This is the variance-reduction result of the paper and the one that connects it to [[Variance reduction in deep learning]]: on a finite-sum measure-valued objective the SVRG estimator of the first variation brings the total gradient complexity below the full-gradient method by at least $\min\{n^{2/3},\sqrt n(\kappa_\tau\varepsilon\tau)^{-1/4}\}$ times when $\eta\le\tau$. The theorem's assumptions include convexity of the loss term and of the regularizer (its Assumption 1), and boundedness and joint Lipschitz continuity of the per-observation first variations (its Assumption 6); the source states the gain without attributing it to any one of them.
- The linear-objective case is the check against the existing theory: with the objective linear the mean-field dynamics decouples into independent Langevin particles, and the bound recovers the best known rate for standard Langevin dynamics under a log-Sobolev inequality, so the mean-field analysis neither loses nor needs the interaction to reach it.