---
type: result
summary: "On two-bit environments abstracting Colored MNIST, the scalar variant of invariant risk minimization picks a non-invariant predictor that does worse out of distribution than empirical risk minimization."
rigor: proved
kind: theorem
provenance: published
source: "[[kamath2021invariant]]"
locator: "Section 3"
assumes: ["[[Two-bit environments with a spurious input]]", "[[Squared loss]]", "[[Empirical risk minimization]]", "[[Binary labels in plus or minus one]]"]
uses: ["[[Invariant predictor]]"]
about: ["[[Out-of-distribution generalization]]"]
models: []
independent-of: [architecture, initialization, regime]
review: draft
---

Consider the two-bit environments of [[kamath2021invariant]] with the label parameter $\alpha = 0.1$: the label $y$ is $\pm 1$ with equal probability; the first input $x_1$ agrees with $y$ with probability $1 - \alpha = 0.9$ in every environment; the second input $x_2$ agrees with $y$ with probability $1 - \beta$, which the environment fixes, as in [[Two-bit environments with a spurious input]]. Train with the square loss on the two environments $(0.1, 0.2)$ and $(0.1, 0.25)$, in which $x_1$ is the stronger signal in both. The scalar variant of invariant risk minimization, $\mathsf{IRM}$ with a scalar classifier, minimizes the sum of the risks of the training environments over the predictors for which the fixed scalar classifier $g = 1$ is stationary in every training environment.

Then that variant selects a predictor that is not an invariant predictor: it depends on the spurious input $x_2$ more than the predictor that [[empirical risk minimization]] selects, and on the test environment $(0.1, 0.9)$, where the correlation of $x_2$ with $y$ is reversed, its square loss is $0.38$, against $0.28$ for empirical risk minimization and $0.18$ for the invariant predictor. Including any number of further training environments $(0.1, \beta_e)$ with $\beta_e < 0.28$ leaves the selection unchanged: the source shows that for all training environments with $\beta_e < 0.28$, $\mathsf{IRM}$ with the scalar classifier chooses $f_1$.

```quote
This occurs, e.g., for $\mathcal{E}=\mathcal{E}_{0.1}$ with training environments $\mathcal{E}_{\mathrm{tr}}=\left\{e_{1}=(0.1,0.2),e_{2}=(0.1,0.25)\right\}$. [...] The invariant feature $X_{1}$ is more correlated with $Y$ than the non-invariant feature $X_{2}$ in all of the training environments, and yet $\mathsf{IRM}_{\mathcal{S}}$ depends on $X_{2}$ even more seriously than $\mathsf{ERM}$ does. [...] Moreover, this is not a carefully-selected pathological example that would go away with more training environments. In fact, $\mathsf{IRM}_{\mathcal{S}}$ chooses the same predictor even if we include any number of additional training environments $(0.1,\beta_{e})$ for $\beta_{e}<0.28$.
```

> [!notation]
> - $x_1$, $x_2$ — the two inputs of the two-bit environments: $x_1$ the feature correlated with the label in every environment, $x_2$ the spurious feature whose agreement with the label varies by environment.
> - $\mathcal{I}$ — the set of invariant predictors of a set of environments, in the sense of [[Invariant predictor]].
> - $\mathcal{S}$ — the script the source puts on the invariant-predictor set of its scalar variant, marking that variant's stationary points.
> - $\mathsf{IRM}$ — invariant risk minimization, the objective of [[arjovsky2019invariant]]; this note's statement uses its scalar variant, which the source writes with a calligraphic subscript naming the scalar classifier family.

## Remarks

- The environments are written $(\alpha, \beta)$ in the source, where the source's `Rad` takes the value $-1$ with probability $\delta$; an environment with parameter $\beta$ has $x_2 = y$ with probability $1 - \beta$. The source writes the scalar variant of invariant risk minimization as `IRM_S`, with a calligraphic subscript naming the scalar classifier family.
- The source computes the losses of the four odd stationary points of the objective exactly for the square loss (Section 3 and Appendix B.1), and states the failure as the scalar variant's set of stationary points strictly containing the invariant-predictor set, $\mathcal{I}_{\mathcal{S}}(\mathcal{E}_{\mathrm{tr}})\supsetneq\mathcal{I}(\mathcal{E}_{\mathrm{tr}})$: the selected point $f_1$ is a stationary point with the lowest training loss among the four but is not an invariant predictor.
- The result is about the population objective solved exactly, not about training a network: with practical optimization on Colored MNIST the source reports that on the original environments the scalar variant handily outperforms empirical risk minimization in test loss, though not quite reaching the best possible invariant predictor, and model selection on the training environments picks a predictor notably worse on the test set than the null predictor; on the failure-mode environments the two perform about the same and model selection picks a predictor about as good as the null predictor (Section 3.1).
- A similar failure occurs for the logistic loss on environments with label parameter $0.05$ (Appendix B.2), which the source does not state as a separate theorem.
- The selected predictor has a lower loss than the invariant one on the environments it was trained on and on environments with the spurious correlation below $0.28$: the failure is a choice among stationary points of the same objective, not an optimization failure.